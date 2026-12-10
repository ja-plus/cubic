# Cubic

A native Docker desktop manager for Linux, macOS and Windows, written in Rust and drawn with
[CPUI](https://cpui.io) — every pixel is rendered on the CPU, so the app is one small binary with
no web view, no GPU and no Node runtime.

It talks to the Docker Engine API through [bollard](https://crates.io/crates/bollard); Compose
projects shell out to the `docker` CLI.

```
概览 · 容器 · 镜像 · 网络 · 数据卷 · Compose · 构建镜像 · 事件 · 设置
```

## Screenshots

![The containers page: a filterable list with state badges, ports, ages and short IDs](docs/containers.png)

![The overview page: engine and API version, kernel, storage driver, and the resource counts](docs/overview.png)

Both are drawn by `examples/render.rs` from sample data — no daemon, no real containers behind
them — so they can be regenerated at any time with `CUBIC_SAMPLE=1` (see Development below).

## Features

- **Overview** — engine version, API version, OS, kernel, storage driver and resource counts.
- **Containers** — list and filter, start / stop / restart / pause, logs, live stats, an exec
  terminal, inspect, rename, delete, and create with an image picked from the local ones (or any
  reference typed in), ports, volumes, environment, command, entrypoint, network, restart policy,
  memory, CPU limit, user, workdir, labels, TTY and privileged mode.
- **Images** — pull, tag, remove, prune, and inspect.
- **Networks and volumes** — create and remove; a network can also take an existing container.
- **Compose** — list projects from `docker compose ls`, then up / down / restart / pull / logs
  with the output shown in the page.
- **Build** — build an image from a Dockerfile and build context through the Engine API, with
  tag and `--no-cache`.
- **Events** — the daemon's own event stream, which also refreshes the touched pages.
- **Settings** — theme (follow the system, light, dark), interface language and a remembered
  window size.
- **Languages** — 简体中文, English, 日本語, 한국어, Deutsch, Français, Português and Русский.
  The system language is chosen once on first launch; updates keep the saved choice, and Settings
  can change it at any time.

## Requirements

- A reachable Docker Engine — the default socket is used
- Rust 1.89 or newer to build (edition 2024)
- Linux needs X11 or Wayland libraries; the deb lists them as dependencies

## Build and run

```bash
cargo run --release
```

## Install on Debian / Ubuntu

```bash
cargo install cargo-packager --locked
cargo packager --release --formats deb
sudo dpkg -i target/release/cubic_0.1.0_amd64.deb
```

The same metadata in `Cargo.toml` drives the other formats (`cargo packager --formats app,dmg`
on macOS, `--formats nsis` on Windows). The installed app is named **Cubic**; the binary and the
package stay lowercase `cubic`.

## Configuration

Settings live in one JSON file, written when they change:

| Platform | Path |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/cubic/config.json` (usually `~/.config/cubic/config.json`) |
| macOS | `~/Library/Application Support/cubic/config.json` |
| Windows | `%APPDATA%\cubic\config.json` |

It holds the theme, the chosen language, the window size and the last Compose / build inputs.
The language is written on first launch from the system preference; later updates only read it.

## Project layout

| Path | What is in it |
| --- | --- |
| `src/main.rs` | window options and the entry point |
| `src/lib.rs` | module list |
| `src/config.rs` | the settings file, theme mode and window size helpers |
| `src/i18n.rs` | the eight interface languages, system-language detection and `tr` / `tf!` |
| `src/engine.rs` | the worker thread: a current-thread tokio runtime and the bollard calls |
| `src/models.rs` | the data types, plus the `EngineCommand` / `EngineEvent` the halves exchange |
| `src/ui.rs` | the whole CPUI interface |
| `examples/render.rs` | draws a page to a PNG offscreen, for checking layout without a window |

The UI thread never blocks: it sends `EngineCommand` down a channel and drains `EngineEvent` from
another, waking the window through CPUI's waker.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo run --release --example render -- containers /tmp/page.png 960 600 1.5
```

`examples/render.rs` takes a page name (`overview`, `containers`, `images`, `networks`, `volumes`,
`compose`, `build`, `events`, `settings`), an output path, an optional size and scale, and an
optional pointer position; `CUBIC_DARK=1` draws the dark theme, and `CUBIC_DIALOG=<key>` opens a
dialog over the page. `CUBIC_SAMPLE=1` fills the pages with sample resources instead of asking a
daemon, which is how the screenshots above are made and how a page can be checked on a machine
without Docker:

```bash
CUBIC_SAMPLE=1 cargo run --release --example render -- containers docs/containers.png 1280 800 1.5
```

Set `CUBIC_LANG=en` (or another language code) with a fresh `XDG_CONFIG_HOME` to render a page
in that language; a saved language always wins over the environment.

See [AGENTS.md](AGENTS.md) for the conventions this codebase follows, including the CPUI quirks
worth knowing before touching the tables or the sidebar.

## Limitations

- No Swarm, no registry login, no remote contexts.
- Compose commands need the `docker` binary on `PATH`; everything else uses the Engine API.
- CPUI's own text (file-dialog titles, edit menus) follows the language where CPUI has a built-in
  locale (Chinese, Japanese, Korean); the other five use CPUI's English fallback.

## License

Apache-2.0 — see [LICENSE](LICENSE).
