# AGENTS.md

Notes for coding agents working on Cubic. Read this before changing `src/ui.rs` or `src/engine.rs`.

## What the app is

Cubic is a Docker desktop GUI: Rust 2024 (rust-version 1.89), the CPUI 0.4 immediate-mode UI drawn
on the CPU, and bollard 0.22 against the Docker Engine API. All interface strings are Chinese;
comments, identifiers and commits are English.

Two halves, joined by channels only:

| Half | Thread | What it does |
| --- | --- | --- |
| `src/ui.rs` | main | builds the whole interface each frame from in-memory state |
| `src/engine.rs` | worker | a current-thread tokio runtime that owns the bollard connection |

The UI sends `EngineCommand` (tokio unbounded channel) and drains `EngineEvent` (std mpsc, woken by
CPUI's `ui.waker()`). Both enums live in `src/models.rs`.

**The UI thread must not block.** No tokio, no Docker calls, no `sleep`, no file IO in `ui.rs` —
send a command and let the event bring the result back. Anything that needs a `docker` CLI process
belongs in `engine.rs`.

## Verify before you claim it works

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo run --release --example render -- containers /tmp/page.png 960 600 1.5
```

`examples/render.rs` draws a page offscreen (`overview`, `containers`, `images`, `networks`,
`volumes`, `compose`, `build`, `events`, `settings`), with an optional size, scale and pointer
position, `CUBIC_DARK=1` for the dark theme and `CUBIC_SAMPLE=1` for sample data. Layout claims
must come from that PNG or from a real window screenshot — never from reading the code alone.
Remember the engine answers asynchronously, so a render needs the frame loop to run for a moment
before the lists are full; with `CUBIC_SAMPLE=1` nothing is asked of a daemon, so a few frames
suffice.

`CUBIC_DIALOG=<key>` opens a dialog on that render, so the create-container dialog can be checked
without a pointer (`CUBIC_SAMPLE=1 CUBIC_DIALOG=create-container cargo run --release --example
render -- containers /tmp/dialog.png 1000 760 1.5`). A popover declared inside a dialog draws above
it: `ui.popover(&trigger)` is how the image field lists the local images.

`CUBIC_DETAIL=<index>[:<tab>]` opens the detail sheet of that sample container (`info`, `logs`,
`stats`, `terminal`, `inspect`), `CUBIC_CLICKS=x,y;x,y` clicks those points in turn before the
shot, `CUBIC_TYPE=<text>` types into the field the last click focused and presses Enter, and
`CUBIC_SETTLE` / `CUBIC_HOLD` are the frames waited between clicks and after the last one. Together
they draw a flow the user has to click through — a terminal being connected, a command in flight —
and can drive it against a live daemon: `CUBIC_CLICKS` on the 连接 button of a container's terminal
is how a shell in it was last checked.

`docs/*.png` are the README screenshots, drawn from `CubicApp::sample()` — the sample set in
`src/ui.rs`. Keep that set generic: no real container, image or path from anyone's machine, and no
personal hostnames. `README.md` (English) uses the `-en` copies; `README.zh.md` uses the plain
ones. Re-render both languages when the interface changes, at the same size:

```bash
CUBIC_SAMPLE=1 cargo run --release --example render -- containers docs/containers.png 1280 800 1.5
CUBIC_SAMPLE=1 cargo run --release --example render -- overview docs/overview.png 1280 800 1.5
XDG_CONFIG_HOME=/tmp/cubic-lang-en CUBIC_LANG=en CUBIC_SAMPLE=1 \
  cargo run --release --example render -- containers docs/containers-en.png 1280 800 1.5
XDG_CONFIG_HOME=/tmp/cubic-lang-en CUBIC_LANG=en CUBIC_SAMPLE=1 \
  cargo run --release --example render -- overview docs/overview-en.png 1280 800 1.5
```

## Translations

The interface has eight languages: `zh`, `en`, `ja`, `ko`, `de`, `fr`, `pt`, `ru`. Chinese is the
source text and doubles as the lookup key, so a new user-visible string is written in Chinese at
the call site: `tr("新建容器")` for a literal, `tf!("显示 {p0} / {p1} 个容器", p0 = a, p1 = b)`
for an interpolated one. Add the same key with all seven translations to `PHRASES` in
`src/i18n.rs`; `cargo test --lib` checks that every language has it and that the `{}` slots match.
`tf!` renames positional slots to `{p0}`, `{p1}` and `tr` maps them back before lookup.

`AppConfig::load` detects the system language **only when the settings file has no `language`
field**, then writes it down. An app update keeps that value; never re-detect on startup and never
overwrite a saved choice. Eight languages use `ui.select` in Settings (the theme still uses three
radios); changing it calls `i18n::set_language`, `ui.set_locale` and `save_config` together. CPUI's
own text uses its built-in locale for zh/ja/ko/en and English for the other five.

`CUBIC_LANG=<code>` is for offscreen renders and takes effect only with a fresh config; pair it
with a temporary `XDG_CONFIG_HOME` so a saved language cannot mask it:

```bash
XDG_CONFIG_HOME=/tmp/cubic-lang-en CUBIC_LANG=en CUBIC_SAMPLE=1 \
  cargo run --release --example render -- settings /tmp/settings-en.png 1280 800 1.5
```

## CPUI 0.4 behaviour worth knowing

These cost real debugging time; they are not bugs in this app.

- `Theme::with_accent` chooses white or black for text on the accent by contrast. A mid-tone
  accent therefore gets black text; use the native `Theme::light()` and `Theme::dark()` accents
  rather than overriding the accent.
- `ui.progress` takes `impl Into<Option<f64>>`: a fraction draws as before, `None` draws an
  indeterminate bar.

- `TableColumn::w_fill()` **collapses to its 40px minimum**. A table sizes its columns inside a
  band as narrow as their own minimum, not the table's width, so a fill column truncates its text
  and the last column can fall outside the frame. Compute elastic widths with
  `CubicApp::stretch_width` and pass a fixed `w(...)`.
- `ui.sidebar_item` (and `Style::item` behind it) paints hovered and current rows with
  `theme.muted`. On a rail whose background is also `theme.muted` nothing shows at all — the
  sidebar scopes a deeper theme with `ui.with_theme` for that reason.
- `ui.table` draws the frame and the line under the header, and **nothing between rows**. Leave it
  that way: a rule between rows has to be faked with an absolutely positioned node and a strut of
  the row's height, and the tables read better without one.
- A resizable column keeps its dragged width only if the caller holds it: bind
  `Table::column_widths` to a `Vec<f32>` that outlives the frame (one per table, on `CubicApp`),
  or the widths are forgotten as soon as the table stops being drawn. A negative entry means "as
  declared", which is also what a double click on the header restores.
- One logical pixel is not one device pixel: use `1.0 / ui.scale_factor()` for hairlines, or a
  1.5x display draws a two-pixel line that reads as heavy.
- `ui.available_width()` is the current parent's **content** width — page padding is already
  removed; subtracting it again shifts everything right.
- `Text::truncate()` only sets `wrap = false`. It does nothing unless the parent's width is
  definite, which is why the first cell of a table puts the text straight in the cell rather than
  in a wrapping container.

## Conventions

- Share numbers: `PAGE_PADDING`, `COLUMN_GAP` and the layout helpers exist so the pages do not
  repeat magic values.
- More than three choices go in a dropdown (`ui.select`), not a row of radios; three or fewer
  stay radios (the theme is the example).
- A labelled control is a field, not a row of its own: `ui.form()` holds the `ui.field(...)` calls
  of one group, so the labels measure into a single column and the label names the control for
  assistive technology. Nothing hand-sets a label width.
- Read-only label/value pairs use `CubicApp::info_rows` instead: a form right-aligns labels around
  controls, which leaves a ragged edge with plain values. That helper gives every label the same
  left edge and widens the column for longer translations.
- Draw with the widget the framework has. If CPUI offers nothing for a look — a row rule, say —
  the page goes without it rather than assembling one from absolutely positioned nodes.
- Chinese source text for the interface, consistent with the existing pages (概览 / 容器 / 镜像 /
  网络 / 数据卷 / Compose / 构建镜像 / 事件 / 设置), looked up through `tr` / `tf!`. Terminology is
  not translated per page; see Translations above.
- Conventional commits, English, imperative mood, one logical change each. Do not amend or force
  push.
- `target/`, `*.bundle` and `.workbuddy/` stay uncommitted (see `.gitignore`).
- Do not add a crate for something the standard library or an existing dependency already does;
  the binary size and the build time are part of the product.

## This workstation

- If cargo cannot reach crates.io, prefix the command with
  `env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY`.
- 3840×2160 at 1.5x text scale; the window opens at 1080×700 logical, minimum 960×600.
- Screenshots: activate and raise the window first (`xdotool windowactivate --sync <id>`,
  `windowraise`), then grab only that window. Blind coordinate clicks land on whatever window
  happens to be on top — check `xdotool getactivewindow` before clicking.
