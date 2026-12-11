import type { MessageSchema } from './schema'

const ko: MessageSchema = {
  meta: {
    title: 'Cubic — 네이티브 Docker 데스크톱 매니저',
    description:
      'Rust로 작성되고 CPUI가 CPU에서 UI를 그리는 Docker 데스크톱 매니저입니다. Linux, macOS, Windows를 지원하며 WebView, GPU, Node 런타임이 필요 없습니다.',
  },
  nav: {
    features: '기능',
    screenshots: '인터페이스',
    install: '설치',
    languages: '언어',
    faq: '자주 묻는 질문',
    github: 'GitHub',
  },
  theme: {
    toggle: '라이트/다크 전환',
  },
  locale: {
    label: '인터페이스 언어',
  },
  hero: {
    badge: 'v0.1.1 출시',
    tagline: '하나의 바이너리에 담긴 네이티브 Docker 데스크톱',
    description:
      'Cubic은 Rust로 작성되었으며 UI는 CPUI가 CPU에서 픽셀 단위로 그립니다. WebView도, GPU도, Node 런타임도 없습니다. Docker Engine API는 bollard로 통신하고, Compose 프로젝트는 docker CLI를 호출합니다.',
    download: '모든 플랫폼용 다운로드',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'GitHub에서 보기',
    release: '릴리스 노트',
    pages:
      '개요 · 컨테이너 · 이미지 · 네트워크 · 볼륨 · Compose · 이미지 빌드 · 이벤트 · 설정',
  },
  highlight: {
    native: {
      title: '네이티브이자 가벼움',
      body: '작은 바이너리 하나에 UI는 CPU에서 렌더링됩니다. WebView, GPU, Node 런타임이 필요 없습니다.',
    },
    control: {
      title: '완전한 컨테이너 제어',
      body: '목록과 필터, 시작·중지·재시작·일시정지, 로그, 실시간 통계, exec 터미널, inspect.',
    },
    storage: {
      title: '이미지와 스토리지',
      body: '이미지 pull, 태그, 삭제, prune, 상세 보기. 네트워크와 볼륨 생성·삭제, 컨테이너를 네트워크에 연결.',
    },
  },
  screenshots: {
    title: '인터페이스',
    subtitle: '아홉 개의 페이지가 같은 목록, 필터, 행 동작을 공유합니다.',
    note: '모든 스크린샷은 examples/render.rs가 샘플 데이터로 오프스크린에서 그린 것입니다. daemon에도, 실제 컨테이너에도 연결하지 않습니다.',
    light: '라이트',
    dark: '다크',
  },
  feature: {
    overview: {
      name: '개요',
      body: '엔진 버전, API 버전, OS, 커널, 스토리지 드라이버, 리소스 개수.',
    },
    containers: {
      name: '컨테이너',
      body: '목록과 필터, 시작 / 중지 / 재시작 / 일시정지, 로그, 실시간 통계, exec 터미널, inspect, 이름 변경, 삭제. 생성할 때는 로컬 이미지에서 고르거나 임의의 참조를 입력할 수 있고, 포트, 볼륨, 환경 변수, 명령, 엔트리포인트, 네트워크, 재시작 정책, 메모리, CPU 제한, 사용자, 작업 디렉터리, 레이블, TTY, 특권 모드를 설정합니다.',
    },
    images: {
      name: '이미지',
      body: 'pull, 태그, 삭제, prune, 상세 보기.',
    },
    networks: {
      name: '네트워크',
      body: '생성과 삭제, 기존 컨테이너를 네트워크에 연결.',
    },
    volumes: {
      name: '볼륨',
      body: '생성과 삭제.',
    },
    compose: {
      name: 'Compose',
      body: 'docker compose ls로 프로젝트를 나열한 뒤 up / down / restart / pull / logs를 실행하고, 출력을 페이지 안에 표시합니다.',
    },
    build: {
      name: '이미지 빌드',
      body: 'Dockerfile과 빌드 컨텍스트로 Engine API를 통해 이미지를 빌드합니다. 태그와 --no-cache도 지정할 수 있습니다.',
    },
    events: {
      name: '이벤트',
      body: 'daemon 자체의 이벤트 스트림이며, 영향을 받은 페이지도 함께 갱신합니다.',
    },
    settings: {
      name: '설정',
      body: '테마(시스템 따르기, 라이트, 다크), 인터페이스 언어, 기억되는 창 크기.',
    },
  },
  install: {
    title: '설치',
    subtitle:
      'v0.1.1은 GitHub Release에서 Linux, macOS, Windows용 패키지를 제공합니다.',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'deb를 내려받아 dpkg로 설치합니다. 패키지 이름은 소문자 cubic이고, 설치된 앱 이름은 Cubic입니다.',
    },
    source: {
      title: '소스에서 빌드',
      body: 'Rust 1.89 이상(edition 2024)이 필요합니다. 저장소를 클론한 뒤 빌드하고 실행하세요.',
    },
    other: {
      title: 'macOS와 Windows',
      body: 'Cargo.toml의 같은 메타데이터로 모든 형식을 만듭니다. Linux는 deb와 AppImage, Windows는 MSI와 NSIS .exe, Apple Silicon과 Intel macOS는 각각 .app와 .dmg입니다. GitHub Release에서 플랫폼에 맞는 것을 선택하세요.',
    },
    config: {
      title: '설정 파일',
      body: '설정은 JSON 파일 하나에 저장되며 변경될 때 기록됩니다. 테마, 선택한 언어, 창 크기, 마지막으로 사용한 Compose / 빌드 입력입니다.',
    },
  },
  requirements: {
    title: '요구 사항',
    engine: '접근 가능한 Docker Engine — 기본 소켓을 사용합니다',
    rust: '빌드에 Rust 1.89 이상(edition 2024)',
    linux: 'Linux에는 X11 또는 Wayland 라이브러리가 필요하며, deb가 의존성으로 명시합니다',
  },
  languages: {
    title: '여덟 가지 인터페이스 언어',
    body: '첫 실행 때 시스템 언어를 한 번만 선택합니다. 이후 업데이트는 저장된 선택을 유지하며, 설정에서 언제든 바꿀 수 있습니다.',
    note: 'CPUI 자체 문구(중국어, 일본어, 한국어)는 인터페이스 언어를 따르고, 나머지 다섯 언어는 CPUI의 영어 폴백을 사용합니다.',
  },
  limits: {
    title: '알려진 제한',
    swarm: 'Swarm, registry 로그인, 원격 context는 지원하지 않습니다.',
    compose: 'Compose 명령에는 PATH에 docker가 있어야 하며, 나머지는 Engine API를 사용합니다.',
    cpui: '파일 대화상자 제목, 편집 메뉴 등 CPUI 자체 문구는 중국어, 일본어, 한국어, 영어 밖에서는 영어로 표시됩니다.',
  },
  faq: {
    title: '자주 묻는 질문',
    q1: 'Docker Desktop과 무엇이 다른가요?',
    a1: 'Cubic은 가상 머신도 컨테이너 런타임도 함께 제공하지 않습니다. 기기에 이미 있는 Docker Engine에 연결합니다. UI를 CPU에서 그리므로 WebView, GPU, Node 런타임이 필요 없습니다.',
    q2: '유료인가요?',
    a2: '아니요. Cubic은 Apache-2.0 오픈 소스이며, 소스와 릴리스, 변경 로그가 모두 같은 저장소에 있습니다.',
    q3: '원격 Docker 호스트를 관리할 수 있나요?',
    a3: '아직은 아닙니다. 원격 context는 지원 범위 밖이라 Cubic은 기본 Docker 소켓만 사용합니다.',
  },
  footer: {
    license: 'Apache-2.0 라이선스',
    source: '소스',
    changelog: '변경 로그',
    readme: 'README',
    issues: 'Issue',
    builtWith: 'Vite와 Vue로 제작',
  },
}

export default ko
