import type { MessageSchema } from './schema'

const de: MessageSchema = {
  meta: {
    title: 'Cubic — Ein nativer Docker-Desktop-Manager',
    description:
      'Ein in Rust geschriebener Docker-Desktop-Manager, dessen Oberfläche CPUI auf der CPU zeichnet — für Linux, macOS und Windows. Ohne WebView, GPU und Node-Runtime.',
  },
  nav: {
    features: 'Funktionen',
    screenshots: 'Oberfläche',
    install: 'Installation',
    languages: 'Sprachen',
    faq: 'FAQ',
    github: 'GitHub',
  },
  theme: {
    toggle: 'Zwischen hell und dunkel wechseln',
  },
  locale: {
    label: 'Sprache der Oberfläche',
  },
  hero: {
    badge: 'v0.1.1 ist da',
    tagline: 'Ein nativer Docker-Desktop in einer einzigen Binärdatei',
    description:
      'Cubic ist in Rust geschrieben, und seine Oberfläche wird von CPUI Pixel für Pixel auf der CPU gezeichnet — ohne WebView, ohne GPU und ohne Node-Runtime. Es spricht über bollard mit der Docker Engine API; Compose-Projekte rufen die docker-CLI auf.',
    download: 'Pakete für alle Plattformen',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'Auf GitHub ansehen',
    release: 'Versionshinweise',
    pages:
      'Übersicht · Container · Images · Netzwerke · Volumes · Compose · Image bauen · Ereignisse · Einstellungen',
  },
  highlight: {
    native: {
      title: 'Nativ und leicht',
      body: 'Eine kleine Binärdatei mit einer auf der CPU gezeichneten Oberfläche. Keine WebView, GPU oder Node-Runtime.',
    },
    control: {
      title: 'Volle Container-Kontrolle',
      body: 'Auflisten und filtern; starten, stoppen, neu starten und pausieren; Logs, Live-Statistiken, ein exec-Terminal und inspect.',
    },
    storage: {
      title: 'Images und Speicher',
      body: 'Images ziehen, taggen, entfernen, aufräumen und ansehen. Netzwerke und Volumes anlegen und entfernen und einen Container an ein Netzwerk hängen.',
    },
  },
  screenshots: {
    title: 'Oberfläche',
    subtitle: 'Neun Seiten, die sich Liste, Filter und Zeilenaktionen teilen.',
    note: 'Jedes Bild zeichnet examples/render.rs offscreen aus Beispieldaten — kein Daemon, keine echten Container dahinter.',
    light: 'Hell',
    dark: 'Dunkel',
  },
  feature: {
    overview: {
      name: 'Übersicht',
      body: 'Engine-Version, API-Version, Betriebssystem, Kernel, Storage-Treiber und Ressourcenanzahl.',
    },
    containers: {
      name: 'Container',
      body: 'Auflisten und filtern, starten / stoppen / neu starten / pausieren, Logs, Live-Statistiken, ein exec-Terminal, inspect, umbenennen und löschen. Beim Anlegen wählt man ein lokales Image oder gibt eine beliebige Referenz ein, dazu Ports, Volumes, Umgebungsvariablen, Befehl, Entrypoint, Netzwerk, Neustartrichtlinie, Arbeitsspeicher, CPU-Limit, Benutzer, Arbeitsverzeichnis, Labels, TTY und privilegierten Modus.',
    },
    images: {
      name: 'Images',
      body: 'Ziehen, taggen, entfernen, aufräumen und ansehen.',
    },
    networks: {
      name: 'Netzwerke',
      body: 'Anlegen und entfernen; ein Netzwerk kann auch einen bestehenden Container aufnehmen.',
    },
    volumes: {
      name: 'Volumes',
      body: 'Anlegen und entfernen.',
    },
    compose: {
      name: 'Compose',
      body: 'Projekte mit docker compose ls auflisten, dann up / down / restart / pull / logs — die Ausgabe erscheint direkt auf der Seite.',
    },
    build: {
      name: 'Image bauen',
      body: 'Ein Image aus einem Dockerfile und Build-Kontext über die Engine API bauen, mit Tag und --no-cache.',
    },
    events: {
      name: 'Ereignisse',
      body: 'Der Ereignisstrom des Daemons, der zugleich die betroffenen Seiten aktualisiert.',
    },
    settings: {
      name: 'Einstellungen',
      body: 'Design (System folgen, hell, dunkel), Sprache der Oberfläche und eine gemerkte Fenstergröße.',
    },
  },
  install: {
    title: 'Installation',
    subtitle:
      'v0.1.1 bietet Pakete für Linux, macOS und Windows auf der GitHub-Release-Seite.',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'Das deb herunterladen und mit dpkg installieren. Das Paket heißt klein geschrieben cubic, die installierte App heißt Cubic.',
    },
    source: {
      title: 'Aus dem Quelltext bauen',
      body: 'Benötigt Rust 1.89 oder neuer (Edition 2024). Repository klonen, dann bauen und starten.',
    },
    other: {
      title: 'macOS und Windows',
      body: 'Dieselben Metadaten in Cargo.toml steuern alle Formate: ein deb und ein AppImage unter Linux, eine MSI und eine NSIS-.exe unter Windows sowie .app- und .dmg-Bundles für Apple Silicon und Intel macOS. Wähle das passende Paket auf der GitHub-Release-Seite.',
    },
    config: {
      title: 'Konfiguration',
      body: 'Einstellungen liegen in einer JSON-Datei, die bei Änderungen geschrieben wird: Design, gewählte Sprache, Fenstergröße und die zuletzt verwendeten Compose- / Build-Eingaben.',
    },
  },
  requirements: {
    title: 'Voraussetzungen',
    engine: 'Eine erreichbare Docker Engine — der Standardsocket wird verwendet',
    rust: 'Rust 1.89 oder neuer zum Bauen (Edition 2024)',
    linux: 'Linux braucht X11- oder Wayland-Bibliotheken; das deb führt sie als Abhängigkeiten auf',
  },
  languages: {
    title: 'Acht Oberflächensprachen',
    body: 'Die Systemsprache wird beim ersten Start einmalig gewählt; Updates behalten die gespeicherte Wahl, und die Einstellungen können sie jederzeit ändern.',
    note: 'CPUIs eigene Texte (Chinesisch, Japanisch, Koreanisch) folgen der Sprache; die anderen fünf nutzen den englischen Rückfall von CPUI.',
  },
  limits: {
    title: 'Bekannte Einschränkungen',
    swarm: 'Kein Swarm, keine Registry-Anmeldung, keine entfernten Kontexte.',
    compose: 'Compose-Befehle brauchen docker im PATH; alles andere nutzt die Engine API.',
    cpui: 'CPUIs eigene Texte (Titel von Dateidialogen, Bearbeitungsmenüs) fallen außerhalb von Chinesisch, Japanisch, Koreanisch und Englisch auf Englisch zurück.',
  },
  faq: {
    title: 'FAQ',
    q1: 'Wie unterscheidet sich Cubic von Docker Desktop?',
    a1: 'Cubic bringt weder eine virtuelle Maschine noch eine Container-Runtime mit — es verbindet sich mit der Docker Engine, die bereits auf deinem Rechner läuft. Die Oberfläche wird auf der CPU gezeichnet und braucht daher keine WebView, GPU oder Node-Runtime.',
    q2: 'Kostet es etwas?',
    a2: 'Nein. Cubic ist Open Source unter Apache-2.0; Quelltext, Release und Änderungsprotokoll liegen in einem Repository.',
    q3: 'Kann es einen entfernten Docker-Host verwalten?',
    a3: 'Noch nicht. Entfernte Kontexte sind nicht abgedeckt, Cubic nutzt nur den Standard-Docker-Socket.',
  },
  footer: {
    license: 'Apache-2.0-Lizenz',
    source: 'Quelltext',
    changelog: 'Änderungsprotokoll',
    readme: 'README',
    issues: 'Issues',
    builtWith: 'Gebaut mit Vite und Vue',
  },
}

export default de
