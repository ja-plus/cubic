import type { MessageSchema } from './schema'

const fr: MessageSchema = {
  meta: {
    title: 'Cubic — Un gestionnaire Docker natif pour le bureau',
    description:
      'Un gestionnaire Docker écrit en Rust, dont l’interface est dessinée sur le CPU par CPUI — pour Linux, macOS et Windows. Sans WebView, sans GPU et sans runtime Node.',
  },
  nav: {
    features: 'Fonctions',
    screenshots: 'Interface',
    install: 'Installation',
    languages: 'Langues',
    faq: 'FAQ',
    github: 'GitHub',
  },
  theme: {
    toggle: 'Basculer entre clair et sombre',
  },
  locale: {
    label: 'Langue de l’interface',
  },
  hero: {
    badge: 'v0.1.1 est disponible',
    tagline: 'Un Docker de bureau natif dans un seul binaire',
    description:
      'Cubic est écrit en Rust et son interface est dessinée pixel par pixel sur le CPU par CPUI — sans WebView, sans GPU et sans runtime Node. Il dialogue avec l’API Docker Engine via bollard ; les projets Compose appellent la CLI docker.',
    download: 'Télécharger pour toutes les plateformes',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'Voir sur GitHub',
    release: 'Notes de version',
    pages:
      'Vue d’ensemble · Conteneurs · Images · Réseaux · Volumes · Compose · Construire une image · Événements · Paramètres',
  },
  highlight: {
    native: {
      title: 'Natif et léger',
      body: 'Un petit binaire avec une interface dessinée sur le CPU. Sans WebView, GPU ni runtime Node.',
    },
    control: {
      title: 'Contrôle complet des conteneurs',
      body: 'Lister et filtrer ; démarrer, arrêter, redémarrer et mettre en pause ; journaux, statistiques en direct, terminal exec et inspect.',
    },
    storage: {
      title: 'Images et stockage',
      body: 'Tirer, taguer, supprimer, nettoyer et inspecter les images. Créer et supprimer réseaux et volumes, et raccorder un conteneur à un réseau.',
    },
  },
  screenshots: {
    title: 'Interface',
    subtitle: 'Neuf pages qui partagent la même liste, le même filtre et les mêmes actions de ligne.',
    note: 'Chaque image est dessinée hors écran par examples/render.rs à partir de données d’exemple — aucun daemon, aucun vrai conteneur derrière.',
    light: 'Clair',
    dark: 'Sombre',
  },
  feature: {
    overview: {
      name: 'Vue d’ensemble',
      body: 'Version du moteur, version de l’API, système d’exploitation, noyau, pilote de stockage et nombre de ressources.',
    },
    containers: {
      name: 'Conteneurs',
      body: 'Lister et filtrer, démarrer / arrêter / redémarrer / mettre en pause, journaux, statistiques en direct, terminal exec, inspect, renommer et supprimer. La création choisit une image locale ou accepte toute référence saisie, avec ports, volumes, variables d’environnement, commande, entrypoint, réseau, politique de redémarrage, mémoire, limite de CPU, utilisateur, répertoire de travail, labels, TTY et mode privilégié.',
    },
    images: {
      name: 'Images',
      body: 'Tirer, taguer, supprimer, nettoyer et inspecter.',
    },
    networks: {
      name: 'Réseaux',
      body: 'Créer et supprimer ; un réseau peut aussi accueillir un conteneur existant.',
    },
    volumes: {
      name: 'Volumes',
      body: 'Créer et supprimer.',
    },
    compose: {
      name: 'Compose',
      body: 'Lister les projets avec docker compose ls, puis up / down / restart / pull / logs, la sortie s’affichant dans la page.',
    },
    build: {
      name: 'Construire une image',
      body: 'Construire une image depuis un Dockerfile et un contexte de build via l’API Engine, avec tag et --no-cache.',
    },
    events: {
      name: 'Événements',
      body: 'Le flux d’événements du daemon, qui actualise aussi les pages concernées.',
    },
    settings: {
      name: 'Paramètres',
      body: 'Thème (suivre le système, clair, sombre), langue de l’interface et taille de fenêtre mémorisée.',
    },
  },
  install: {
    title: 'Installation',
    subtitle:
      'v0.1.1 fournit des paquets pour Linux, macOS et Windows sur la page GitHub Release.',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'Téléchargez le deb puis installez-le avec dpkg. Le paquet s’écrit cubic en minuscules ; l’application installée s’appelle Cubic.',
    },
    source: {
      title: 'Construire depuis les sources',
      body: 'Il faut Rust 1.89 ou plus récent (édition 2024). Clonez le dépôt, puis compilez et lancez.',
    },
    other: {
      title: 'macOS et Windows',
      body: 'Les mêmes métadonnées dans Cargo.toml pilotent tous les formats : un deb et un AppImage sous Linux, un MSI et un .exe NSIS sous Windows, et des bundles .app + .dmg pour macOS Apple Silicon et Intel. Choisissez celui de votre plateforme sur la page GitHub Release.',
    },
    config: {
      title: 'Configuration',
      body: 'Les réglages vivent dans un fichier JSON, écrit à chaque changement : thème, langue choisie, taille de fenêtre et dernières entrées Compose / build.',
    },
  },
  requirements: {
    title: 'Prérequis',
    engine: 'Un Docker Engine accessible — le socket par défaut est utilisé',
    rust: 'Rust 1.89 ou plus récent pour compiler (édition 2024)',
    linux: 'Linux a besoin des bibliothèques X11 ou Wayland ; le deb les déclare en dépendances',
  },
  languages: {
    title: 'Huit langues d’interface',
    body: 'La langue du système est choisie une seule fois au premier lancement ; les mises à jour gardent ce choix, et les paramètres permettent de le changer à tout moment.',
    note: 'Les textes propres à CPUI (chinois, japonais, coréen) suivent la langue ; les cinq autres utilisent le repli anglais de CPUI.',
  },
  limits: {
    title: 'Limites connues',
    swarm: 'Pas de Swarm, pas de connexion au registry, pas de contextes distants.',
    compose: 'Les commandes Compose exigent docker dans le PATH ; tout le reste utilise l’API Engine.',
    cpui: 'Les textes propres à CPUI (titres de dialogues de fichiers, menus d’édition) s’affichent en anglais hors du chinois, du japonais, du coréen et de l’anglais.',
  },
  faq: {
    title: 'FAQ',
    q1: 'En quoi Cubic diffère-t-il de Docker Desktop ?',
    a1: 'Cubic n’embarque ni machine virtuelle ni runtime de conteneurs — il se connecte au Docker Engine déjà présent sur votre machine. L’interface est dessinée sur le CPU, donc sans WebView, GPU ni runtime Node.',
    q2: 'Est-ce payant ?',
    a2: 'Non. Cubic est open source sous Apache-2.0 ; le code, la version publiée et le journal des modifications sont dans le même dépôt.',
    q3: 'Peut-il gérer un hôte Docker distant ?',
    a3: 'Pas encore. Les contextes distants ne sont pas couverts : Cubic n’utilise que le socket Docker par défaut.',
  },
  footer: {
    license: 'Licence Apache-2.0',
    source: 'Sources',
    changelog: 'Journal des modifications',
    readme: 'README',
    issues: 'Tickets',
    builtWith: 'Construit avec Vite et Vue',
  },
}

export default fr
