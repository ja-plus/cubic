//! Draws a page of the app offscreen, so the layout can be checked without a window.
//!
//! Usage: `cargo run --example render -- <page> <out.png> [width] [height] [scale]`, where
//! `page` is one of `overview`, `containers`, `images`, `networks`, `volumes`, `compose`,
//! `build`, `events` and `settings`. `CUBIC_DARK=1` draws the dark theme, `CUBIC_SAMPLE=1` fills
//! the pages with sample resources instead of asking a daemon, `CUBIC_DIALOG=<key>` opens one of
//! the dialogs over the page, and `CUBIC_DETAIL=<index>[:<tab>]` opens the detail sheet of that
//! sample container — `info`, `logs`, `stats`, `terminal` or `inspect`. `CUBIC_CLICKS=x,y;x,y`
//! clicks those points in turn (`right:x,y` for a right-click). `CUBIC_TYPE=<text>` types into the focused
//! field and presses Enter, so a flow can be drawn as the user left it. `CUBIC_LANG=<code>` picks
//! the interface language when the settings file has none yet.

use cpui::{Context, Offscreen, Theme};
use cubic::i18n::current;
use cubic::ui::{CubicApp, Page};
use std::time::Duration;

fn main() -> Result<(), cpui::Error> {
    let mut args = std::env::args().skip(1);
    let page = args.next().unwrap_or_else(|| "overview".to_owned());
    let out = args.next().unwrap_or_else(|| "/tmp/page.png".to_owned());
    let width = number(args.next(), 960.0);
    let height = number(args.next(), 600.0);
    let scale = number(args.next(), 1.5);
    // Where the pointer is, in logical pixels: rows and items answer under it.
    let pointer = match (number(args.next(), -1.0), number(args.next(), -1.0)) {
        (x, y) if x >= 0.0 && y >= 0.0 => Some((x, y)),
        _ => None,
    };

    let dark = std::env::var("CUBIC_DARK").is_ok();
    let mut target = Offscreen::new(width, height, scale)?;
    let mut ctx = Context::new(if dark { Theme::dark() } else { Theme::light() });
    let sample = std::env::var("CUBIC_SAMPLE").is_ok();
    let mut app = if sample {
        CubicApp::sample()
    } else {
        CubicApp::default()
    };
    ctx.set_locale(current().locale());
    app.open(match page.as_str() {
        "containers" => Page::Containers,
        "images" => Page::Images,
        "networks" => Page::Networks,
        "volumes" => Page::Volumes,
        "compose" => Page::Compose,
        "build" => Page::Build,
        "events" => Page::Events,
        "settings" => Page::Settings,
        _ => Page::Overview,
    });

    if let Ok(key) = std::env::var("CUBIC_DIALOG") {
        app.open_dialog(&key);
    }
    // The detail sheet of a sample container, whose tabs need a pointer to reach otherwise.
    if let Ok(value) = std::env::var("CUBIC_DETAIL") {
        let (index, tab) = value.split_once(':').unwrap_or((&value, "info"));
        app.show_container_detail(index.parse().unwrap_or(0), tab);
    }
    // The engine answers on a thread of its own, and every frame sizes what the last one measured.
    // Sample data is all there is: a few frames settle the layout.
    let frames = if sample { 8 } else { 60 };
    for _ in 0..frames {
        ctx.input.pointer = pointer;
        ctx.frame(&mut target, &mut app);
        std::thread::sleep(Duration::from_millis(50));
    }
    // A scripted pointer: `x,y` pairs, clicked in turn with a settle between them, so a flow that
    // needs a click — connect a terminal, say — can be drawn as the user left it.
    let settle = std::env::var("CUBIC_SETTLE")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(12);
    for (x, y, secondary) in clicks() {
        ctx.input.pointer = Some((x, y));
        if secondary {
            ctx.input.secondary = true;
            ctx.frame(&mut target, &mut app);
            ctx.input.secondary = false;
        } else {
            ctx.input.pressed = true;
            ctx.input.down = true;
            ctx.frame(&mut target, &mut app);
            ctx.input.pressed = false;
            ctx.input.down = false;
            ctx.input.released = true;
            ctx.frame(&mut target, &mut app);
            ctx.input.released = false;
        }
        for _ in 0..settle {
            ctx.frame(&mut target, &mut app);
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // Text typed after the last click, into whatever took the focus, then Enter.
    if let Ok(text) = std::env::var("CUBIC_TYPE") {
        ctx.input.text = text;
        ctx.input.keys = vec![cpui::Key::Enter];
        ctx.frame(&mut target, &mut app);
        ctx.input.text.clear();
        ctx.input.keys.clear();
        for _ in 0..10 {
            ctx.frame(&mut target, &mut app);
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // Frames to watch a flow finish in: enough of them for the daemon to answer a command.
    let hold = std::env::var("CUBIC_HOLD")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    for _ in 0..hold {
        ctx.frame(&mut target, &mut app);
        std::thread::sleep(Duration::from_millis(50));
    }
    ctx.input.pointer = pointer;
    ctx.frame(&mut target, &mut app);

    let snapshot = target.snapshot();
    let mut rgba = Vec::with_capacity(snapshot.pixels.len() * 4);
    for pixel in &snapshot.pixels {
        let [_, r, g, b] = pixel.to_be_bytes();
        rgba.extend_from_slice(&[r, g, b, 0xff]);
    }
    let png = cpui_render::png::encode(snapshot.width, snapshot.height, &rgba);
    std::fs::write(&out, png).expect("write the image");
    println!("{out} {}x{}", snapshot.width, snapshot.height);
    Ok(())
}

fn number(arg: Option<String>, fallback: f32) -> f32 {
    arg.and_then(|value| value.parse().ok()).unwrap_or(fallback)
}

/// The clicks of `CUBIC_CLICKS`, written `x,y;right:x,y`, in logical pixels.
fn clicks() -> Vec<(f32, f32, bool)> {
    let Ok(value) = std::env::var("CUBIC_CLICKS") else {
        return Vec::new();
    };
    value
        .split(';')
        .filter_map(|pair| {
            let secondary = pair.trim().strip_prefix("right:");
            let (x, y) = secondary.unwrap_or(pair).split_once(',')?;
            Some((
                x.trim().parse().ok()?,
                y.trim().parse().ok()?,
                secondary.is_some(),
            ))
        })
        .collect()
}
