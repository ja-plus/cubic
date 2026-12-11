/**
 * Chinese is the source language of the site, exactly as it is for the app's own
 * interface. Every other file in this folder is typed against `MessageSchema`, so a
 * missing or misspelled key fails `vue-tsc` instead of silently falling back at runtime.
 */
export default {
  meta: {
    title: 'Cubic — 原生 Docker 桌面管理器',
    description:
      '用 Rust 编写、界面由 CPUI 在 CPU 上绘制的 Docker 桌面管理器，支持 Linux、macOS 和 Windows。没有 WebView、GPU 或 Node 运行时。',
  },
  nav: {
    features: '功能',
    screenshots: '界面',
    install: '安装',
    languages: '语言',
    faq: '常见问题',
    github: 'GitHub',
  },
  theme: {
    toggle: '切换明暗主题',
  },
  locale: {
    label: '界面语言',
  },
  hero: {
    badge: 'v0.1.1 已发布',
    tagline: '一个二进制文件里的原生 Docker 桌面',
    description:
      'Cubic 用 Rust 编写，界面由 CPUI 在 CPU 上逐像素绘制 —— 没有 WebView，没有 GPU，也没有 Node 运行时。它通过 bollard 直连 Docker Engine API，Compose 项目则调用 docker 命令行。',
    download: '下载全平台安装包',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: '在 GitHub 上查看',
    release: '发布说明',
    pages: '概览 · 容器 · 镜像 · 网络 · 数据卷 · Compose · 构建镜像 · 事件 · 设置',
  },
  highlight: {
    native: {
      title: '原生且轻量',
      body: '只有一个小二进制文件，界面在 CPU 上渲染。没有 WebView、GPU 或 Node 运行时。',
    },
    control: {
      title: '完整的容器控制',
      body: '列表与筛选；启动、停止、重启、暂停；日志、实时统计、exec 终端和 inspect。',
    },
    storage: {
      title: '镜像与存储',
      body: '拉取、打标签、删除、清理和查看镜像；新建与删除网络和数据卷，并可把容器接入网络。',
    },
  },
  screenshots: {
    title: '界面',
    subtitle: '九个页面，共用同一套列表、筛选与行操作。',
    note: '每张图都由 examples/render.rs 使用示例数据离屏绘制 —— 不连接 daemon，背后也没有真实容器。',
    light: '浅色',
    dark: '深色',
  },
  feature: {
    overview: {
      name: '概览',
      body: '引擎版本、API 版本、操作系统、内核、存储驱动和资源数量。',
    },
    containers: {
      name: '容器',
      body: '列表与筛选，启动 / 停止 / 重启 / 暂停，日志、实时统计、exec 终端、inspect、重命名、删除；新建时可从本地镜像中选择（也可手动输入任意引用），并配置端口、数据卷、环境变量、命令、入口点、网络、重启策略、内存、CPU 限制、用户、工作目录、标签、TTY 和特权模式。',
    },
    images: {
      name: '镜像',
      body: '拉取、打标签、删除、清理和查看详情。',
    },
    networks: {
      name: '网络',
      body: '新建和删除，也可以把已有容器接入网络。',
    },
    volumes: {
      name: '数据卷',
      body: '新建和删除。',
    },
    compose: {
      name: 'Compose',
      body: '通过 docker compose ls 列出项目，然后执行 up / down / restart / pull / logs，输出直接显示在页面里。',
    },
    build: {
      name: '构建镜像',
      body: '通过 Engine API 使用 Dockerfile 和构建上下文构建镜像，可指定标签和 --no-cache。',
    },
    events: {
      name: '事件',
      body: 'daemon 自身的事件流，并会刷新受影响的页面。',
    },
    settings: {
      name: '设置',
      body: '主题（跟随系统、浅色、深色）、界面语言和记住的窗口大小。',
    },
  },
  install: {
    title: '安装',
    subtitle: 'v0.1.1 已在 GitHub Release 提供 Linux、macOS 和 Windows 的安装包。',
    deb: {
      title: 'Debian / Ubuntu',
      body: '下载 deb 包后用 dpkg 安装。包名是小写的 cubic，安装后的应用名是 Cubic。',
    },
    source: {
      title: '从源码构建',
      body: '需要 Rust 1.89 或更高版本（edition 2024）。克隆仓库后直接构建运行。',
    },
    other: {
      title: 'macOS 与 Windows',
      body: 'Cargo.toml 里的同一份元数据用于所有格式：Linux 出 deb 和 AppImage，Windows 出 MSI 和 NSIS .exe，Apple Silicon 与 Intel macOS 各出 .app + .dmg。到 GitHub Release 选择对应平台的安装包。',
    },
    config: {
      title: '配置文件',
      body: '设置保存在一个 JSON 文件里，变更时写入：主题、所选语言、窗口大小，以及上次使用的 Compose / 构建输入。',
    },
  },
  requirements: {
    title: '环境要求',
    engine: '可访问的 Docker Engine —— 默认使用默认 socket',
    rust: 'Rust 1.89 或更高版本（edition 2024）',
    linux: 'Linux 需要 X11 或 Wayland 库；deb 包已把它们列为依赖',
  },
  languages: {
    title: '八种界面语言',
    body: '首次启动时只根据系统语言选择一次；后续更新沿用已保存的选择，也可以在设置里随时修改。',
    note: 'CPUI 自带语言（中文、日文、韩文）的文案会跟随界面语言；其他五种语言使用 CPUI 的英文回退。',
  },
  limits: {
    title: '已知限制',
    swarm: '不支持 Swarm、registry 登录和远程 context。',
    compose: 'Compose 命令需要 PATH 中有 docker；其余功能使用 Engine API。',
    cpui: '文件对话框标题、编辑菜单等 CPUI 自带文案，中文、日文、韩文和英文之外的语言会显示英文。',
  },
  faq: {
    title: '常见问题',
    q1: 'Cubic 和 Docker Desktop 有什么区别？',
    a1: 'Cubic 不自带虚拟机，也不带容器运行时 —— 它连接你机器上已有的 Docker Engine。界面在 CPU 上绘制，因此不需要 WebView、GPU 或 Node 运行时。',
    q2: '需要付费吗？',
    a2: '不需要。Cubic 以 Apache-2.0 许可开源，源码、发布包和变更日志都在同一个仓库里。',
    q3: '能连远程的 Docker 主机吗？',
    a3: '目前不能。远程 context 不在支持范围内，Cubic 只使用默认的 Docker socket。',
  },
  footer: {
    license: 'Apache-2.0 许可',
    source: '源码',
    changelog: '变更日志',
    readme: 'README',
    issues: '问题反馈',
    builtWith: '用 Vite 与 Vue 构建',
  },
}
