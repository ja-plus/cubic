import type { MessageSchema } from './schema'

const en: MessageSchema = {
  meta: {
    title: 'Cubic — A native Docker desktop manager',
    description:
      'A Docker desktop manager written in Rust and drawn on the CPU with CPUI, for Linux, macOS and Windows. No WebView, no GPU and no Node runtime.',
  },
  nav: {
    features: 'Features',
    screenshots: 'Interface',
    install: 'Install',
    languages: 'Languages',
    faq: 'FAQ',
    github: 'GitHub',
  },
  theme: {
    toggle: 'Switch between light and dark',
  },
  locale: {
    label: 'Interface language',
  },
  hero: {
    badge: 'v0.1.1 is out',
    tagline: 'A native Docker desktop in one binary',
    description:
      'Cubic is written in Rust and its interface is drawn pixel by pixel on the CPU with CPUI — no WebView, no GPU and no Node runtime. It talks to the Docker Engine API through bollard; Compose projects shell out to the docker CLI.',
    download: 'Download for all platforms',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'View on GitHub',
    release: 'Release notes',
    pages:
      'Overview · Containers · Images · Networks · Volumes · Compose · Build image · Events · Settings',
  },
  highlight: {
    native: {
      title: 'Native and light',
      body: 'One small binary with a CPU-rendered interface. No WebView, GPU or Node runtime.',
    },
    control: {
      title: 'Full container control',
      body: 'List and filter; start, stop, restart and pause; logs, live stats, an exec terminal and inspect.',
    },
    storage: {
      title: 'Images and storage',
      body: 'Pull, tag, remove, prune and inspect images. Create and remove networks and volumes, and attach a container to a network.',
    },
  },
  screenshots: {
    title: 'Interface',
    subtitle: 'Nine pages sharing one list, filter and row-action design.',
    note: 'Every screenshot is drawn offscreen by examples/render.rs from sample data — no daemon, no real containers behind them.',
    light: 'Light',
    dark: 'Dark',
  },
  feature: {
    overview: {
      name: 'Overview',
      body: 'Engine version, API version, OS, kernel, storage driver and resource counts.',
    },
    containers: {
      name: 'Containers',
      body: 'List and filter, start / stop / restart / pause, logs, live stats, an exec terminal, inspect, rename and delete. Creating one takes an image from the local ones or any reference typed in, plus ports, volumes, environment, command, entrypoint, network, restart policy, memory, CPU limit, user, workdir, labels, TTY and privileged mode.',
    },
    images: {
      name: 'Images',
      body: 'Pull, tag, remove, prune and inspect.',
    },
    networks: {
      name: 'Networks',
      body: 'Create and remove, and attach an existing container to a network.',
    },
    volumes: {
      name: 'Volumes',
      body: 'Create and remove.',
    },
    compose: {
      name: 'Compose',
      body: 'List projects from docker compose ls, then up / down / restart / pull / logs with the output shown in the page.',
    },
    build: {
      name: 'Build image',
      body: 'Build an image from a Dockerfile and build context through the Engine API, with tag and --no-cache.',
    },
    events: {
      name: 'Events',
      body: "The daemon's own event stream, which also refreshes the touched pages.",
    },
    settings: {
      name: 'Settings',
      body: 'Theme (follow the system, light, dark), interface language and a remembered window size.',
    },
  },
  install: {
    title: 'Install',
    subtitle:
      'v0.1.1 ships packages for Linux, macOS and Windows on the GitHub release page.',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'Download the deb and install it with dpkg. The package is lowercase cubic; the installed app is named Cubic.',
    },
    source: {
      title: 'Build from source',
      body: 'Needs Rust 1.89 or newer (edition 2024). Clone the repository, then build and run.',
    },
    other: {
      title: 'macOS and Windows',
      body: 'The same metadata in Cargo.toml drives every format: a deb and an AppImage on Linux, an MSI and an NSIS .exe on Windows, and .app + .dmg bundles on both Apple Silicon and Intel macOS. Pick the one for your platform on the GitHub release page.',
    },
    config: {
      title: 'Configuration',
      body: 'Settings live in one JSON file, written when they change: the theme, the chosen language, the window size and the last Compose / build inputs.',
    },
  },
  requirements: {
    title: 'Requirements',
    engine: 'A reachable Docker Engine — the default socket is used',
    rust: 'Rust 1.89 or newer to build (edition 2024)',
    linux: 'Linux needs X11 or Wayland libraries; the deb lists them as dependencies',
  },
  languages: {
    title: 'Eight interface languages',
    body: 'The system language is chosen once on first launch; updates keep the saved choice, and Settings can change it at any time.',
    note: "CPUI's own text follows the language where it has a built-in locale (Chinese, Japanese, Korean); the other five use CPUI's English fallback.",
  },
  limits: {
    title: 'Known limitations',
    swarm: 'No Swarm, no registry login, no remote contexts.',
    compose: 'Compose commands need the docker binary on PATH; everything else uses the Engine API.',
    cpui: "CPUI's own text (file-dialog titles, edit menus) falls back to English outside Chinese, Japanese, Korean and English.",
  },
  faq: {
    title: 'FAQ',
    q1: 'How is Cubic different from Docker Desktop?',
    a1: 'Cubic ships no virtual machine and no container runtime — it connects to the Docker Engine already on your machine. Its interface is drawn on the CPU, so it needs no WebView, GPU or Node runtime.',
    q2: 'Does it cost anything?',
    a2: 'No. Cubic is open source under Apache-2.0; the source, the release and the changelog all live in one repository.',
    q3: 'Can it manage a remote Docker host?',
    a3: 'Not yet. Remote contexts are out of scope, so Cubic uses the default Docker socket only.',
  },
  footer: {
    license: 'Apache-2.0 license',
    source: 'Source',
    changelog: 'Changelog',
    readme: 'README',
    issues: 'Issues',
    builtWith: 'Built with Vite and Vue',
  },
}

export default en
