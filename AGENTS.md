# AGENTS.md

Notes for coding agents working on Cubic. Read this before changing `src/ui.rs` or `src/engine.rs`.

## What the app is

Cubic is a Docker desktop GUI: Rust 2024 (rust-version 1.89), the CPUI 0.2 immediate-mode UI drawn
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

`docs/*.png` are the README's screenshots, drawn from `CubicApp::sample()` — the sample set in
`src/ui.rs`. Keep that set generic: no real container, image or path from anyone's machine, and no
personal hostnames. Re-render them when the interface changes, at the same size:

```bash
CUBIC_SAMPLE=1 cargo run --release --example render -- containers docs/containers.png 1280 800 1.5
CUBIC_SAMPLE=1 cargo run --release --example render -- overview docs/overview.png 1280 800 1.5
```

## CPUI 0.2 behaviour worth knowing

These cost real debugging time; they are not bugs in this app.

- `TableColumn::w_fill()` **collapses to its 40px minimum**. A table sizes its columns inside a
  band as narrow as their own minimum, not the table's width, so a fill column truncates its text
  and the last column can fall outside the frame. Compute elastic widths with
  `CubicApp::stretch_width` and pass a fixed `w(...)`.
- `ui.sidebar_item` (and `Style::item` behind it) paints hovered and current rows with
  `theme.muted`. On a rail whose background is also `theme.muted` nothing shows at all — the
  sidebar scopes a deeper theme with `ui.with_theme` for that reason.
- `ui.table` draws the frame and the line under the header, and **nothing between rows**. Row
  dividers are ours: `CubicApp::row_title` spans the row with a zero-width strut and hangs a rule
  from the cell's bottom edge.
- One logical pixel is not one device pixel: use `1.0 / ui.scale_factor()` for hairlines, or a
  1.5x display draws a two-pixel line that reads as heavy.
- `ui.available_width()` is the current parent's **content** width — page padding is already
  removed; subtracting it again shifts everything right.
- `Text::truncate()` only sets `wrap = false`. It does nothing unless the parent's width is
  definite, which is why the first cell of a table puts the text straight in the cell rather than
  in a wrapping container.
- Absolute positioning is relative to the parent node, and a row's cells are centred in the row, so
  anything that has to reach the row's bottom edge needs a strut of the row's height first.

## Conventions

- Share numbers: `PAGE_PADDING`, `COLUMN_GAP` and the layout helpers exist so the pages do not
  repeat magic values.
- Chinese interface text, consistent with the existing pages (概览 / 容器 / 镜像 / 网络 / 数据卷 /
  Compose / 构建镜像 / 事件 / 设置). Terminology is not translated per page.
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
