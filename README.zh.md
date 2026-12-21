<div align="center">
  <img src="icons/128x128.png" alt="Cubic 图标" width="88" />
  <h1>Cubic</h1>
  <p><strong>一个二进制文件装下的原生 Docker 桌面管理器。</strong></p>
  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-v0.1.1-blue" alt="版本 v0.1.1" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.89%2B-orange?logo=rust&amp;logoColor=white" alt="Rust 1.89+" /></a>
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey" alt="Linux、macOS 和 Windows" />
    <a href="https://cpui.io"><img src="https://img.shields.io/badge/UI-CPUI%200.4-5B8FF9" alt="CPUI 0.4" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-green" alt="Apache-2.0 许可证" /></a>
  </p>
  <p><a href="https://ja-plus.github.io/cubic/">项目网站</a> · <strong>中文</strong> · <a href="README.md">English</a> · <a href="CHANGELOG.md">更新日志</a></p>
</div>

Cubic 是一个用 Rust 编写的 Docker 桌面管理器，支持 Linux、macOS 和 Windows，界面由
[CPUI](https://cpui.io) 在 CPU 上绘制 —— 不依赖 WebView、GPU 或 Node 运行时。它通过
[bollard](https://crates.io/crates/bollard) 与 Docker Engine API 通信；Compose 命令则调用
`docker` 命令行。[项目网站](https://ja-plus.github.io/cubic/)用相同的八种语言介绍应用，源码在
`website/` 目录，见下方[项目网站](#项目网站)一节。

<p align="center"><code>概览 · 容器 · 镜像 · 网络 · 数据卷 · Compose · 构建镜像 · 事件 · 设置</code></p>

## 截图

<p align="center">
  <img src="docs/containers.png" alt="Cubic 容器页" width="49%" />
  <img src="docs/overview.png" alt="Cubic 概览页" width="49%" />
</p>

<p align="center">
  <sub>容器 —— 可筛选列表，带状态徽标、端口、创建时间和短 ID · 概览 —— 引擎与 API 版本、内核、存储驱动和资源数量</sub>
</p>

两张图都由 `examples/render.rs` 使用示例数据绘制 —— 不连接 daemon，背后也没有真实容器 ——
因此可以随时通过 `CUBIC_SAMPLE=1` 重新生成（见下方的[开发](#开发)一节）。

## 亮点

| **原生又轻量** | **完整的容器操作** | **镜像与存储** |
| :--- | :--- | :--- |
| 一个很小的二进制文件，CPU 绘制界面。没有 WebView、GPU 或 Node 运行时。 | 列表与筛选，启动 / 停止 / 重启 / 暂停，日志、实时统计、在系统终端打开 shell 与 inspect。 | 拉取、打标签、删除、清理和查看详情。新建和删除网络与数据卷，并让容器接入网络。 |

| **Compose 与构建** | **事件与诊断** | **用着顺手** |
| :--- | :--- | :--- |
| 列出 `docker compose` 项目，执行 up / down / restart / pull / logs，输出直接显示在页面里。通过 Engine API 用 Dockerfile 构建镜像，可指定标签和 `--no-cache`。 | daemon 自身的事件流会刷新受影响的页面；概览页展示引擎、系统、内核、存储驱动与资源数量。 | 三种主题、八种语言，以及记住的窗口大小。语言只在首次启动时选择一次，之后可以在设置里修改。 |

<details>
<summary><strong>新建容器：所有选项集中在一处</strong></summary>

从本地镜像中选择，也可以手动输入任意镜像引用；然后配置端口、数据卷、环境变量、命令、
入口点、网络、重启策略、内存、CPU 限制、用户、工作目录、标签、TTY 和特权模式。
</details>

## 环境要求

- 可访问的 Docker Engine —— 默认使用默认 socket
- Rust 1.89 或更高版本（edition 2024）
- Linux 需要 X11 或 Wayland 库；deb 包已把它们列为依赖

## 快速开始

```bash
cargo run --release
```

### 在 Debian / Ubuntu 上安装

```bash
cargo install cargo-packager --locked
cargo packager --release --formats deb
sudo dpkg -i target/release/cubic_0.1.1_amd64.deb
```

推送 `v*` 标签会触发 `.github/workflows/release.yml` 构建全部四个目标：Linux 出 `.deb` 和
AppImage，Windows 出 MSI 和 NSIS `.exe`，Apple Silicon 与 Intel 各出一份未签名的 `.app` +
`.dmg`。全部构建成功后，由单一的发布 job 汇总产物、附加到该标签对应的 GitHub Release，并
自动生成 release notes。手动触发只把产物作为 workflow artifact 保留，不发布 Release。每种
目标都在各自的 runner 上构建，因为安装包工具是平台原生的；WiX、NSIS 和 create-dmg 由
cargo-packager 自行下载。

`Cargo.toml` 中的同一份元数据也用于其他格式（macOS 用 `cargo packager --formats app,dmg`，
Windows 用 `--formats nsis`）。安装后的应用名为 **Cubic**；二进制文件和包名仍为小写 `cubic`。

### Windows 安装包

发布工作流会在 `windows-latest` 上同时构建 MSI 和 NSIS `.exe` 安装包，并附加到 GitHub
Release。cargo-packager 会自行下载 WiX 与 NSIS 工具链，runner 无需额外安装。在 Windows 本地构建：

```powershell
cargo install cargo-packager --locked
cargo packager --release --formats wix,nsis
```

### macOS 应用包

发布工作流会在 Apple Silicon（`macos-15`）和 Intel（`macos-15-intel`）两种 runner 上各构建一份
`.app` 与 `.dmg`，并附加到 GitHub Release。应用包未签名：首次打开需右键点击应用并选择「打开」。
在 Mac 本地构建：

```bash
cargo install cargo-packager --locked
cargo packager --release --formats app,dmg
```

## 配置

设置保存在一个 JSON 文件中，变更时写入：

| 平台 | 路径 |
| :--- | :--- |
| Linux | `$XDG_CONFIG_HOME/cubic/config.json`（通常是 `~/.config/cubic/config.json`） |
| macOS | `~/Library/Application Support/cubic/config.json` |
| Windows | `%APPDATA%\cubic\config.json` |

文件里保存主题、所选语言、窗口大小，以及上次使用的 Compose / 构建输入。语言在首次启动时
根据系统偏好写入；之后的更新只读取它。主题选「自动」时，界面跟随系统深浅色；Linux 上如果
桌面没有提供 freedesktop 设置门户（例如 DDE），应用会改读桌面自身的主题设置。

## 架构

```mermaid
flowchart LR
  UI["UI 线程<br/>CPUI · src/ui.rs"] -- "EngineCommand" --> Worker["Engine 工作线程<br/>current-thread tokio · src/engine.rs"]
  Worker -- "EngineEvent" --> UI
  Worker -- "bollard" --> Engine["Docker Engine API"]
  Worker -- "子进程" --> CLI["docker CLI<br/>Compose"]
```

UI 线程从不阻塞：它把 `EngineCommand` 发到一个通道，从另一个通道取出 `EngineEvent`，并通过
CPUI 的 waker 唤醒窗口。

<details>
<summary><strong>源码结构</strong></summary>

| 路径 | 内容 |
| :--- | :--- |
| `src/main.rs` | 窗口选项与入口点 |
| `src/lib.rs` | 模块列表 |
| `src/config.rs` | 设置文件、主题模式和窗口大小辅助函数 |
| `src/system_theme.rs` | 主题为「自动」时读取系统的深浅色 |
| `src/i18n.rs` | 八种界面语言、系统语言检测与 `tr` / `tf!` |
| `src/engine.rs` | 工作线程：current-thread tokio runtime 与 bollard 调用 |
| `src/models.rs` | 数据类型，以及两端交换的 `EngineCommand` / `EngineEvent` |
| `src/ui.rs` | 整个 CPUI 界面 |
| `examples/render.rs` | 将页面离屏绘制成 PNG，用于无窗口检查布局 |
| `website/` | Vite + Vue 项目网站，包含八种语言文案与截图展示 |
| `.github/workflows/pages.yml` | 构建网站并将 `website/dist` 发布到 GitHub Pages |

</details>

## 开发

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo run --release --example render -- containers /tmp/page.png 960 600 1.5
```

`examples/render.rs` 接受页面名（`overview`、`containers`、`images`、`networks`、`volumes`、
`compose`、`build`、`events`、`settings`）、输出路径、可选的尺寸和缩放比例，以及可选的
指针位置；`CUBIC_DARK=1` 绘制深色主题，`CUBIC_DIALOG=<key>` 在页面上打开对话框。
`CUBIC_SAMPLE=1` 用示例资源填充页面而不请求 daemon —— 两份 README 的截图就是这么生成的，
也可以在没有 Docker 的机器上检查页面：

```bash
# 中文截图（README.zh.md 使用）
CUBIC_SAMPLE=1 cargo run --release --example render -- containers docs/containers.png 1280 800 1.5

# 英文截图（README.md 使用）
XDG_CONFIG_HOME=/tmp/cubic-lang-en CUBIC_LANG=en CUBIC_SAMPLE=1 \
  cargo run --release --example render -- containers docs/containers-en.png 1280 800 1.5
```

配合全新的 `XDG_CONFIG_HOME` 设置 `CUBIC_LANG=en`（或其他语言代码）即可用该语言绘制页面；
已保存的语言始终优先于环境变量。

代码遵循的约定见 [AGENTS.md](AGENTS.md)，其中包括修改表格或侧栏前值得了解的 CPUI 特性。

## 项目网站

项目网站是由 `website/` 目录构建的 Vite 8 + Vue 3 应用，使用 vue-i18n 提供与桌面端相同的八种语言。
`.github/workflows/pages.yml` 会在 `main` 分支的 `website/**` 发生变化（或手动触发）时构建网站，
并将 `website/dist` 发布到 https://ja-plus.github.io/cubic/。

需要 Node.js 20.19+ 或 22.12+：

```bash
cd website
npm ci
npm run dev
npm run build   # vue-tsc + tsc，再由 vite 构建到 dist/
```

构建产物中的资源 URL 以 `/cubic/` 为前缀，适配 GitHub Pages。若要从其他路径提供服务，在运行
`npm run dev` / `npm run build` 前设置 `SITE_BASE=/`（或其他前缀）。

## 限制

- 不支持 Swarm、registry 登录和远程 context。
- Compose 命令需要 `PATH` 中有 `docker`；其余功能使用 Engine API。
- CPUI 自带语言（中文、日文、韩文）的文案会跟随界面语言；其他五种语言使用 CPUI 的英文回退。

## 许可证

Apache-2.0 —— 见 [LICENSE](LICENSE)。
