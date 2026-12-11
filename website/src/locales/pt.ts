import type { MessageSchema } from './schema'

const pt: MessageSchema = {
  meta: {
    title: 'Cubic — Um gestor nativo de Docker para desktop',
    description:
      'Um gestor de Docker escrito em Rust, com a interface desenhada na CPU pelo CPUI — para Linux, macOS e Windows. Sem WebView, GPU ou runtime Node.',
  },
  nav: {
    features: 'Funcionalidades',
    screenshots: 'Interface',
    install: 'Instalação',
    languages: 'Idiomas',
    faq: 'Perguntas frequentes',
    github: 'GitHub',
  },
  theme: {
    toggle: 'Alternar entre claro e escuro',
  },
  locale: {
    label: 'Idioma da interface',
  },
  hero: {
    badge: 'v0.1.1 já está disponível',
    tagline: 'Um Docker desktop nativo num único binário',
    description:
      'O Cubic é escrito em Rust e a sua interface é desenhada pixel a pixel na CPU pelo CPUI — sem WebView, sem GPU e sem runtime Node. Comunica com a Docker Engine API através do bollard; os projetos Compose chamam a CLI docker.',
    download: 'Transferir para todas as plataformas',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'Ver no GitHub',
    release: 'Notas de versão',
    pages:
      'Visão geral · Contêineres · Imagens · Redes · Volumes · Compose · Construir imagem · Eventos · Configurações',
  },
  highlight: {
    native: {
      title: 'Nativo e leve',
      body: 'Um pequeno binário com a interface desenhada na CPU. Sem WebView, GPU ou runtime Node.',
    },
    control: {
      title: 'Controlo total dos contêineres',
      body: 'Listar e filtrar; iniciar, parar, reiniciar e pausar; logs, estatísticas em tempo real, terminal exec e inspect.',
    },
    storage: {
      title: 'Imagens e armazenamento',
      body: 'Puxar, etiquetar, remover, limpar e inspecionar imagens. Criar e remover redes e volumes e ligar um contêiner a uma rede.',
    },
  },
  screenshots: {
    title: 'Interface',
    subtitle: 'Nove páginas que partilham a mesma lista, filtro e ações de linha.',
    note: 'Todas as imagens são desenhadas fora do ecrã por examples/render.rs a partir de dados de exemplo — sem daemon nem contêineres reais por trás.',
    light: 'Claro',
    dark: 'Escuro',
  },
  feature: {
    overview: {
      name: 'Visão geral',
      body: 'Versão do motor, versão da API, sistema operativo, kernel, driver de armazenamento e contagem de recursos.',
    },
    containers: {
      name: 'Contêineres',
      body: 'Listar e filtrar, iniciar / parar / reiniciar / pausar, logs, estatísticas em tempo real, terminal exec, inspect, renomear e apagar. Ao criar, escolhe-se uma imagem local ou escreve-se qualquer referência, com portas, volumes, variáveis de ambiente, comando, entrypoint, rede, política de reinício, memória, limite de CPU, utilizador, diretório de trabalho, labels, TTY e modo privilegiado.',
    },
    images: {
      name: 'Imagens',
      body: 'Puxar, etiquetar, remover, limpar e inspecionar.',
    },
    networks: {
      name: 'Redes',
      body: 'Criar e remover; uma rede também pode receber um contêiner existente.',
    },
    volumes: {
      name: 'Volumes',
      body: 'Criar e remover.',
    },
    compose: {
      name: 'Compose',
      body: 'Listar projetos com docker compose ls e depois up / down / restart / pull / logs, com a saída mostrada na página.',
    },
    build: {
      name: 'Construir imagem',
      body: 'Construir uma imagem a partir de um Dockerfile e de um contexto de build através da Engine API, com tag e --no-cache.',
    },
    events: {
      name: 'Eventos',
      body: 'O fluxo de eventos do próprio daemon, que também atualiza as páginas afetadas.',
    },
    settings: {
      name: 'Configurações',
      body: 'Tema (seguir o sistema, claro, escuro), idioma da interface e tamanho de janela memorizado.',
    },
  },
  install: {
    title: 'Instalação',
    subtitle:
      'A v0.1.1 disponibiliza pacotes para Linux, macOS e Windows na página de Release do GitHub.',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'Transfira o deb e instale-o com dpkg. O pacote escreve-se cubic em minúsculas; a aplicação instalada chama-se Cubic.',
    },
    source: {
      title: 'Compilar a partir do código',
      body: 'Requer Rust 1.89 ou mais recente (edição 2024). Clone o repositório e depois compile e execute.',
    },
    other: {
      title: 'macOS e Windows',
      body: 'Os mesmos metadados em Cargo.toml servem todos os formatos: um deb e um AppImage no Linux, um MSI e um .exe NSIS no Windows, e pacotes .app + .dmg para macOS Apple Silicon e Intel. Escolha o da sua plataforma na página de Release do GitHub.',
    },
    config: {
      title: 'Configuração',
      body: 'As definições ficam num ficheiro JSON, escrito quando mudam: tema, idioma escolhido, tamanho da janela e as últimas entradas de Compose / build.',
    },
  },
  requirements: {
    title: 'Requisitos',
    engine: 'Um Docker Engine acessível — é usado o socket predefinido',
    rust: 'Rust 1.89 ou mais recente para compilar (edição 2024)',
    linux: 'O Linux precisa das bibliotecas X11 ou Wayland; o deb declara-as como dependências',
  },
  languages: {
    title: 'Oito idiomas de interface',
    body: 'O idioma do sistema é escolhido uma única vez no primeiro arranque; as atualizações mantêm essa escolha, e as Configurações podem alterá-la a qualquer momento.',
    note: 'Os textos do próprio CPUI (chinês, japonês, coreano) seguem o idioma; os outros cinco usam o fallback em inglês do CPUI.',
  },
  limits: {
    title: 'Limitações conhecidas',
    swarm: 'Sem Swarm, sem login no registry e sem contexts remotos.',
    compose: 'Os comandos Compose precisam de docker no PATH; tudo o resto usa a Engine API.',
    cpui: 'Os textos do próprio CPUI (títulos de diálogos de ficheiros, menus de edição) aparecem em inglês fora de chinês, japonês, coreano e inglês.',
  },
  faq: {
    title: 'Perguntas frequentes',
    q1: 'Em que difere o Cubic do Docker Desktop?',
    a1: 'O Cubic não traz máquina virtual nem runtime de contêineres — liga-se ao Docker Engine que já está na sua máquina. A interface é desenhada na CPU, por isso não precisa de WebView, GPU ou runtime Node.',
    q2: 'Tem algum custo?',
    a2: 'Não. O Cubic é open source sob Apache-2.0; o código, a versão publicada e o registo de alterações estão todos no mesmo repositório.',
    q3: 'Consegue gerir um host Docker remoto?',
    a3: 'Ainda não. Os contexts remotos estão fora do âmbito, por isso o Cubic usa apenas o socket Docker predefinido.',
  },
  footer: {
    license: 'Licença Apache-2.0',
    source: 'Código',
    changelog: 'Registo de alterações',
    readme: 'README',
    issues: 'Issues',
    builtWith: 'Feito com Vite e Vue',
  },
}

export default pt
