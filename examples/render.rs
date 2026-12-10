//! Draws a page of the app offscreen, so the layout can be checked without a window.
//!
//! Usage: `cargo run --example render -- <page> <out.png> [width] [height] [scale]`, where
//! `page` is one of `overview`, `containers`, `images`, `networks`, `volumes`, `compose`,
//! `build`, `events` and `settings`. `CUBIC_DARK=1` draws the dark theme, `CUBIC_SAMPLE=1` fills
//! the pages with sample resources instead of asking a daemon, and `CUBIC_DIALOG=<key>` opens one
//! of the dialogs over the page.

use cpui::{Context, Offscreen, Theme};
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

    // The engine answers on a thread of its own, and every frame sizes what the last one measured.
    // Sample data is all there is: a few frames settle the layout.
    let frames = if sample { 8 } else { 60 };
    for _ in 0..frames {
        ctx.input.pointer = pointer;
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
