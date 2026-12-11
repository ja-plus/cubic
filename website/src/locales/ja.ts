import type { MessageSchema } from './schema'

const ja: MessageSchema = {
  meta: {
    title: 'Cubic — ネイティブ Docker デスクトップマネージャー',
    description:
      'Rust で書かれ、UI を CPUI が CPU 上で描画する Docker デスクトップマネージャー。Linux、macOS、Windows に対応。WebView も GPU も Node ランタイムも不要。',
  },
  nav: {
    features: '機能',
    screenshots: 'インターフェース',
    install: 'インストール',
    languages: '言語',
    faq: 'よくある質問',
    github: 'GitHub',
  },
  theme: {
    toggle: 'ライトとダークを切り替える',
  },
  locale: {
    label: '表示言語',
  },
  hero: {
    badge: 'v0.1.1 をリリース',
    tagline: '1 つのバイナリに収まったネイティブ Docker デスクトップ',
    description:
      'Cubic は Rust で書かれ、UI は CPUI が CPU 上で 1 ピクセルずつ描画します。WebView も GPU も Node ランタイムもありません。Docker Engine API とは bollard 経由で通信し、Compose プロジェクトは docker コマンドを呼び出します。',
    download: '全プラットフォーム版をダウンロード',
    downloadMeta: 'v0.1.1 · Linux · macOS · Windows',
    github: 'GitHub で見る',
    release: 'リリースノート',
    pages:
      '概要 · コンテナ · イメージ · ネットワーク · ボリューム · Compose · イメージをビルド · イベント · 設定',
  },
  highlight: {
    native: {
      title: 'ネイティブで軽量',
      body: '小さなバイナリ 1 つで、UI は CPU 上で描画されます。WebView、GPU、Node ランタイムは不要です。',
    },
    control: {
      title: 'コンテナを完全に制御',
      body: '一覧と絞り込み、起動・停止・再起動・一時停止、ログ、リアルタイム統計、exec ターミナル、inspect。',
    },
    storage: {
      title: 'イメージとストレージ',
      body: 'イメージの取得、タグ付け、削除、prune、詳細表示。ネットワークとボリュームの作成・削除、コンテナへのネットワーク接続。',
    },
  },
  screenshots: {
    title: 'インターフェース',
    subtitle: '9 つのページが同じ一覧・絞り込み・行操作を共有しています。',
    note: 'どの画像も examples/render.rs がサンプルデータからオフスクリーンで描画したものです。daemon にも実際のコンテナにも接続していません。',
    light: 'ライト',
    dark: 'ダーク',
  },
  feature: {
    overview: {
      name: '概要',
      body: 'エンジンのバージョン、API バージョン、OS、カーネル、ストレージドライバー、リソース数。',
    },
    containers: {
      name: 'コンテナ',
      body: '一覧と絞り込み、起動 / 停止 / 再起動 / 一時停止、ログ、リアルタイム統計、exec ターミナル、inspect、名前変更、削除。作成時はローカルのイメージから選ぶか任意の参照を入力でき、ポート、ボリューム、環境変数、コマンド、エントリーポイント、ネットワーク、再起動ポリシー、メモリ、CPU 上限、ユーザー、作業ディレクトリ、ラベル、TTY、特権モードを設定できます。',
    },
    images: {
      name: 'イメージ',
      body: '取得、タグ付け、削除、prune、詳細表示。',
    },
    networks: {
      name: 'ネットワーク',
      body: '作成と削除。既存のコンテナをネットワークに接続することもできます。',
    },
    volumes: {
      name: 'ボリューム',
      body: '作成と削除。',
    },
    compose: {
      name: 'Compose',
      body: 'docker compose ls でプロジェクトを一覧し、up / down / restart / pull / logs を実行します。出力はページ内に表示されます。',
    },
    build: {
      name: 'イメージをビルド',
      body: 'Dockerfile とビルドコンテキストから Engine API 経由でイメージを構築します。タグと --no-cache も指定できます。',
    },
    events: {
      name: 'イベント',
      body: 'daemon 自身のイベントストリーム。関係するページも自動で更新されます。',
    },
    settings: {
      name: '設定',
      body: 'テーマ（システムに追従、ライト、ダーク）、表示言語、ウィンドウサイズの記憶。',
    },
  },
  install: {
    title: 'インストール',
    subtitle:
      'v0.1.1 は GitHub Release で Linux、macOS、Windows のパッケージを提供しています。',
    deb: {
      title: 'Debian / Ubuntu',
      body: 'deb をダウンロードして dpkg でインストールします。パッケージ名は小文字の cubic、インストール後のアプリ名は Cubic です。',
    },
    source: {
      title: 'ソースからビルド',
      body: 'Rust 1.89 以降（edition 2024）が必要です。リポジトリをクローンしてビルド・実行します。',
    },
    other: {
      title: 'macOS と Windows',
      body: 'Cargo.toml の同じメタデータですべての形式を生成します。Linux は deb と AppImage、Windows は MSI と NSIS .exe、Apple Silicon と Intel の macOS はそれぞれ .app と .dmg です。GitHub Release から platform に合うものを選んでください。',
    },
    config: {
      title: '設定ファイル',
      body: '設定は 1 つの JSON ファイルに保存され、変更時に書き込まれます。テーマ、選択した言語、ウィンドウサイズ、最後に使った Compose / ビルド入力です。',
    },
  },
  requirements: {
    title: '動作要件',
    engine: '到達可能な Docker Engine — デフォルトのソケットを使用します',
    rust: 'ビルドには Rust 1.89 以降（edition 2024）',
    linux: 'Linux には X11 または Wayland のライブラリが必要です。deb が依存関係として宣言しています',
  },
  languages: {
    title: '8 言語のインターフェース',
    body: '初回起動時にシステム言語から一度だけ選択されます。以降の更新では保存された選択を維持し、設定からいつでも変更できます。',
    note: 'CPUI 自身の文言（中国語・日本語・韓国語）は表示言語に従います。残り 5 言語は CPUI の英語フォールバックになります。',
  },
  limits: {
    title: '既知の制限',
    swarm: 'Swarm、registry ログイン、リモート context には対応していません。',
    compose: 'Compose コマンドには PATH 上の docker が必要です。それ以外は Engine API を使います。',
    cpui: 'ファイルダイアログのタイトルや編集メニューなど CPUI 自身の文言は、中国語・日本語・韓国語・英語以外では英語で表示されます。',
  },
  faq: {
    title: 'よくある質問',
    q1: 'Docker Desktop との違いは？',
    a1: 'Cubic は仮想マシンもコンテナランタイムも同梱しません。マシン上にある Docker Engine に接続します。UI は CPU 上で描画されるため、WebView、GPU、Node ランタイムは不要です。',
    q2: '有料ですか？',
    a2: 'いいえ。Cubic は Apache-2.0 のオープンソースで、ソース・リリース・変更履歴がすべて同じリポジトリにあります。',
    q3: 'リモートの Docker ホストを管理できますか？',
    a3: '現時点ではできません。リモート context は対象外で、Cubic はデフォルトの Docker ソケットのみを使用します。',
  },
  footer: {
    license: 'Apache-2.0 ライセンス',
    source: 'ソース',
    changelog: '変更履歴',
    readme: 'README',
    issues: 'Issue',
    builtWith: 'Vite と Vue で構築',
  },
}

export default ja
