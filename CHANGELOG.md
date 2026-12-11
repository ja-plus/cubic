# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-11

### Added

- Release workflow builds every platform: a `.deb` and an AppImage on Linux, an MSI and an NSIS
  `.exe` on Windows, and `.app` + `.dmg` bundles on both Apple Silicon and Intel macOS. Packages
  are attached to the GitHub release for the tag, with generated release notes.
- English and Chinese READMEs document the release workflow and local packaging commands.

## [0.1.0] - 2026-12-10

### Added

- Native Docker desktop GUI built in Rust with a CPU-rendered CPUI interface — no web view,
  no GPU and no Node runtime. Talks to the Docker Engine API through bollard.
- Nine pages: overview, containers, images, networks, volumes, Compose, build, events and settings.
- Container management: list and filter, start / stop / restart / pause, logs, live stats,
  exec terminal, inspect, rename, delete, and create with ports, volumes, environment, command,
  entrypoint, network, restart policy, memory, CPU limit, user, workdir, labels, TTY and
  privileged mode. New containers can pick an image from the local ones or accept any reference.
- Image management: pull, tag, remove, prune and inspect.
- Network and volume management, including attaching an existing container to a network.
- Compose projects from `docker compose ls`, with up / down / restart / pull / logs.
- Image build from a Dockerfile and build context through the Engine API, with tag and
  `--no-cache`.
- Daemon event stream that refreshes the pages it touches.
- Row action menus on containers, images, networks and volumes, from both the `...` button
  and a right click on the row.
- Open a container shell in a system terminal on Linux, macOS and Windows.
- Eight interface languages: 简体中文, English, 日本語, 한국어, Deutsch, Français, Português and
  Русский. The system language is chosen once on first launch, kept across updates and
  changeable in Settings.
- Theme choice (follow the system, light, dark) and a remembered window size.
- `examples/render.rs` draws any page offscreen from sample data with no daemon, with optional
  dark theme, language, dialogs, detail sheets and scripted clicks for reproducible layout checks.

### Changed

- Redesigned the app icon as a whale carrying shipping containers, with PNG, ICO, ICNS and
  a hicolor installation layout.
- Consistent page headers, a branded sidebar with clear selected and hovered rows, and
  better proportioned tables with right-aligned numbers and readable short IDs.
- Read-only label/value pairs now use a shared left-aligned layout instead of a form.

### Fixed

- Keep the overview actions and the Settings item reachable at the minimum window height.
- Elastic table columns no longer collapse to their minimum or push the last column out
  of the frame.
- Page filters are scoped to the page that owns the list and no longer carry over on
  page changes.
