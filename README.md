<div align="center">
  <img src="icons/128x128.png" alt="Cubic icon" width="88" />
  <h1>Cubic</h1>
  <p><strong>A native Docker desktop that fits in one binary.</strong></p>
  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-v0.1.1-blue" alt="version v0.1.1" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.89%2B-orange?logo=rust&amp;logoColor=white" alt="Rust 1.89+" /></a>
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey" alt="Linux, macOS and Windows" />
    <a href="https://cpui.io"><img src="https://img.shields.io/badge/UI-CPUI%200.2-5B8FF9" alt="CPUI 0.2" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-green" alt="Apache-2.0 license" /></a>
  </p>
  <p><a href="https://ja-plus.github.io/cubic/">Website</a> · <a href="README.zh.md">中文</a> · <strong>English</strong> · <a href="CHANGELOG.md">Changelog</a></p>
</div>

Cubic is a Docker desktop manager for Linux, macOS and Windows. Its interface is drawn on the CPU
with [CPUI](https://cpui.io) — no WebView, no GPU and no Node runtime — and it talks to Docker
through [bollard](https://crates.io/crates/bollard). Compose commands use the `docker` CLI.
The [project website](https://ja-plus.github.io/cubic/) presents the app in the same eight languages;
its source lives in `website/` — see [Website](#website) below.

<p align="center"><code>Overview · Containers · Images · Networks · Volumes · Compose · Build image · Events · Settings</code></p>

## Screenshots

<p align="center">
  <img src="docs/containers-en.png" alt="Cubic containers page" width="49%" />
  <img src="docs/overview-en.png" alt="Cubic overview page" width="49%" />
</p>

<p align="center">
  <sub>Containers — filterable list with state badges, ports, ages and short IDs · Overview — engine and API versions, kernel, storage driver and resource counts</sub>
</p>

Both images are drawn by `examples/render.rs` from sample data — no daemon, no real containers —
so they can be regenerated at any time with `CUBIC_SAMPLE=1` (see [Development](#development)).

## Highlights

| **Native and light** | **Full container control** | **Images and storage** |
| :--- | :--- | :--- |
| One small binary with a CPU-rendered UI. No WebView, GPU or Node runtime. | List and filter; start, stop, restart and pause; logs, live stats, a shell in the system terminal and inspect. | Pull, tag, remove, prune and inspect images. Create and remove networks and volumes, and attach a container to a network. |

| **Compose and builds** | **Events and diagnostics** | **Made to fit you** |
| :--- | :--- | :--- |
| List `docker compose` projects, then up / down / restart / pull / logs with output shown in the page. Build from a Dockerfile through the Engine API with a tag and `--no-cache`. | The daemon's own event stream refreshes the pages it touches; the overview shows the engine, OS, kernel, storage driver and resource counts. | Three themes, eight languages and a remembered window size. The language is chosen once on first launch and can be changed in Settings. |

<details>
<summary><strong>New container: every option in one place</strong></summary>

Pick an image from the local ones or type any reference, then set ports, volumes, environment
variables, command, entrypoint, network, restart policy, memory, CPU limit, user, workdir, labels,
TTY and privileged mode.
</details>

## Requirements

- A reachable Docker Engine — the default socket is used
- Rust 1.89 or newer to build (edition 2024)
- Linux needs X11 or Wayland libraries; the deb lists them as dependencies

## Quick start

```bash
cargo run --release
```

### Debian / Ubuntu package

```bash
cargo install cargo-packager --locked
cargo packager --release --formats deb
sudo dpkg -i target/release/cubic_0.1.1_amd64.deb
```

Pushing a `v*` tag triggers `.github/workflows/release.yml` to build all four targets: a `.deb`
and an AppImage on Linux, an MSI and an NSIS `.exe` on Windows, and unsigned `.app` + `.dmg`
bundles on both Apple Silicon and Intel. After every build succeeds, one publish job collects the
packages and attaches them to the GitHub release for that tag, with generated release notes. A
manual run builds the packages as workflow artifacts but skips publishing. Each target builds on
its own runner because the installer tools are platform-native; cargo-packager downloads WiX, NSIS
and create-dmg itself.

The same metadata in `Cargo.toml` drives the other formats (`cargo packager --formats app,dmg`
on macOS, `--formats nsis` on Windows). The installed app is named **Cubic**; the binary and the
package stay lowercase `cubic`.

### Windows installers

The release workflow builds both an MSI and an NSIS `.exe` installer on `windows-latest` and
attaches them to the GitHub release. cargo-packager downloads the WiX and NSIS toolchains itself,
so the runner needs no extra setup. To build them locally on Windows:

```powershell
cargo install cargo-packager --locked
cargo packager --release --formats wix,nsis
```

### macOS bundles

The release workflow builds an `.app` and a `.dmg` on both Apple Silicon (`macos-15`) and Intel
(`macos-15-intel`) and attaches them to the GitHub release. The bundles are unsigned: on first
launch, right-click the app and choose **Open**. To build them locally on a Mac:

```bash
cargo install cargo-packager --locked
cargo packager --release --formats app,dmg
```

## Configuration

Settings live in one JSON file, written when they change:

| Platform | Path |
| :--- | :--- |
| Linux | `$XDG_CONFIG_HOME/cubic/config.json` (usually `~/.config/cubic/config.json`) |
| macOS | `~/Library/Application Support/cubic/config.json` |
| Windows | `%APPDATA%\cubic\config.json` |

It holds the theme, the chosen language, the window size and the last Compose / build inputs.
The language is written on first launch from the system preference; later updates only read it.
With the theme set to Auto, the app follows the desktop's light/dark appearance. On Linux
desktops without the freedesktop settings portal (DDE, for example), it reads the desktop's own
theme service instead.

## Architecture

```mermaid
flowchart LR
  UI["UI thread<br/>CPUI · src/ui.rs"] -- "EngineCommand" --> Worker["Engine worker<br/>current-thread tokio · src/engine.rs"]
  Worker -- "EngineEvent" --> UI
  Worker -- "bollard" --> Engine["Docker Engine API"]
  Worker -- "subprocess" --> CLI["docker CLI<br/>Compose"]
```

The UI thread never blocks: it sends `EngineCommand` down a channel and drains `EngineEvent` from
another, waking the window through CPUI's waker.

<details>
<summary><strong>Source map</strong></summary>

| Path | What is in it |
| :--- | :--- |
| `src/main.rs` | window options and the entry point |
| `src/lib.rs` | module list |
| `src/config.rs` | the settings file, theme mode and window size helpers |
| `src/system_theme.rs` | the desktop's light/dark appearance when the theme is Auto |
| `src/i18n.rs` | the eight interface languages, system-language detection and `tr` / `tf!` |
| `src/engine.rs` | the worker thread: a current-thread tokio runtime and the bollard calls |
| `src/models.rs` | the data types, plus the `EngineCommand` / `EngineEvent` the halves exchange |
| `src/ui.rs` | the whole CPUI interface |
| `examples/render.rs` | draws a page to a PNG offscreen, for checking layout without a window |
| `website/` | the Vite + Vue project website, its eight locales and screenshot gallery |
| `.github/workflows/pages.yml` | builds the website and publishes `website/dist` to GitHub Pages |

</details>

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
daemon, which is how the screenshots in both READMEs are made and how a page can be checked on a
machine without Docker:

```bash
# Chinese screenshots (used by README.zh.md)
CUBIC_SAMPLE=1 cargo run --release --example render -- containers docs/containers.png 1280 800 1.5

# English screenshots (used by README.md)
XDG_CONFIG_HOME=/tmp/cubic-lang-en CUBIC_LANG=en CUBIC_SAMPLE=1 \
  cargo run --release --example render -- containers docs/containers-en.png 1280 800 1.5
```

Set `CUBIC_LANG=en` (or another language code) with a fresh `XDG_CONFIG_HOME` to render a page
in that language; a saved language always wins over the environment.

See [AGENTS.md](AGENTS.md) for the conventions this codebase follows, including the CPUI quirks
worth knowing before touching the tables or the sidebar.

## Website

The project website is a Vite 8 + Vue 3 app with vue-i18n, built from the `website/` directory.
It uses the same eight languages as the desktop app. `.github/workflows/pages.yml` builds it and
publishes `website/dist` to https://ja-plus.github.io/cubic/ when `website/**` changes on `main`,
or when the workflow is dispatched manually.

Node.js 20.19+ or 22.12+ is needed:

```bash
cd website
npm ci
npm run dev
npm run build   # vue-tsc + tsc, then vite build into dist/
```

Built asset URLs start with `/cubic/` for GitHub Pages. To serve from another path, set
`SITE_BASE=/` (or another prefix) before `npm run dev` / `npm run build`.

## Limitations

- No Swarm, no registry login, no remote contexts.
- Compose commands need the `docker` binary on `PATH`; everything else uses the Engine API.
- CPUI's own text (file-dialog titles, edit menus) follows the language where CPUI has a built-in
  locale (Chinese, Japanese, Korean); the other five use CPUI's English fallback.

## License

Apache-2.0 — see [LICENSE](LICENSE).
