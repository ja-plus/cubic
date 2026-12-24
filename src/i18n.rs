//! Interface translations. Chinese is the key: the original strings stay readable in the
//! source and a missing translation falls back to it. The active language lives in an atomic so
//! both the UI thread and the Docker worker can format messages with it.

use cpui::{Locale, preferred_languages};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// The eight languages offered in Settings, ordered as the radio buttons draw them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "zh")]
    Chinese,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "ko")]
    Korean,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "pt")]
    Portuguese,
    #[serde(rename = "ru")]
    Russian,
}

impl Language {
    pub const ALL: [Self; 8] = [
        Self::Chinese,
        Self::English,
        Self::Japanese,
        Self::Korean,
        Self::German,
        Self::French,
        Self::Portuguese,
        Self::Russian,
    ];

    /// Value / label pairs for `ui.select` in Settings.
    pub const OPTIONS: [(Self, &'static str); 8] = [
        (Self::Chinese, Self::Chinese.native_name()),
        (Self::English, Self::English.native_name()),
        (Self::Japanese, Self::Japanese.native_name()),
        (Self::Korean, Self::Korean.native_name()),
        (Self::German, Self::German.native_name()),
        (Self::French, Self::French.native_name()),
        (Self::Portuguese, Self::Portuguese.native_name()),
        (Self::Russian, Self::Russian.native_name()),
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Chinese => "zh",
            Self::English => "en",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::German => "de",
            Self::French => "fr",
            Self::Portuguese => "pt",
            Self::Russian => "ru",
        }
    }

    /// Native names avoid translating the language names themselves.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::Chinese => "简体中文",
            Self::English => "English",
            Self::Japanese => "日本語",
            Self::Korean => "한국어",
            Self::German => "Deutsch",
            Self::French => "Français",
            Self::Portuguese => "Português",
            Self::Russian => "Русский",
        }
    }

    /// The framework's built-in text, such as file-dialog titles and edit menus. CPUI has no
    /// built-in German, French, Portuguese or Russian locale; those fall back to English while
    /// the application's own text is fully translated.
    pub fn locale(self) -> Locale {
        match self {
            Self::Chinese => Locale::zh_cn(),
            Self::Japanese => Locale::ja(),
            Self::Korean => Locale::ko(),
            _ => Locale::en(),
        }
    }

    /// `CUBIC_LANG` is a developer override for offscreen renders and screenshots; the saved
    /// settings file wins on every other launch.
    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        let primary = code.split(['-', '_']).next()?;
        Self::ALL
            .iter()
            .copied()
            .find(|language| language.code() == primary)
    }

    /// The system language, consulted only when the settings file has none yet. An app update
    /// keeps the saved choice and never reaches this.
    pub fn detect() -> Self {
        if let Ok(override_code) = std::env::var("CUBIC_LANG") {
            if let Some(language) = Self::from_code(&override_code) {
                return language;
            }
        }
        for tag in preferred_languages() {
            if let Some(language) = Self::from_code(&tag) {
                return language;
            }
        }
        Self::Chinese
    }
}

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(language: Language) {
    LANGUAGE.store(language as u8, Ordering::Relaxed);
}

pub fn current() -> Language {
    match LANGUAGE.load(Ordering::Relaxed) {
        1 => Language::English,
        2 => Language::Japanese,
        3 => Language::Korean,
        4 => Language::German,
        5 => Language::French,
        6 => Language::Portuguese,
        7 => Language::Russian,
        _ => Language::Chinese,
    }
}

type Phrase = (&'static str, [&'static str; 7]);

static PHRASES: &[Phrase] = &[
    (
        "正在连接 Docker…",
        [
            "Connecting to Docker…",
            "Docker に接続中…",
            "Docker에 연결 중…",
            "Verbindung zu Docker wird hergestellt…",
            "Connexion à Docker…",
            "Conectando ao Docker…",
            "Подключение к Docker…",
        ],
    ),
    (
        "已连接 Docker Engine",
        [
            "Connected to Docker Engine",
            "Docker Engine に接続しました",
            "Docker Engine에 연결됨",
            "Mit Docker Engine verbunden",
            "Connecté à Docker Engine",
            "Conectado ao Docker Engine",
            "Подключено к Docker Engine",
        ],
    ),
    (
        "保存设置失败：{error}",
        [
            "Failed to save settings: {error}",
            "設定の保存に失敗しました: {error}",
            "설정 저장 실패: {error}",
            "Einstellungen konnten nicht gespeichert werden: {error}",
            "Échec de l'enregistrement des paramètres : {error}",
            "Falha ao salvar as configurações: {error}",
            "Не удалось сохранить настройки: {error}",
        ],
    ),
    (
        "运行中",
        [
            "Running",
            "実行中",
            "실행 중",
            "Läuft",
            "En cours d'exécution",
            "Em execução",
            "Работает",
        ],
    ),
    (
        "已暂停",
        [
            "Paused",
            "一時停止中",
            "일시 정지됨",
            "Pausiert",
            "En pause",
            "Pausado",
            "Приостановлен",
        ],
    ),
    (
        "重启中",
        [
            "Restarting",
            "再起動中",
            "다시 시작 중",
            "Wird neu gestartet",
            "Redémarrage",
            "Reiniciando",
            "Перезапускается",
        ],
    ),
    (
        "删除中",
        [
            "Removing",
            "削除中",
            "삭제 중",
            "Wird entfernt",
            "Suppression",
            "Removendo",
            "Удаляется",
        ],
    ),
    (
        "已创建",
        [
            "Created",
            "作成済み",
            "생성됨",
            "Erstellt",
            "Créé",
            "Criado",
            "Создан",
        ],
    ),
    (
        "已失效",
        ["Dead", "デッド", "데드", "Tot", "Mort", "Morto", "Мёртв"],
    ),
    (
        "已停止",
        [
            "Exited",
            "終了",
            "종료됨",
            "Beendet",
            "Terminé",
            "Encerrado",
            "Завершён",
        ],
    ),
    (
        "错误：{text}",
        [
            "Error: {text}",
            "エラー: {text}",
            "오류: {text}",
            "Fehler: {text}",
            "Erreur : {text}",
            "Erro: {text}",
            "Ошибка: {text}",
        ],
    ),
    (
        "{title} 完成",
        [
            "{title} completed",
            "{title} 完了",
            "{title} 완료",
            "{title} abgeschlossen",
            "{title} terminé",
            "{title} concluído",
            "{title} завершено",
        ],
    ),
    (
        "{title} 失败，请查看输出",
        [
            "{title} failed — see the output",
            "{title} に失敗しました。出力を確認してください",
            "{title} 실패, 출력을 확인하세요",
            "{title} fehlgeschlagen – siehe Ausgabe",
            "{title} a échoué, consultez la sortie",
            "{title} falhou, veja a saída",
            "{title} не удалось, см. вывод",
        ],
    ),
    (
        "搜索容器：名称 / 镜像 / ID",
        [
            "Search containers: name / image / ID",
            "コンテナを検索: 名前 / イメージ / ID",
            "컨테이너 검색: 이름 / 이미지 / ID",
            "Container suchen: Name / Image / ID",
            "Rechercher des conteneurs : nom / image / ID",
            "Buscar contêineres: nome / imagem / ID",
            "Поиск контейнеров: имя / образ / ID",
        ],
    ),
    (
        "搜索镜像：标签 / ID",
        [
            "Search images: tag / ID",
            "イメージを検索: タグ / ID",
            "이미지 검색: 태그 / ID",
            "Images suchen: Tag / ID",
            "Rechercher des images : tag / ID",
            "Buscar imagens: tag / ID",
            "Поиск образов: тег / ID",
        ],
    ),
    (
        "搜索网络：名称 / 驱动",
        [
            "Search networks: name / driver",
            "ネットワークを検索: 名前 / ドライバー",
            "네트워크 검색: 이름 / 드라이버",
            "Netzwerke suchen: Name / Treiber",
            "Rechercher des réseaux : nom / pilote",
            "Buscar redes: nome / driver",
            "Поиск сетей: имя / драйвер",
        ],
    ),
    (
        "搜索数据卷：名称",
        [
            "Search volumes: name",
            "ボリュームを検索: 名前",
            "볼륨 검색: 이름",
            "Volumes suchen: Name",
            "Rechercher des volumes : nom",
            "Buscar volumes: nome",
            "Поиск томов: имя",
        ],
    ),
    (
        "刷新",
        [
            "Refresh",
            "更新",
            "새로고침",
            "Aktualisieren",
            "Actualiser",
            "Atualizar",
            "Обновить",
        ],
    ),
    (
        "引擎",
        [
            "Engine",
            "エンジン",
            "엔진",
            "Engine",
            "Moteur",
            "Engine",
            "Движок",
        ],
    ),
    (
        "概览",
        [
            "Overview",
            "概要",
            "개요",
            "Übersicht",
            "Vue d'ensemble",
            "Visão geral",
            "Обзор",
        ],
    ),
    (
        "资源",
        [
            "Resources",
            "リソース",
            "리소스",
            "Ressourcen",
            "Ressources",
            "Recursos",
            "Ресурсы",
        ],
    ),
    (
        "容器",
        [
            "Containers",
            "コンテナ",
            "컨테이너",
            "Container",
            "Conteneurs",
            "Contêineres",
            "Контейнеры",
        ],
    ),
    (
        "镜像",
        [
            "Images",
            "イメージ",
            "이미지",
            "Images",
            "Images",
            "Imagens",
            "Образы",
        ],
    ),
    (
        "网络",
        [
            "Networks",
            "ネットワーク",
            "네트워크",
            "Netzwerke",
            "Réseaux",
            "Redes",
            "Сети",
        ],
    ),
    (
        "数据卷",
        [
            "Volumes",
            "ボリューム",
            "볼륨",
            "Volumes",
            "Volumes",
            "Volumes",
            "Тома",
        ],
    ),
    (
        "构建镜像",
        [
            "Build image",
            "イメージをビルド",
            "이미지 빌드",
            "Image bauen",
            "Construire une image",
            "Construir imagem",
            "Сборка образа",
        ],
    ),
    (
        "诊断",
        [
            "Diagnostics",
            "診断",
            "진단",
            "Diagnose",
            "Diagnostics",
            "Diagnóstico",
            "Диагностика",
        ],
    ),
    (
        "事件",
        [
            "Events",
            "イベント",
            "이벤트",
            "Ereignisse",
            "Événements",
            "Eventos",
            "События",
        ],
    ),
    (
        "设置",
        [
            "Settings",
            "設定",
            "설정",
            "Einstellungen",
            "Paramètres",
            "Configurações",
            "Настройки",
        ],
    ),
    (
        "错误",
        [
            "Error",
            "エラー",
            "오류",
            "Fehler",
            "Erreur",
            "Erro",
            "Ошибка",
        ],
    ),
    (
        "Docker 概览",
        [
            "Docker overview",
            "Docker 概要",
            "Docker 개요",
            "Docker-Übersicht",
            "Vue d'ensemble Docker",
            "Visão geral do Docker",
            "Обзор Docker",
        ],
    ),
    (
        "立即刷新",
        [
            "Refresh now",
            "今すぐ更新",
            "지금 새로고침",
            "Jetzt aktualisieren",
            "Actualiser maintenant",
            "Atualizar agora",
            "Обновить сейчас",
        ],
    ),
    (
        "清理无用资源",
        [
            "Prune unused resources",
            "未使用リソースを削除",
            "사용하지 않는 리소스 정리",
            "Nicht verwendete Ressourcen bereinigen",
            "Nettoyer les ressources inutilisées",
            "Limpar recursos não utilizados",
            "Очистить неиспользуемые ресурсы",
        ],
    ),
    (
        "引擎信息",
        [
            "Engine info",
            "エンジン情報",
            "엔진 정보",
            "Engine-Informationen",
            "Informations sur le moteur",
            "Informações do engine",
            "Сведения о движке",
        ],
    ),
    (
        "版本",
        [
            "Version",
            "バージョン",
            "버전",
            "Version",
            "Version",
            "Versão",
            "Версия",
        ],
    ),
    (
        "操作系统",
        [
            "OS",
            "OS",
            "운영 체제",
            "Betriebssystem",
            "Système d'exploitation",
            "Sistema operacional",
            "ОС",
        ],
    ),
    (
        "内核",
        [
            "Kernel",
            "カーネル",
            "커널",
            "Kernel",
            "Noyau",
            "Kernel",
            "Ядро",
        ],
    ),
    (
        "存储驱动",
        [
            "Storage driver",
            "ストレージドライバー",
            "스토리지 드라이버",
            "Storage-Treiber",
            "Pilote de stockage",
            "Driver de armazenamento",
            "Драйвер хранилища",
        ],
    ),
    (
        "行操作",
        [
            "Row actions",
            "行アクション",
            "행 작업",
            "Zeilenaktionen",
            "Actions de la ligne",
            "Ações da linha",
            "Действия строки",
        ],
    ),
    (
        "资源已不在列表中",
        [
            "The resource is no longer in the list",
            "リソースが一覧にありません",
            "리소스가 목록에 없습니다",
            "Ressource nicht mehr in der Liste",
            "La ressource n'est plus dans la liste",
            "O recurso não está mais na lista",
            "Ресурс больше не в списке",
        ],
    ),
    (
        "显示 {} / {} 个容器",
        [
            "Showing {} / {} containers",
            "{} / {} 件のコンテナを表示",
            "{} / {}개 컨테이너 표시",
            "{} / {} Container angezeigt",
            "Affichage de {} / {} conteneurs",
            "Exibindo {} / {} contêineres",
            "Показано {} / {} контейнеров",
        ],
    ),
    (
        "显示全部",
        [
            "Show all",
            "すべて表示",
            "모두 표시",
            "Alle anzeigen",
            "Tout afficher",
            "Mostrar todos",
            "Показать все",
        ],
    ),
    (
        "新建",
        [
            "New",
            "新規作成",
            "새로 만들기",
            "Neu",
            "Nouveau",
            "Novo",
            "Создать",
        ],
    ),
    (
        "没有容器",
        [
            "No containers",
            "コンテナがありません",
            "컨테이너 없음",
            "Keine Container",
            "Aucun conteneur",
            "Nenhum contêiner",
            "Нет контейнеров",
        ],
    ),
    (
        "还没有容器。点工具栏的「新建」创建一个。",
        [
            "No containers yet. Click New in the toolbar to create one.",
            "コンテナはまだありません。ツールバーの「新規作成」で作成してください。",
            "컨테이너가 없습니다. 도구 모음의 '새로 만들기'를 클릭하세요.",
            "Noch keine Container. Über „Neu“ in der Symbolleiste einen erstellen.",
            "Aucun conteneur. Cliquez sur Nouveau dans la barre d'outils.",
            "Ainda não há contêineres. Clique em Novo na barra de ferramentas.",
            "Контейнеров нет. Нажмите «Создать» на панели инструментов.",
        ],
    ),
    (
        "没有匹配当前筛选条件的容器。",
        [
            "No containers match the current filter.",
            "現在の絞り込み条件に一致するコンテナがありません。",
            "현재 필터와 일치하는 컨테이너가 없습니다.",
            "Keine Container entsprechen dem aktuellen Filter.",
            "Aucun conteneur ne correspond au filtre actuel.",
            "Nenhum contêiner corresponde ao filtro atual.",
            "Нет контейнеров, соответствующих фильтру.",
        ],
    ),
    (
        "名称",
        ["Name", "名前", "이름", "Name", "Nom", "Nome", "Имя"],
    ),
    (
        "状态",
        [
            "State",
            "状態",
            "상태",
            "Zustand",
            "État",
            "Estado",
            "Состояние",
        ],
    ),
    (
        "端口",
        [
            "Ports",
            "ポート",
            "포트",
            "Ports",
            "Ports",
            "Portas",
            "Порты",
        ],
    ),
    (
        "创建",
        [
            "Created",
            "作成日",
            "생성",
            "Erstellt",
            "Créé",
            "Criado",
            "Создан",
        ],
    ),
    (
        "操作",
        [
            "Actions",
            "操作",
            "작업",
            "Aktionen",
            "Actions",
            "Ações",
            "Действия",
        ],
    ),
    (
        "日志",
        [
            "Logs",
            "ログ",
            "로그",
            "Protokoll",
            "Journaux",
            "Logs",
            "Журналы",
        ],
    ),
    (
        "终端",
        [
            "Terminal",
            "ターミナル",
            "터미널",
            "Terminal",
            "Terminal",
            "Terminal",
            "Терминал",
        ],
    ),
    (
        "详情",
        [
            "Details",
            "詳細",
            "상세",
            "Details",
            "Détails",
            "Detalhes",
            "Подробности",
        ],
    ),
    (
        "删除",
        [
            "Remove",
            "削除",
            "삭제",
            "Entfernen",
            "Supprimer",
            "Remover",
            "Удалить",
        ],
    ),
    (
        "显示 {} / {} 个镜像",
        [
            "Showing {} / {} images",
            "{} / {} 件のイメージを表示",
            "{} / {}개 이미지 표시",
            "{} / {} Images angezeigt",
            "Affichage de {} / {} images",
            "Exibindo {} / {} imagens",
            "Показано {} / {} образов",
        ],
    ),
    (
        "拉取",
        [
            "Pull",
            "プル",
            "가져오기",
            "Pullen",
            "Récupérer",
            "Puxar",
            "Загрузить",
        ],
    ),
    (
        "清理",
        [
            "Prune",
            "整理",
            "정리",
            "Bereinigen",
            "Nettoyer",
            "Limpar",
            "Очистить",
        ],
    ),
    (
        "没有镜像",
        [
            "No images",
            "イメージがありません",
            "이미지 없음",
            "Keine Images",
            "Aucune image",
            "Nenhuma imagem",
            "Нет образов",
        ],
    ),
    (
        "本机还没有镜像。点工具栏的「拉取」下载一个。",
        [
            "No images locally yet. Click Pull in the toolbar to download one.",
            "ローカルにイメージがありません。ツールバーの「プル」でダウンロードしてください。",
            "로컬에 이미지가 없습니다. 도구 모음의 '가져오기'를 클릭하세요.",
            "Noch keine lokalen Images. Über „Pullen“ in der Symbolleiste eines herunterladen.",
            "Aucune image locale. Cliquez sur Récupérer dans la barre d'outils.",
            "Ainda não há imagens locais. Clique em Puxar na barra de ferramentas.",
            "Локальных образов нет. Нажмите «Загрузить» на панели инструментов.",
        ],
    ),
    (
        "没有匹配搜索词的镜像。",
        [
            "No images match the search term.",
            "検索語に一致するイメージがありません。",
            "검색어와 일치하는 이미지가 없습니다.",
            "Keine Images entsprechen dem Suchbegriff.",
            "Aucune image ne correspond à la recherche.",
            "Nenhuma imagem corresponde à pesquisa.",
            "Нет образов по запросу.",
        ],
    ),
    (
        "子镜像",
        [
            "Children",
            "子イメージ",
            "자식 이미지",
            "Unterbilder",
            "Enfants",
            "Filhas",
            "Дочерние",
        ],
    ),
    (
        "父镜像",
        [
            "Parent image",
            "親イメージ",
            "부모 이미지",
            "Übergeordnetes Image",
            "Image parent",
            "Imagem pai",
            "Родительский образ",
        ],
    ),
    (
        "无",
        ["None", "なし", "없음", "Keine", "Aucun", "Nenhum", "Нет"],
    ),
    (
        "子镜像：{}",
        [
            "Child images: {}",
            "子イメージ：{}",
            "자식 이미지: {}",
            "Unterbilder: {}",
            "Images enfants : {}",
            "Imagens filhas: {}",
            "Дочерние образы: {}",
        ],
    ),
    (
        "该镜像有 {} 个子镜像，需先删除子镜像后才能删除此镜像。",
        [
            "This image has {} child images. Delete the child images first before deleting this image.",
            "このイメージには {} 個の子イメージがあります。このイメージを削除する前に子イメージを削除してください。",
            "이 이미지에는 자식 이미지가 {}개 있습니다. 이 이미지를 삭제하려면 먼저 자식 이미지를 삭제하세요.",
            "Dieses Image hat {} Unterbilder. Löschen Sie zuerst die Unterbilder, bevor Sie dieses Image löschen.",
            "Cette image a {} images enfants. Supprimez d'abord les images enfants avant de supprimer cette image.",
            "Esta imagem tem {} imagens filhas. Exclua primeiro as imagens filhas antes de excluir esta imagem.",
            "У этого образа есть дочерние образы ({}). Сначала удалите дочерние образы, затем этот образ.",
        ],
    ),
    (
        "该镜像被多个标签引用，强制删除会同时移除它的全部 {p0} 个标签。",
        [
            "This image is referenced by multiple tags. Force-removing it will remove all {p0} of its tags.",
            "このイメージは複数のタグから参照されています。強制削除すると {p0} 個のタグがすべて削除されます。",
            "이 이미지는 여러 태그에서 참조됩니다. 강제 삭제하면 {p0}개의 태그가 모두 제거됩니다.",
            "Dieses Image wird von mehreren Tags referenziert. Beim zwangsweisen Entfernen werden alle {p0} Tags entfernt.",
            "Cette image est référencée par plusieurs tags. La suppression forcée supprimera ses {p0} tags.",
            "Esta imagem é referenciada por várias tags. A remoção forçada excluirá todas as {p0} tags.",
            "Этот образ используется несколькими тегами. Принудительное удаление удалит все его теги ({p0}).",
        ],
    ),
    ("标签", ["Tag", "タグ", "태그", "Tag", "Tag", "Tag", "Тег"]),
    (
        "大小",
        [
            "Size",
            "サイズ",
            "크기",
            "Größe",
            "Taille",
            "Tamanho",
            "Размер",
        ],
    ),
    (
        "打标签",
        [
            "Tag image",
            "タグを付ける",
            "태그 지정",
            "Taggen",
            "Étiqueter",
            "Marcar tag",
            "Присвоить тег",
        ],
    ),
    (
        "显示 {} / {} 个网络",
        [
            "Showing {} / {} networks",
            "{} / {} 件のネットワークを表示",
            "{} / {}개 네트워크 표시",
            "{} / {} Netzwerke angezeigt",
            "Affichage de {} / {} réseaux",
            "Exibindo {} / {} redes",
            "Показано {} / {} сетей",
        ],
    ),
    (
        "没有网络",
        [
            "No networks",
            "ネットワークがありません",
            "네트워크 없음",
            "Keine Netzwerke",
            "Aucun réseau",
            "Nenhuma rede",
            "Нет сетей",
        ],
    ),
    (
        "没有匹配的网络。点工具栏的「新建」创建一个。",
        [
            "No matching networks. Click New in the toolbar to create one.",
            "一致するネットワークがありません。ツールバーの「新規作成」で作成してください。",
            "일치하는 네트워크가 없습니다. 도구 모음의 '새로 만들기'를 클릭하세요.",
            "Keine passenden Netzwerke. Über „Neu“ in der Symbolleiste eines erstellen.",
            "Aucun réseau correspondant. Cliquez sur Nouveau dans la barre d'outils.",
            "Nenhuma rede correspondente. Clique em Novo na barra de ferramentas.",
            "Нет подходящих сетей. Нажмите «Создать» на панели инструментов.",
        ],
    ),
    (
        "驱动",
        [
            "Driver",
            "ドライバー",
            "드라이버",
            "Treiber",
            "Pilote",
            "Driver",
            "Драйвер",
        ],
    ),
    (
        "作用域",
        [
            "Scope",
            "スコープ",
            "범위",
            "Scope",
            "Portée",
            "Escopo",
            "Область",
        ],
    ),
    (
        "子网",
        [
            "Subnet",
            "サブネット",
            "서브넷",
            "Subnetz",
            "Sous-réseau",
            "Sub-rede",
            "Подсеть",
        ],
    ),
    (
        "接入容器",
        [
            "Connect container",
            "コンテナを接続",
            "컨테이너 연결",
            "Container verbinden",
            "Connecter un conteneur",
            "Conectar contêiner",
            "Подключить контейнер",
        ],
    ),
    (
        "显示 {} / {} 个数据卷",
        [
            "Showing {} / {} volumes",
            "{} / {} 件のボリュームを表示",
            "{} / {}개 볼륨 표시",
            "{} / {} Volumes angezeigt",
            "Affichage de {} / {} volumes",
            "Exibindo {} / {} volumes",
            "Показано {} / {} томов",
        ],
    ),
    (
        "没有数据卷",
        [
            "No volumes",
            "ボリュームがありません",
            "볼륨 없음",
            "Keine Volumes",
            "Aucun volume",
            "Nenhum volume",
            "Нет томов",
        ],
    ),
    (
        "没有匹配的数据卷。点工具栏的「新建」创建一个。",
        [
            "No matching volumes. Click New in the toolbar to create one.",
            "一致するボリュームがありません。ツールバーの「新規作成」で作成してください。",
            "일치하는 볼륨이 없습니다. 도구 모음의 '새로 만들기'를 클릭하세요.",
            "Keine passenden Volumes. Über „Neu“ in der Symbolleiste eines erstellen.",
            "Aucun volume correspondant. Cliquez sur Nouveau dans la barre d'outils.",
            "Nenhum volume correspondente. Clique em Novo na barra de ferramentas.",
            "Нет подходящих томов. Нажмите «Создать» на панели инструментов.",
        ],
    ),
    (
        "挂载点",
        [
            "Mount point",
            "マウントポイント",
            "마운트 지점",
            "Einhängepunkt",
            "Point de montage",
            "Ponto de montagem",
            "Точка монтирования",
        ],
    ),
    (
        "发现 {} 个 Compose 项目",
        [
            "Found {} Compose projects",
            "{} 件の Compose プロジェクトを検出",
            "{}개의 Compose 프로젝트를 찾음",
            "{} Compose-Projekte gefunden",
            "{} projets Compose trouvés",
            "{} projetos Compose encontrados",
            "Найдено {} проектов Compose",
        ],
    ),
    (
        "刷新项目",
        [
            "Refresh projects",
            "プロジェクトを更新",
            "프로젝트 새로고침",
            "Projekte aktualisieren",
            "Actualiser les projets",
            "Atualizar projetos",
            "Обновить проекты",
        ],
    ),
    (
        "项目目录",
        [
            "Project directory",
            "プロジェクトディレクトリ",
            "프로젝트 디렉터리",
            "Projektverzeichnis",
            "Répertoire du projet",
            "Diretório do projeto",
            "Каталог проекта",
        ],
    ),
    (
        "选择",
        [
            "Select",
            "選択",
            "선택",
            "Auswählen",
            "Sélectionner",
            "Selecionar",
            "Выбрать",
        ],
    ),
    (
        "同时删除卷",
        [
            "Also remove volumes",
            "ボリュームも削除",
            "볼륨도 삭제",
            "Volumes ebenfalls entfernen",
            "Supprimer aussi les volumes",
            "Remover também os volumes",
            "Также удалить тома",
        ],
    ),
    (
        "重启",
        [
            "Restart",
            "再起動",
            "다시 시작",
            "Neustart",
            "Redémarrer",
            "Reiniciar",
            "Перезапустить",
        ],
    ),
    (
        "日志行数",
        [
            "Log lines",
            "ログ行数",
            "로그 줄 수",
            "Protokollzeilen",
            "Nombre de lignes de journal",
            "Linhas de log",
            "Строк журнала",
        ],
    ),
    (
        "配置",
        [
            "Config",
            "設定",
            "구성",
            "Konfiguration",
            "Configuration",
            "Configuração",
            "Конфигурация",
        ],
    ),
    (
        "没有 Compose 项目",
        [
            "No Compose projects",
            "Compose プロジェクトがありません",
            "Compose 프로젝트 없음",
            "Keine Compose-Projekte",
            "Aucun projet Compose",
            "Nenhum projeto Compose",
            "Нет проектов Compose",
        ],
    ),
    (
        "本机还没有运行中的 Compose 项目。填写项目目录后点 Up 启动一个。",
        [
            "No running Compose projects yet. Fill in a project directory and click Up to start one.",
            "実行中の Compose プロジェクトがありません。プロジェクトディレクトリを入力して Up を押してください.",
            "실행 중인 Compose 프로젝트가 없습니다. 프로젝트 디렉터리를 입력하고 Up을 누르세요.",
            "Noch keine laufenden Compose-Projekte. Projektverzeichnis eingeben und auf Up klicken.",
            "Aucun projet Compose en cours. Renseignez un répertoire et cliquez sur Up.",
            "Ainda não há projetos Compose em execução. Informe o diretório e clique em Up.",
            "Нет запущенных проектов Compose. Укажите каталог и нажмите Up.",
        ],
    ),
    (
        "项目",
        [
            "Project",
            "プロジェクト",
            "프로젝트",
            "Projekt",
            "Projet",
            "Projeto",
            "Проект",
        ],
    ),
    (
        "配置文件",
        [
            "Config file",
            "設定ファイル",
            "구성 파일",
            "Konfigurationsdatei",
            "Fichier de configuration",
            "Arquivo de configuração",
            "Файл конфигурации",
        ],
    ),
    (
        "工作目录",
        [
            "Working directory",
            "作業ディレクトリ",
            "작업 디렉터리",
            "Arbeitsverzeichnis",
            "Répertoire de travail",
            "Diretório de trabalho",
            "Рабочий каталог",
        ],
    ),
    (
        "命令输出",
        [
            "Command output",
            "コマンド出力",
            "명령 출력",
            "Befehlsausgabe",
            "Sortie de la commande",
            "Saída do comando",
            "Вывод команды",
        ],
    ),
    (
        "还没有运行过命令。选择项目目录后点 Up / Down / 日志等按钮。",
        [
            "No command has run yet. Choose a project directory, then click Up / Down / Logs.",
            "まだコマンドを実行していません。プロジェクトディレクトリを選び、Up / Down / ログなどを押してください。",
            "아직 실행한 명령이 없습니다. 프로젝트 디렉터리를 선택한 뒤 Up / Down / 로그를 누르세요.",
            "Noch kein Befehl ausgeführt. Projektverzeichnis wählen, dann Up / Down / Protokoll klicken.",
            "Aucune commande exécutée. Choisissez un répertoire, puis Up / Down / Journaux.",
            "Nenhum comando executado. Escolha o diretório e clique em Up / Down / Logs.",
            "Команды ещё не выполнялись. Выберите каталог и нажмите Up / Down / Журналы.",
        ],
    ),
    (
        "成功",
        [
            "Success",
            "成功",
            "성공",
            "Erfolg",
            "Succès",
            "Sucesso",
            "Успех",
        ],
    ),
    (
        "失败",
        [
            "Failed",
            "失敗",
            "실패",
            "Fehlgeschlagen",
            "Échec",
            "Falha",
            "Ошибка",
        ],
    ),
    (
        "把构建上下文打包发给 Docker daemon，遵循 .dockerignore",
        [
            "Sends the build context to the Docker daemon as a tarball, respecting .dockerignore",
            "ビルドコンテキストを .dockerignore に従って tar にまとめ Docker daemon に送ります",
            "빌드 컨텍스트를 .dockerignore에 따라 묶어 Docker daemon으로 보냅니다",
            "Sendet den Build-Kontext als Tar-Archiv unter Beachtung von .dockerignore an den Docker-Daemon",
            "Envoie le contexte de build au daemon Docker sous forme d'archive, en respectant .dockerignore",
            "Envia o contexto de build ao daemon do Docker em um tarball, respeitando .dockerignore",
            "Отправляет контекст сборки архивом демону Docker с учётом .dockerignore",
        ],
    ),
    (
        "构建上下文",
        [
            "Build context",
            "ビルドコンテキスト",
            "빌드 컨텍스트",
            "Build-Kontext",
            "Contexte de build",
            "Contexto de build",
            "Контекст сборки",
        ],
    ),
    (
        "镜像标签",
        [
            "Image tag",
            "イメージタグ",
            "이미지 태그",
            "Image-Tag",
            "Tag de l'image",
            "Tag da imagem",
            "Тег образа",
        ],
    ),
    (
        "构建选项",
        [
            "Build options",
            "ビルドオプション",
            "빌드 옵션",
            "Build-Optionen",
            "Options de build",
            "Opções de build",
            "Параметры сборки",
        ],
    ),
    (
        "不使用缓存",
        [
            "Do not use cache",
            "キャッシュを使わない",
            "캐시 사용 안 함",
            "Cache nicht verwenden",
            "Ne pas utiliser le cache",
            "Não usar cache",
            "Не использовать кэш",
        ],
    ),
    (
        "开始构建",
        [
            "Start build",
            "ビルド開始",
            "빌드 시작",
            "Build starten",
            "Démarrer le build",
            "Iniciar build",
            "Начать сборку",
        ],
    ),
    (
        "构建输出",
        [
            "Build output",
            "ビルド出力",
            "빌드 출력",
            "Build-Ausgabe",
            "Sortie du build",
            "Saída do build",
            "Вывод сборки",
        ],
    ),
    (
        "还没有构建过。填好上下文和标签后点「开始构建」。",
        [
            "No build yet. Fill in the context and tag, then click Start build.",
            "まだビルドしていません。コンテキストとタグを入力して「ビルド開始」を押してください。",
            "아직 빌드하지 않았습니다. 컨텍스트와 태그를 입력한 뒤 '빌드 시작'을 누르세요.",
            "Noch kein Build. Kontext und Tag eingeben, dann auf „Build starten“ klicken.",
            "Aucun build. Renseignez le contexte et le tag, puis cliquez sur Démarrer le build.",
            "Ainda não houve build. Preencha o contexto e a tag e clique em Iniciar build.",
            "Сборки ещё не было. Укажите контекст и тег, затем нажмите «Начать сборку».",
        ],
    ),
    (
        "实时事件",
        [
            "Live events",
            "リアルタイムイベント",
            "실시간 이벤트",
            "Live-Ereignisse",
            "Événements en direct",
            "Eventos em tempo real",
            "События в реальном времени",
        ],
    ),
    (
        "来自 Docker daemon 的 events 流",
        [
            "The events stream from the Docker daemon",
            "Docker daemon からの events ストリーム",
            "Docker daemon의 events 스트림",
            "Der events-Stream des Docker-Daemons",
            "Le flux d'événements du daemon Docker",
            "O fluxo de eventos do daemon do Docker",
            "Поток событий демона Docker",
        ],
    ),
    (
        "还没有事件",
        [
            "No events yet",
            "イベントはまだありません",
            "이벤트가 없습니다",
            "Noch keine Ereignisse",
            "Aucun événement pour l'instant",
            "Nenhum evento ainda",
            "Событий пока нет",
        ],
    ),
    (
        "启动、停止或删除容器后，这里会实时出现对应事件。",
        [
            "Events appear here as containers start, stop or are removed.",
            "コンテナの開始・停止・削除に伴うイベントがここに表示されます。",
            "컨테이너 시작, 중지, 삭제 시 이벤트가 여기에 표시됩니다.",
            "Ereignisse erscheinen hier, sobald Container starten, stoppen oder entfernt werden.",
            "Les événements apparaissent ici lors du démarrage, de l'arrêt ou de la suppression de conteneurs.",
            "Os eventos aparecem aqui quando os contêineres iniciam, param ou são removidos.",
            "События появляются здесь при запуске, остановке или удалении контейнеров.",
        ],
    ),
    (
        "设置与维护",
        [
            "Settings & maintenance",
            "設定とメンテナンス",
            "설정 및 유지 관리",
            "Einstellungen & Wartung",
            "Paramètres et maintenance",
            "Configurações e manutenção",
            "Настройки и обслуживание",
        ],
    ),
    (
        "外观、连接方式与资源清理",
        [
            "Appearance, connection and resource cleanup",
            "外観、接続方法、リソースの整理",
            "모양, 연결 방식 및 리소스 정리",
            "Darstellung, Verbindung und Ressourcenbereinigung",
            "Apparence, connexion et nettoyage des ressources",
            "Aparência, conexão e limpeza de recursos",
            "Внешний вид, подключение и очистка ресурсов",
        ],
    ),
    (
        "外观",
        [
            "Appearance",
            "外観",
            "모양",
            "Darstellung",
            "Apparence",
            "Aparência",
            "Внешний вид",
        ],
    ),
    (
        "主题",
        ["Theme", "テーマ", "테마", "Design", "Thème", "Tema", "Тема"],
    ),
    (
        "自动",
        [
            "Auto",
            "自動",
            "자동",
            "Automatique",
            "Automatique",
            "Automático",
            "Авто",
        ],
    ),
    (
        "浅色",
        [
            "Light",
            "ライト",
            "라이트",
            "Hell",
            "Clair",
            "Claro",
            "Светлая",
        ],
    ),
    (
        "深色",
        [
            "Dark",
            "ダーク",
            "다크",
            "Dunkel",
            "Sombre",
            "Escuro",
            "Тёмная",
        ],
    ),
    (
        "连接方式",
        [
            "Connection",
            "接続方式",
            "연결 방식",
            "Verbindung",
            "Connexion",
            "Conexão",
            "Подключение",
        ],
    ),
    (
        "默认读取 DOCKER_HOST、当前上下文与本机 socket / named pipe。",
        [
            "Reads DOCKER_HOST, the current context and the local socket / named pipe by default.",
            "既定では DOCKER_HOST、現在のコンテキスト、ローカルの socket / named pipe を読み込みます。",
            "기본적으로 DOCKER_HOST, 현재 컨텍스트, 로컬 socket / named pipe를 읽습니다.",
            "Standardmäßig werden DOCKER_HOST, der aktuelle Kontext und der lokale Socket / die benannte Pipe gelesen.",
            "Lit DOCKER_HOST, le contexte courant et le socket / pipe nommé local par défaut.",
            "Lê DOCKER_HOST, o contexto atual e o socket / named pipe local por padrão.",
            "По умолчанию используются DOCKER_HOST, текущий контекст и локальный socket / named pipe.",
        ],
    ),
    (
        "当前状态：{}",
        [
            "Current status: {}",
            "現在の状態: {}",
            "현재 상태: {}",
            "Aktueller Status: {}",
            "État actuel : {}",
            "Status atual: {}",
            "Текущее состояние: {}",
        ],
    ),
    (
        "清理资源",
        [
            "Clean up resources",
            "リソースを整理",
            "리소스 정리",
            "Ressourcen bereinigen",
            "Nettoyer les ressources",
            "Limpar recursos",
            "Очистить ресурсы",
        ],
    ),
    (
        "清理未使用的容器、镜像、网络和数据卷，不会删除正在使用的资源。",
        [
            "Prunes unused containers, images, networks and volumes; resources in use are left alone.",
            "未使用のコンテナ、イメージ、ネットワーク、ボリュームを整理します。使用中のリソースは削除しません。",
            "사용하지 않는 컨테이너, 이미지, 네트워크, 볼륨을 정리합니다. 사용 중인 리소스는 삭제하지 않습니다.",
            "Nicht verwendete Container, Images, Netzwerke und Volumes bereinigen; verwendete Ressourcen bleiben unberührt.",
            "Nettoie les conteneurs, images, réseaux et volumes inutilisés ; les ressources utilisées sont conservées.",
            "Remove contêineres, imagens, redes e volumes não utilizados; recursos em uso não são removidos.",
            "Очищает неиспользуемые контейнеры, образы, сети и тома; используемые ресурсы не трогаются.",
        ],
    ),
    (
        "清理容器",
        [
            "Prune containers",
            "コンテナを整理",
            "컨테이너 정리",
            "Container bereinigen",
            "Nettoyer les conteneurs",
            "Limpar contêineres",
            "Очистить контейнеры",
        ],
    ),
    (
        "清理镜像",
        [
            "Prune images",
            "イメージを整理",
            "이미지 정리",
            "Images bereinigen",
            "Nettoyer les images",
            "Limpar imagens",
            "Очистить образы",
        ],
    ),
    (
        "清理网络",
        [
            "Prune networks",
            "ネットワークを整理",
            "네트워크 정리",
            "Netzwerke bereinigen",
            "Nettoyer les réseaux",
            "Limpar redes",
            "Очистить сети",
        ],
    ),
    (
        "清理数据卷",
        [
            "Prune volumes",
            "ボリュームを整理",
            "볼륨 정리",
            "Volumes bereinigen",
            "Nettoyer les volumes",
            "Limpar volumes",
            "Очистить тома",
        ],
    ),
    (
        "容器 {}",
        [
            "Container {}",
            "コンテナ {}",
            "컨테이너 {}",
            "Container {}",
            "Conteneur {}",
            "Contêiner {}",
            "Контейнер {}",
        ],
    ),
    (
        "镜像 {}",
        [
            "Image {}",
            "イメージ {}",
            "이미지 {}",
            "Image {}",
            "Image {}",
            "Imagem {}",
            "Образ {}",
        ],
    ),
    (
        "网络 {}",
        [
            "Network {}",
            "ネットワーク {}",
            "네트워크 {}",
            "Netzwerk {}",
            "Réseau {}",
            "Rede {}",
            "Сеть {}",
        ],
    ),
    (
        "数据卷 {name}",
        [
            "Volume {name}",
            "ボリューム {name}",
            "볼륨 {name}",
            "Volume {name}",
            "Volume {name}",
            "Volume {name}",
            "Том {name}",
        ],
    ),
    (
        "信息",
        [
            "Info",
            "情報",
            "정보",
            "Info",
            "Informations",
            "Informações",
            "Сведения",
        ],
    ),
    (
        "统计",
        [
            "Stats",
            "統計",
            "통계",
            "Statistik",
            "Statistiques",
            "Estatísticas",
            "Статистика",
        ],
    ),
    (
        "状态描述",
        [
            "Status",
            "ステータス説明",
            "상태 설명",
            "Statusbeschreibung",
            "Description de l'état",
            "Descrição do estado",
            "Описание состояния",
        ],
    ),
    (
        "可写层",
        [
            "Writable layer",
            "書き込み可能レイヤー",
            "쓰기 가능 계층",
            "Schreibbare Ebene",
            "Couche accessible en écriture",
            "Camada gravável",
            "Слой для записи",
        ],
    ),
    (
        "容器正在切换状态，请稍候",
        [
            "The container is changing state; please wait",
            "コンテナが状態を切り替えています。しばらくお待ちください",
            "컨테이너 상태가 변경 중입니다. 잠시 기다려 주세요",
            "Der Container wechselt den Zustand; bitte warten",
            "Le conteneur change d'état ; veuillez patienter",
            "O contêiner está mudando de estado; aguarde",
            "Контейнер меняет состояние, подождите",
        ],
    ),
    (
        "重命名",
        [
            "Rename",
            "名前を変更",
            "이름 바꾸기",
            "Umbenennen",
            "Renommer",
            "Renomear",
            "Переименовать",
        ],
    ),
    (
        "给容器换一个名字",
        [
            "Give the container a new name",
            "コンテナに新しい名前を付けます",
            "컨테이너에 새 이름을 지정합니다",
            "Geben Sie dem Container einen neuen Namen",
            "Donnez un nouveau nom au conteneur",
            "Dê um novo nome ao contêiner",
            "Задайте контейнеру новое имя",
        ],
    ),
    (
        "强制删除",
        [
            "Force remove",
            "強制削除",
            "강제 삭제",
            "Erzwungen entfernen",
            "Suppression forcée",
            "Remover à força",
            "Принудительное удаление",
        ],
    ),
    (
        "不等待容器停止就删除它",
        [
            "Remove it without waiting for it to stop",
            "コンテナの停止を待たずに削除します",
            "컨테이너가 멈출 때까지 기다리지 않고 삭제합니다",
            "Entfernen, ohne auf das Stoppen zu warten",
            "Supprimer sans attendre son arrêt",
            "Remover sem esperar que ele pare",
            "Удалить, не дожидаясь остановки",
        ],
    ),
    (
        "暂停日志",
        [
            "Pause logs",
            "ログを一時停止",
            "로그 일시 정지",
            "Protokoll pausieren",
            "Suspendre les journaux",
            "Pausar logs",
            "Приостановить журнал",
        ],
    ),
    (
        "跟随日志",
        [
            "Follow logs",
            "ログを追跡",
            "로그 따라가기",
            "Protokoll folgen",
            "Suivre les journaux",
            "Acompanhar logs",
            "Следить за журналом",
        ],
    ),
    (
        "清空",
        [
            "Clear",
            "クリア",
            "지우기",
            "Leeren",
            "Effacer",
            "Limpar",
            "Очистить",
        ],
    ),
    (
        "{} 行",
        [
            "{} lines",
            "{} 行",
            "{}줄",
            "{} Zeilen",
            "{} lignes",
            "{} linhas",
            "{} строк",
        ],
    ),
    (
        "停止统计",
        [
            "Stop stats",
            "統計を停止",
            "통계 중지",
            "Statistik stoppen",
            "Arrêter les statistiques",
            "Parar estatísticas",
            "Остановить сбор статистики",
        ],
    ),
    (
        "开始统计",
        [
            "Start stats",
            "統計を開始",
            "통계 시작",
            "Statistik starten",
            "Démarrer les statistiques",
            "Iniciar estatísticas",
            "Начать сбор статистики",
        ],
    ),
    (
        "运行中的容器才有统计",
        [
            "Stats are available only for running containers",
            "統計は実行中のコンテナのみ利用できます",
            "통계는 실행 중인 컨테이너에서만 사용할 수 있습니다",
            "Statistiken sind nur für laufende Container verfügbar",
            "Les statistiques ne sont disponibles que pour les conteneurs en cours d'exécution",
            "As estatísticas só estão disponíveis para contêineres em execução",
            "Статистика доступна только для запущенных контейнеров",
        ],
    ),
    (
        "内存",
        [
            "Memory",
            "メモリ",
            "메모리",
            "Speicher",
            "Mémoire",
            "Memória",
            "Память",
        ],
    ),
    (
        "网络 ↓ {}  ↑ {}  · PID {}",
        [
            "Net ↓ {}  ↑ {}  · PID {}",
            "ネットワーク ↓ {}  ↑ {}  · PID {}",
            "네트워크 ↓ {}  ↑ {}  · PID {}",
            "Netz ↓ {}  ↑ {}  · PID {}",
            "Réseau ↓ {}  ↑ {}  · PID {}",
            "Rede ↓ {}  ↑ {}  · PID {}",
            "Сеть ↓ {}  ↑ {}  · PID {}",
        ],
    ),
    (
        "尚未收到统计数据。",
        [
            "No stats received yet.",
            "統計データはまだ受信していません。",
            "아직 통계 데이터를 받지 않았습니다.",
            "Noch keine Statistikdaten empfangen.",
            "Aucune statistique reçue pour l'instant.",
            "Nenhuma estatística recebida ainda.",
            "Статистика пока не получена.",
        ],
    ),
    (
        "容器未运行，没有统计数据。",
        [
            "The container is not running; no stats available.",
            "コンテナが実行中ではないため、統計データがありません。",
            "컨테이너가 실행 중이 아니어서 통계가 없습니다.",
            "Der Container läuft nicht; keine Statistiken verfügbar.",
            "Le conteneur n'est pas en cours d'exécution ; aucune statistique.",
            "O contêiner não está em execução; sem estatísticas.",
            "Контейнер не запущен, статистики нет.",
        ],
    ),
    (
        "容器列表尚未更新，稍后再试",
        [
            "The container list is not up to date yet; try again shortly",
            "コンテナ一覧がまだ更新されていません。しばらくしてからお試しください",
            "컨테이너 목록이 아직 갱신되지 않았습니다. 잠시 후 다시 시도하세요",
            "Die Containerliste ist noch nicht aktuell; bitte später erneut versuchen",
            "La liste des conteneurs n'est pas encore à jour ; réessayez dans un instant",
            "A lista de contêineres ainda não foi atualizada; tente novamente em instantes",
            "Список контейнеров ещё не обновлён, попробуйте позже",
        ],
    ),
    (
        "容器已暂停，切到「继续」恢复运行后才能进入终端",
        [
            "The container is paused; switch to Resume before opening a terminal",
            "コンテナは一時停止中です。ターミナルを開く前に「再開」に切り替えてください",
            "컨테이너가 일시 정지되었습니다. 터미널을 열기 전에 '계속'으로 전환하세요",
            "Der Container ist pausiert; vor dem Öffnen des Terminals auf „Fortsetzen“ umschalten",
            "Le conteneur est en pause ; passez à Reprendre avant d'ouvrir un terminal",
            "O contêiner está pausado; mude para Continuar antes de abrir o terminal",
            "Контейнер приостановлен; перед открытием терминала переключитесь на «Продолжить»",
        ],
    ),
    (
        "容器未运行，切到「启动」让它跑起来才能进入终端",
        [
            "The container is not running; start it before opening a terminal",
            "コンテナは実行中ではありません。ターミナルを開く前に「開始」してください",
            "컨테이너가 실행 중이 아닙니다. 터미널을 열기 전에 '시작'하세요",
            "Der Container läuft nicht; starten Sie ihn vor dem Öffnen des Terminals",
            "Le conteneur n'est pas démarré ; lancez-le avant d'ouvrir un terminal",
            "O contêiner não está em execução; inicie-o antes de abrir o terminal",
            "Контейнер не запущен; запустите его перед открытием терминала",
        ],
    ),
    (
        "正在加载详情…",
        [
            "Loading details…",
            "詳細を読み込み中…",
            "상세 정보를 불러오는 중…",
            "Details werden geladen…",
            "Chargement des détails…",
            "Carregando detalhes…",
            "Загрузка сведений…",
        ],
    ),
    (
        "关闭",
        [
            "Close",
            "閉じる",
            "닫기",
            "Schließen",
            "Fermer",
            "Fechar",
            "Закрыть",
        ],
    ),
    (
        "新建容器",
        [
            "New container",
            "コンテナを新規作成",
            "새 컨테이너",
            "Neuer Container",
            "Nouveau conteneur",
            "Novo contêiner",
            "Новый контейнер",
        ],
    ),
    (
        "从本地镜像中选择",
        [
            "Choose from local images",
            "ローカルイメージから選択",
            "로컬 이미지에서 선택",
            "Aus lokalen Images wählen",
            "Choisir parmi les images locales",
            "Escolher entre as imagens locais",
            "Выбрать из локальных образов",
        ],
    ),
    (
        "还没有本地镜像",
        [
            "No local images yet",
            "ローカルイメージがまだありません",
            "로컬 이미지가 없습니다",
            "Noch keine lokalen Images",
            "Aucune image locale pour l'instant",
            "Nenhuma imagem local ainda",
            "Локальных образов пока нет",
        ],
    ),
    (
        "可选",
        [
            "Optional",
            "任意",
            "선택 사항",
            "Optional",
            "Facultatif",
            "Opcional",
            "Необязательно",
        ],
    ),
    (
        "环境变量",
        [
            "Environment variables",
            "環境変数",
            "환경 변수",
            "Umgebungsvariablen",
            "Variables d'environnement",
            "Variáveis de ambiente",
            "Переменные окружения",
        ],
    ),
    (
        "KEY=value，每行一条",
        [
            "KEY=value, one per line",
            "KEY=value、1 行に 1 つ",
            "KEY=value, 한 줄에 하나",
            "KEY=value, eine pro Zeile",
            "KEY=value, une par ligne",
            "KEY=value, um por linha",
            "KEY=value, по одному в строке",
        ],
    ),
    (
        "挂载",
        [
            "Mounts",
            "マウント",
            "마운트",
            "Mounts",
            "Montages",
            "Montagens",
            "Монтирования",
        ],
    ),
    (
        "命令",
        [
            "Command",
            "コマンド",
            "명령",
            "Befehl",
            "Commande",
            "Comando",
            "Команда",
        ],
    ),
    (
        "可选，例如 /bin/sh -c echo hi",
        [
            "Optional, e.g. /bin/sh -c echo hi",
            "任意、例: /bin/sh -c echo hi",
            "선택 사항, 예: /bin/sh -c echo hi",
            "Optional, z. B. /bin/sh -c echo hi",
            "Facultatif, p. ex. /bin/sh -c echo hi",
            "Opcional, p. ex. /bin/sh -c echo hi",
            "Необязательно, например /bin/sh -c echo hi",
        ],
    ),
    (
        "入口点",
        [
            "Entrypoint",
            "エントリーポイント",
            "엔트리포인트",
            "Einstiegspunkt",
            "Point d'entrée",
            "Entrypoint",
            "Точка входа",
        ],
    ),
    (
        "不重启",
        [
            "No restart policy",
            "再起動しない",
            "재시작 안 함",
            "Nicht neu starten",
            "Ne pas redémarrer",
            "Não reiniciar",
            "Не перезапускать",
        ],
    ),
    (
        "内存 MB",
        [
            "Memory (MB)",
            "メモリ MB",
            "메모리 MB",
            "Speicher (MB)",
            "Mémoire (Mo)",
            "Memória (MB)",
            "Память (МБ)",
        ],
    ),
    (
        "留空则不限制",
        [
            "Leave empty for no limit",
            "空欄なら制限なし",
            "비워 두면 제한 없음",
            "Leer lassen für kein Limit",
            "Laissez vide pour aucune limite",
            "Deixe vazio para sem limite",
            "Оставьте пустым без ограничения",
        ],
    ),
    (
        "用户",
        [
            "User",
            "ユーザー",
            "사용자",
            "Benutzer",
            "Utilisateur",
            "Usuário",
            "Пользователь",
        ],
    ),
    (
        "运行",
        [
            "Run",
            "実行",
            "실행",
            "Ausführen",
            "Exécuter",
            "Executar",
            "Запустить",
        ],
    ),
    (
        "特权模式",
        [
            "Privileged mode",
            "特権モード",
            "특권 모드",
            "Privilegierter Modus",
            "Mode privilégié",
            "Modo privilegiado",
            "Привилегированный режим",
        ],
    ),
    (
        "分配 TTY",
        [
            "Allocate TTY",
            "TTY を割り当てる",
            "TTY 할당",
            "TTY zuweisen",
            "Allouer un TTY",
            "Alocar TTY",
            "Выделить TTY",
        ],
    ),
    (
        "取消",
        [
            "Cancel",
            "キャンセル",
            "취소",
            "Abbrechen",
            "Annuler",
            "Cancelar",
            "Отмена",
        ],
    ),
    (
        "拉取镜像",
        [
            "Pull image",
            "イメージをプル",
            "이미지 가져오기",
            "Image pullen",
            "Récupérer une image",
            "Puxar imagem",
            "Загрузить образ",
        ],
    ),
    (
        "输入镜像引用，例如 nginx:latest 或 registry.example.com/app:v1",
        [
            "Enter an image reference, e.g. nginx:latest or registry.example.com/app:v1",
            "イメージ参照を入力 (例: nginx:latest、registry.example.com/app:v1)",
            "이미지 참조를 입력하세요. 예: nginx:latest 또는 registry.example.com/app:v1",
            "Image-Referenz eingeben, z. B. nginx:latest oder registry.example.com/app:v1",
            "Saisissez une référence d'image, p. ex. nginx:latest ou registry.example.com/app:v1",
            "Informe uma referência de imagem, p. ex. nginx:latest ou registry.example.com/app:v1",
            "Укажите ссылку на образ, например nginx:latest или registry.example.com/app:v1",
        ],
    ),
    (
        "镜像引用",
        [
            "Image reference",
            "イメージ参照",
            "이미지 참조",
            "Image-Referenz",
            "Référence de l'image",
            "Referência da imagem",
            "Ссылка на образ",
        ],
    ),
    (
        "为镜像打标签",
        [
            "Tag image",
            "イメージにタグを付ける",
            "이미지에 태그 지정",
            "Image taggen",
            "Étiqueter l'image",
            "Marcar tag na imagem",
            "Присвоить тег образу",
        ],
    ),
    (
        "仓库",
        [
            "Repository",
            "リポジトリ",
            "저장소",
            "Repository",
            "Dépôt",
            "Repositório",
            "Репозиторий",
        ],
    ),
    ("确定", ["OK", "OK", "확인", "OK", "OK", "OK", "ОК"]),
    (
        "新建网络",
        [
            "New network",
            "ネットワークを新規作成",
            "새 네트워크",
            "Neues Netzwerk",
            "Nouveau réseau",
            "Nova rede",
            "Новая сеть",
        ],
    ),
    (
        "选择容器",
        [
            "Select a container",
            "コンテナを選択",
            "컨테이너 선택",
            "Container auswählen",
            "Sélectionner un conteneur",
            "Selecionar um contêiner",
            "Выберите контейнер",
        ],
    ),
    (
        "接入",
        [
            "Connect",
            "接続",
            "연결",
            "Verbinden",
            "Connecter",
            "Conectar",
            "Подключить",
        ],
    ),
    (
        "新建数据卷",
        [
            "New volume",
            "ボリュームを新規作成",
            "새 볼륨",
            "Neues Volume",
            "Nouveau volume",
            "Novo volume",
            "Новый том",
        ],
    ),
    (
        "重命名容器",
        [
            "Rename container",
            "コンテナの名前を変更",
            "컨테이너 이름 바꾸기",
            "Container umbenennen",
            "Renommer le conteneur",
            "Renomear contêiner",
            "Переименовать контейнер",
        ],
    ),
    (
        "新名称",
        [
            "New name",
            "新しい名前",
            "새 이름",
            "Neuer Name",
            "Nouveau nom",
            "Novo nome",
            "Новое имя",
        ],
    ),
    (
        "强制删除容器？",
        [
            "Force-remove the container?",
            "コンテナを強制削除しますか？",
            "컨테이너를 강제 삭제할까요?",
            "Container zwangsweise entfernen?",
            "Supprimer le conteneur de force?",
            "Remover o contêiner à força?",
            "Принудительно удалить контейнер?",
        ],
    ),
    (
        "强制删除镜像？",
        [
            "Force-remove the image?",
            "イメージを強制削除しますか？",
            "이미지를 강제 삭제할까요?",
            "Image zwangsweise entfernen?",
            "Supprimer l'image de force ?",
            "Remover a imagem à força?",
            "Принудительно удалить образ?",
        ],
    ),
    (
        "删除容器？",
        [
            "Remove the container?",
            "コンテナを削除しますか？",
            "컨테이너를 삭제할까요?",
            "Container entfernen?",
            "Supprimer le conteneur ?",
            "Remover o contêiner?",
            "Удалить контейнер?",
        ],
    ),
    (
        "删除镜像？",
        [
            "Remove the image?",
            "イメージを削除しますか？",
            "이미지를 삭제할까요?",
            "Image entfernen?",
            "Supprimer l'image ?",
            "Remover a imagem?",
            "Удалить образ?",
        ],
    ),
    (
        "删除镜像并删除依赖的容器？",
        [
            "Remove the image and its dependent containers?",
            "イメージと依存するコンテナを削除しますか？",
            "이미지와 종속된 컨테이너를 삭제할까요?",
            "Image und abhängige Container entfernen?",
            "Supprimer l'image et les conteneurs qui en dépendent ?",
            "Remover a imagem e os contêineres dependentes?",
            "Удалить образ и зависящие от него контейнеры?",
        ],
    ),
    (
        "该镜像被以下已停止的容器使用，无法直接删除。确认后将先删除这些容器，再删除镜像。",
        [
            "This image is used by the following stopped containers, so it cannot be deleted directly. Confirming will delete these containers first, then the image.",
            "このイメージは次の停止中のコンテナで使用されているため、直接削除できません。確認すると、これらのコンテナを削除してからイメージを削除します。",
            "이 이미지는 다음 중지된 컨테이너에서 사용 중이므로 바로 삭제할 수 없습니다. 확인하면 이 컨테이너들을 먼저 삭제한 뒤 이미지를 삭제합니다.",
            "Dieses Image wird von den folgenden gestoppten Containern verwendet und kann nicht direkt entfernt werden. Nach der Bestätigung werden zuerst diese Container und dann das Image entfernt.",
            "Cette image est utilisée par les conteneurs arrêtés suivants et ne peut pas être supprimée directement. La confirmation supprimera d'abord ces conteneurs, puis l'image.",
            "Esta imagem está sendo usada pelos seguintes contêineres parados e não pode ser removida diretamente. Ao confirmar, estes contêineres serão removidos primeiro e depois a imagem.",
            "Этот образ используется следующими остановленными контейнерами и не может быть удалён напрямую. После подтверждения сначала будут удалены эти контейнеры, а затем образ.",
        ],
    ),
    (
        "删除网络？",
        [
            "Remove the network?",
            "ネットワークを削除しますか？",
            "네트워크를 삭제할까요?",
            "Netzwerk entfernen?",
            "Supprimer le réseau ?",
            "Remover a rede?",
            "Удалить сеть?",
        ],
    ),
    (
        "删除数据卷？",
        [
            "Remove the volume?",
            "ボリュームを削除しますか？",
            "볼륨을 삭제할까요?",
            "Volume entfernen?",
            "Supprimer le volume ?",
            "Remover o volume?",
            "Удалить том?",
        ],
    ),
    (
        "删除所有已停止的容器，运行中的容器不受影响。",
        [
            "Removes all stopped containers; running containers are left alone.",
            "停止中のすべてのコンテナを削除します。実行中のコンテナは影響を受けません。",
            "중지된 모든 컨테이너를 삭제합니다. 실행 중인 컨테이너는 영향을 받지 않습니다.",
            "Entfernt alle gestoppten Container; laufende Container bleiben unberührt.",
            "Supprime tous les conteneurs arrêtés ; les conteneurs en cours d'exécution ne sont pas affectés.",
            "Remove todos os contêineres parados; contêineres em execução não são afetados.",
            "Удаляет все остановленные контейнеры; работающие контейнеры не затрагиваются.",
        ],
    ),
    (
        "删除没有标签且未被任何容器（包括已停止容器）使用的悬空镜像；带标签的镜像和它们依赖的中间层会保留。",
        [
            "Removes dangling images with no tags that no container (including stopped ones) uses; tagged images and the intermediate layers they depend on are kept.",
            "タグがなく、どのコンテナ（停止中を含む）にも使用されていないダングリングイメージを削除します。タグ付きイメージとその依存中間レイヤーは保持されます。",
            "태그가 없고 어떤 컨테이너(중지된 컨테이너 포함)도 사용하지 않는 댕글링 이미지를 삭제합니다. 태그된 이미지와 해당 이미지가 의존하는 중간 레이어는 유지됩니다.",
            "Entfernt verwaiste Images ohne Tags, die kein Container (auch gestoppte) verwendet; getaggte Images und die von ihnen benötigten Zwischenschichten bleiben erhalten.",
            "Supprime les images orphelines sans tag qu'aucun conteneur (y compris arrêté) n'utilise ; les images étiquetées et leurs couches intermédiaires sont conservées.",
            "Remove imagens órfãs sem tag que nenhum contêiner (incluindo os parados) usa; imagens com tag e as camadas intermediárias das quais dependem são mantidas.",
            "Удаляет висячие образы без тегов, которые не использует ни один контейнер (включая остановленные); образы с тегами и нужные им промежуточные слои сохраняются.",
        ],
    ),
    (
        "删除没有被任何容器使用的自定义网络；Docker 预定义网络会保留。",
        [
            "Removes custom networks that no container uses; Docker's predefined networks are kept.",
            "どのコンテナにも使用されていないカスタムネットワークを削除します。Docker の定義済みネットワークは保持されます。",
            "어떤 컨테이너도 사용하지 않는 사용자 지정 네트워크를 삭제합니다. Docker 기본 네트워크는 유지됩니다.",
            "Entfernt benutzerdefinierte Netzwerke, die kein Container verwendet; die vordefinierten Docker-Netzwerke bleiben erhalten.",
            "Supprime les réseaux personnalisés qu'aucun conteneur n'utilise ; les réseaux prédéfinis de Docker sont conservés.",
            "Remove redes personalizadas que nenhum contêiner usa; as redes predefinidas do Docker são mantidas.",
            "Удаляет пользовательские сети, которые не использует ни один контейнер; предопределённые сети Docker сохраняются.",
        ],
    ),
    (
        "删除没有被任何容器使用的匿名数据卷；命名数据卷会保留。",
        [
            "Removes anonymous volumes that no container uses; named volumes are kept.",
            "どのコンテナにも使用されていない匿名ボリュームを削除します。名前付きボリュームは保持されます。",
            "어떤 컨테이너도 사용하지 않는 익명 볼륨을 삭제합니다. 이름이 지정된 볼륨은 유지됩니다.",
            "Entfernt anonyme Volumes, die kein Container verwendet; benannte Volumes bleiben erhalten.",
            "Supprime les volumes anonymes qu'aucun conteneur n'utilise ; les volumes nommés sont conservés.",
            "Remove volumes anônimos que nenhum contêiner usa; volumes nomeados são mantidos.",
            "Удаляет анонимные тома, которые не использует ни один контейнер; именованные тома сохраняются.",
        ],
    ),
    (
        "清理已停止的容器、悬空的镜像、未使用的自定义网络和匿名数据卷；运行中的容器、带标签的镜像及其依赖的中间层，以及正在使用的资源都会保留。",
        [
            "Prunes stopped containers, dangling images, unused custom networks and anonymous volumes; running containers, tagged images with the intermediate layers they depend on, and resources in use are kept.",
            "停止中のコンテナ、ダングリングイメージ、未使用のカスタムネットワーク、匿名ボリュームを整理します。実行中のコンテナ、タグ付きイメージとその依存中間レイヤー、使用中のリソースは保持されます。",
            "중지된 컨테이너, 댕글링 이미지, 사용하지 않는 사용자 지정 네트워크 및 익명 볼륨을 정리합니다. 실행 중인 컨테이너, 태그된 이미지와 해당 이미지가 의존하는 중간 레이어, 사용 중인 리소스는 유지됩니다.",
            "Bereinigt gestoppte Container, verwaiste Images, nicht verwendete benutzerdefinierte Netzwerke und anonyme Volumes; laufende Container, getaggte Images samt benötigter Zwischenschichten und verwendete Ressourcen bleiben erhalten.",
            "Nettoie les conteneurs arrêtés, les images orphelines, les réseaux personnalisés inutilisés et les volumes anonymes ; les conteneurs en cours d'exécution, les images étiquetées avec leurs couches intermédiaires et les ressources utilisées sont conservés.",
            "Limpa contêineres parados, imagens órfãs, redes personalizadas não utilizadas e volumes anônimos; contêineres em execução, imagens com tag com suas camadas intermediárias e recursos em uso são mantidos.",
            "Очищает остановленные контейнеры, висячие образы, неиспользуемые пользовательские сети и анонимные тома; работающие контейнеры, образы с тегами с нужными им промежуточными слоями и используемые ресурсы сохраняются.",
        ],
    ),
    (
        "清理未使用资源？",
        [
            "Prune unused resources?",
            "未使用リソースを整理しますか？",
            "사용하지 않는 리소스를 정리할까요?",
            "Nicht verwendete Ressourcen bereinigen?",
            "Nettoyer les ressources inutilisées ?",
            "Limpar recursos não utilizados?",
            "Очистить неиспользуемые ресурсы?",
        ],
    ),
    (
        "确认操作",
        [
            "Confirm action",
            "操作を確認",
            "작업 확인",
            "Aktion bestätigen",
            "Confirmer l'action",
            "Confirmar ação",
            "Подтвердить действие",
        ],
    ),
    (
        "此操作不可撤销。",
        [
            "This action cannot be undone.",
            "この操作は取り消せません。",
            "이 작업은 취소할 수 없습니다.",
            "Diese Aktion kann nicht rückgängig gemacht werden.",
            "Cette action est irréversible.",
            "Esta ação não pode ser desfeita.",
            "Это действие нельзя отменить.",
        ],
    ),
    (
        "确认",
        [
            "Confirm",
            "確認",
            "확인",
            "Bestätigen",
            "Confirmer",
            "Confirmar",
            "Подтвердить",
        ],
    ),
    (
        "一并删除",
        [
            "Remove All",
            "まとめて削除",
            "함께 삭제",
            "Alle entfernen",
            "Tout supprimer",
            "Remover tudo",
            "Удалить всё",
        ],
    ),
    (
        "刷新全部",
        [
            "Refresh all",
            "すべて更新",
            "모두 새로고침",
            "Alle aktualisieren",
            "Actualiser tout",
            "Atualizar tudo",
            "Обновить всё",
        ],
    ),
    (
        "连接 Docker 失败",
        [
            "Failed to connect to Docker",
            "Docker への接続に失敗しました",
            "Docker에 연결하지 못했습니다",
            "Verbindung zu Docker fehlgeschlagen",
            "Échec de la connexion à Docker",
            "Falha ao conectar ao Docker",
            "Не удалось подключиться к Docker",
        ],
    ),
    (
        "已连接 Docker daemon",
        [
            "Connected to Docker daemon",
            "Docker daemon に接続しました",
            "Docker daemon에 연결됨",
            "Mit Docker-Daemon verbunden",
            "Connecté au daemon Docker",
            "Conectado ao daemon do Docker",
            "Подключено к демону Docker",
        ],
    ),
    (
        "事件流",
        [
            "Event stream",
            "イベントストリーム",
            "이벤트 스트림",
            "Ereignisstrom",
            "Flux d'événements",
            "Fluxo de eventos",
            "Поток событий",
        ],
    ),
    (
        "检查容器",
        [
            "Inspect container",
            "コンテナを検査",
            "컨테이너 검사",
            "Container untersuchen",
            "Inspecter le conteneur",
            "Inspecionar contêiner",
            "Проверить контейнер",
        ],
    ),
    (
        "检查网络",
        [
            "Inspect network",
            "ネットワークを検査",
            "네트워크 검사",
            "Netzwerk untersuchen",
            "Inspecter le réseau",
            "Inspecionar rede",
            "Проверить сеть",
        ],
    ),
    (
        "检查数据卷",
        [
            "Inspect volume",
            "ボリュームを検査",
            "볼륨 검사",
            "Volume untersuchen",
            "Inspecter le volume",
            "Inspecionar volume",
            "Проверить том",
        ],
    ),
    (
        "检查镜像",
        [
            "Inspect image",
            "イメージを検査",
            "이미지 검사",
            "Image untersuchen",
            "Inspecter l'image",
            "Inspecionar imagem",
            "Проверить образ",
        ],
    ),
    (
        "{label}完成：{}",
        [
            "{label} completed: {}",
            "{label} 完了: {}",
            "{label} 완료: {}",
            "{label} abgeschlossen: {}",
            "{label} terminé : {}",
            "{label} concluído: {}",
            "{label} завершено: {}",
        ],
    ),
    (
        "{label}失败：{error}",
        [
            "{label} failed: {error}",
            "{label} に失敗しました: {error}",
            "{label} 실패: {error}",
            "{label} fehlgeschlagen: {error}",
            "{label} a échoué : {error}",
            "{label} falhou: {error}",
            "{label} не удалось: {error}",
        ],
    ),
    (
        "镜像操作完成",
        [
            "Image operation completed",
            "イメージ操作が完了しました",
            "이미지 작업 완료",
            "Image-Vorgang abgeschlossen",
            "Opération sur l'image terminée",
            "Operação de imagem concluída",
            "Операция с образом завершена",
        ],
    ),
    (
        "镜像操作失败",
        [
            "Image operation failed",
            "イメージ操作に失敗しました",
            "이미지 작업 실패",
            "Image-Vorgang fehlgeschlagen",
            "Opération sur l'image échouée",
            "Operação de imagem falhou",
            "Операция с образом не удалась",
        ],
    ),
    (
        "容器已创建：{}",
        [
            "Container created: {}",
            "コンテナを作成しました: {}",
            "컨테이너 생성됨: {}",
            "Container erstellt: {}",
            "Conteneur créé : {}",
            "Contêiner criado: {}",
            "Контейнер создан: {}",
        ],
    ),
    (
        "创建容器失败",
        [
            "Failed to create container",
            "コンテナの作成に失敗しました",
            "컨테이너 생성 실패",
            "Container konnte nicht erstellt werden",
            "Échec de la création du conteneur",
            "Falha ao criar contêiner",
            "Не удалось создать контейнер",
        ],
    ),
    (
        "拉取镜像失败",
        [
            "Failed to pull image",
            "イメージのプルに失敗しました",
            "이미지 가져오기 실패",
            "Image konnte nicht geladen werden",
            "Échec de la récupération de l'image",
            "Falha ao puxar imagem",
            "Не удалось загрузить образ",
        ],
    ),
    (
        "拉取完成：{reference}",
        [
            "Pull complete: {reference}",
            "プルが完了しました: {reference}",
            "가져오기 완료: {reference}",
            "Pull abgeschlossen: {reference}",
            "Récupération terminée : {reference}",
            "Puxamento concluído: {reference}",
            "Загрузка завершена: {reference}",
        ],
    ),
    (
        "构建镜像 {}",
        [
            "Building image {}",
            "イメージ {} をビルド中",
            "이미지 {} 빌드 중",
            "Image {} wird gebaut",
            "Construction de l'image {}",
            "Construindo imagem {}",
            "Сборка образа {}",
        ],
    ),
    (
        "读取 Compose 项目",
        [
            "Reading Compose projects",
            "Compose プロジェクトを読み込み中",
            "Compose 프로젝트를 읽는 중",
            "Compose-Projekte werden gelesen",
            "Lecture des projets Compose",
            "Lendo projetos Compose",
            "Чтение проектов Compose",
        ],
    ),
    (
        "网络已创建：{name}",
        [
            "Network created: {name}",
            "ネットワークを作成しました: {name}",
            "네트워크 생성됨: {name}",
            "Netzwerk erstellt: {name}",
            "Réseau créé : {name}",
            "Rede criada: {name}",
            "Сеть создана: {name}",
        ],
    ),
    (
        "创建网络失败",
        [
            "Failed to create network",
            "ネットワークの作成に失敗しました",
            "네트워크 생성 실패",
            "Netzwerk konnte nicht erstellt werden",
            "Échec de la création du réseau",
            "Falha ao criar rede",
            "Не удалось создать сеть",
        ],
    ),
    (
        "网络已删除：{name}",
        [
            "Network removed: {name}",
            "ネットワークを削除しました: {name}",
            "네트워크 삭제됨: {name}",
            "Netzwerk entfernt: {name}",
            "Réseau supprimé : {name}",
            "Rede removida: {name}",
            "Сеть удалена: {name}",
        ],
    ),
    (
        "删除网络失败",
        [
            "Failed to remove network",
            "ネットワークの削除に失敗しました",
            "네트워크 삭제 실패",
            "Netzwerk konnte nicht entfernt werden",
            "Échec de la suppression du réseau",
            "Falha ao remover rede",
            "Не удалось удалить сеть",
        ],
    ),
    (
        "容器已接入网络",
        [
            "Container connected to network",
            "コンテナをネットワークに接続しました",
            "컨테이너를 네트워크에 연결함",
            "Container mit Netzwerk verbunden",
            "Conteneur connecté au réseau",
            "Contêiner conectado à rede",
            "Контейнер подключён к сети",
        ],
    ),
    (
        "接入网络失败",
        [
            "Failed to connect container to network",
            "コンテナのネットワーク接続に失敗しました",
            "컨테이너 네트워크 연결 실패",
            "Container konnte nicht mit Netzwerk verbunden werden",
            "Échec de la connexion du conteneur au réseau",
            "Falha ao conectar contêiner à rede",
            "Не удалось подключить контейнер к сети",
        ],
    ),
    (
        "容器已断开网络",
        [
            "Container disconnected from network",
            "コンテナをネットワークから切断しました",
            "컨테이너 네트워크 연결 해제됨",
            "Container vom Netzwerk getrennt",
            "Conteneur déconnecté du réseau",
            "Contêiner desconectado da rede",
            "Контейнер отключён от сети",
        ],
    ),
    (
        "断开网络失败",
        [
            "Failed to disconnect container",
            "コンテナのネットワーク切断に失敗しました",
            "컨테이너 연결 해제 실패",
            "Container konnte nicht getrennt werden",
            "Échec de la déconnexion du conteneur",
            "Falha ao desconectar contêiner",
            "Не удалось отключить контейнер",
        ],
    ),
    (
        "数据卷已创建：{name}",
        [
            "Volume created: {name}",
            "ボリュームを作成しました: {name}",
            "볼륨 생성됨: {name}",
            "Volume erstellt: {name}",
            "Volume créé : {name}",
            "Volume criado: {name}",
            "Том создан: {name}",
        ],
    ),
    (
        "创建数据卷失败",
        [
            "Failed to create volume",
            "ボリュームの作成に失敗しました",
            "볼륨 생성 실패",
            "Volume konnte nicht erstellt werden",
            "Échec de la création du volume",
            "Falha ao criar volume",
            "Не удалось создать том",
        ],
    ),
    (
        "数据卷已删除：{name}",
        [
            "Volume removed: {name}",
            "ボリュームを削除しました: {name}",
            "볼륨 삭제됨: {name}",
            "Volume entfernt: {name}",
            "Volume supprimé : {name}",
            "Volume removido: {name}",
            "Том удалён: {name}",
        ],
    ),
    (
        "删除数据卷失败",
        [
            "Failed to remove volume",
            "ボリュームの削除に失敗しました",
            "볼륨 삭제 실패",
            "Volume konnte nicht entfernt werden",
            "Échec de la suppression du volume",
            "Falha ao remover volume",
            "Не удалось удалить том",
        ],
    ),
    (
        "清理完成，释放 {}",
        [
            "Prune complete, reclaimed {}",
            "整理が完了しました、{} を解放",
            "정리 완료, {} 확보",
            "Bereinigung abgeschlossen, {} freigegeben",
            "Nettoyage terminé, {} récupérés",
            "Limpeza concluída, {} liberados",
            "Очистка завершена, освобождено {}",
        ],
    ),
    (
        "清理失败",
        [
            "Prune failed",
            "整理に失敗しました",
            "정리 실패",
            "Bereinigung fehlgeschlagen",
            "Échec du nettoyage",
            "Falha na limpeza",
            "Очистка не удалась",
        ],
    ),
    (
        "日志流",
        [
            "Log stream",
            "ログストリーム",
            "로그 스트림",
            "Protokollstrom",
            "Flux de journaux",
            "Fluxo de logs",
            "Поток журнала",
        ],
    ),
    (
        "统计流",
        [
            "Stats stream",
            "統計ストリーム",
            "통계 스트림",
            "Statistikstrom",
            "Flux de statistiques",
            "Fluxo de estatísticas",
            "Поток статистики",
        ],
    ),
    (
        "读取 Docker 信息",
        [
            "Reading Docker info",
            "Docker 情報を読み込み中",
            "Docker 정보 읽는 중",
            "Docker-Informationen werden gelesen",
            "Lecture des informations Docker",
            "Lendo informações do Docker",
            "Чтение сведений Docker",
        ],
    ),
    (
        "读取容器列表",
        [
            "Reading container list",
            "コンテナ一覧を読み込み中",
            "컨테이너 목록 읽는 중",
            "Containerliste wird gelesen",
            "Lecture de la liste des conteneurs",
            "Lendo lista de contêineres",
            "Чтение списка контейнеров",
        ],
    ),
    (
        "读取镜像列表",
        [
            "Reading image list",
            "イメージ一覧を読み込み中",
            "이미지 목록 읽는 중",
            "Imageliste wird gelesen",
            "Lecture de la liste des images",
            "Lendo lista de imagens",
            "Чтение списка образов",
        ],
    ),
    (
        "读取网络列表",
        [
            "Reading network list",
            "ネットワーク一覧を読み込み中",
            "네트워크 목록 읽는 중",
            "Netzwerkliste wird gelesen",
            "Lecture de la liste des réseaux",
            "Lendo lista de redes",
            "Чтение списка сетей",
        ],
    ),
    (
        "读取数据卷列表",
        [
            "Reading volume list",
            "ボリューム一覧を読み込み中",
            "볼륨 목록 읽는 중",
            "Volumeliste wird gelesen",
            "Lecture de la liste des volumes",
            "Lendo lista de volumes",
            "Чтение списка томов",
        ],
    ),
    (
        "构建上下文不是目录：{}",
        [
            "Build context is not a directory: {}",
            "ビルドコンテキストがディレクトリではありません: {}",
            "빌드 컨텍스트가 디렉터리가 아닙니다: {}",
            "Build-Kontext ist kein Verzeichnis: {}",
            "Le contexte de build n'est pas un répertoire : {}",
            "O contexto de build não é um diretório: {}",
            "Контекст сборки не является каталогом: {}",
        ],
    ),
    (
        "无法执行 docker compose：{error}",
        [
            "Cannot run docker compose: {error}",
            "docker compose を実行できません: {error}",
            "docker compose를 실행할 수 없습니다: {error}",
            "docker compose kann nicht ausgeführt werden: {error}",
            "Impossible d'exécuter docker compose : {error}",
            "Não é possível executar docker compose: {error}",
            "Не удалось запустить docker compose: {error}",
        ],
    ),
    (
        "启动",
        [
            "Start",
            "開始",
            "시작",
            "Starten",
            "Démarrer",
            "Iniciar",
            "Запустить",
        ],
    ),
    (
        "停止",
        [
            "Stop",
            "停止",
            "중지",
            "Stoppen",
            "Arrêter",
            "Parar",
            "Остановить",
        ],
    ),
    (
        "暂停",
        [
            "Pause",
            "一時停止",
            "일시 정지",
            "Pausieren",
            "Suspendre",
            "Pausar",
            "Приостановить",
        ],
    ),
    (
        "继续",
        [
            "Resume",
            "再開",
            "계속",
            "Fortsetzen",
            "Reprendre",
            "Continuar",
            "Продолжить",
        ],
    ),
    (
        "结束进程",
        [
            "Kill",
            "終了",
            "강제 종료",
            "Beenden",
            "Terminer",
            "Matar",
            "Завершить",
        ],
    ),
    (
        "启动中",
        [
            "Starting",
            "開始中",
            "시작 중",
            "Wird gestartet",
            "Démarrage",
            "Iniciando",
            "Запускается",
        ],
    ),
    (
        "停止中",
        [
            "Stopping",
            "停止中",
            "중지 중",
            "Wird gestoppt",
            "Arrêt",
            "Parando",
            "Останавливается",
        ],
    ),
    (
        "暂停中",
        [
            "Pausing",
            "一時停止中",
            "일시 정지 중",
            "Wird pausiert",
            "Suspension",
            "Pausando",
            "Приостанавливается",
        ],
    ),
    (
        "恢复中",
        [
            "Resuming",
            "再開中",
            "재개 중",
            "Wird fortgesetzt",
            "Reprise",
            "Continuando",
            "Возобновляется",
        ],
    ),
    (
        "结束中",
        [
            "Killing",
            "終了中",
            "강제 종료 중",
            "Wird beendet",
            "Terminaison",
            "Matando",
            "Завершается",
        ],
    ),
    (
        "重命名中",
        [
            "Renaming",
            "名前を変更中",
            "이름 변경 중",
            "Wird umbenannt",
            "Renommage",
            "Renomeando",
            "Переименовывается",
        ],
    ),
    (
        "刚刚",
        [
            "just now",
            "たった今",
            "방금",
            "gerade eben",
            "à l'instant",
            "agora mesmo",
            "только что",
        ],
    ),
    (
        "{} 分钟前",
        [
            "{} min ago",
            "{} 分前",
            "{}분 전",
            "vor {} Min.",
            "il y a {} min",
            "há {} min",
            "{} мин назад",
        ],
    ),
    (
        "{} 小时前",
        [
            "{} h ago",
            "{} 時間前",
            "{}시간 전",
            "vor {} Std.",
            "il y a {} h",
            "há {} h",
            "{} ч назад",
        ],
    ),
    (
        "{} 天前",
        [
            "{} d ago",
            "{} 日前",
            "{}일 전",
            "vor {} Tagen",
            "il y a {} j",
            "há {} d",
            "{} дн назад",
        ],
    ),
    (
        "语言",
        [
            "Language", "言語", "언어", "Sprache", "Langue", "Idioma", "Язык",
        ],
    ),
    (
        "界面语言",
        [
            "Interface language",
            "表示言語",
            "인터페이스 언어",
            "Interface-Sprache",
            "Langue de l'interface",
            "Idioma da interface",
            "Язык интерфейса",
        ],
    ),
    (
        "Docker 管理器",
        [
            "Docker Manager",
            "Docker マネージャー",
            "Docker 관리자",
            "Docker-Manager",
            "Gestionnaire Docker",
            "Gerenciador Docker",
            "Диспетчер Docker",
        ],
    ),
    (
        "在本地终端打开",
        [
            "Open in local terminal",
            "ローカル端末で開く",
            "로컬 터미널에서 열기",
            "Im lokalen Terminal öffnen",
            "Ouvrir dans le terminal local",
            "Abrir no terminal local",
            "Открыть в локальном терминале",
        ],
    ),
    (
        "用系统自带终端打开，支持 Tab 补全与 Ctrl+C",
        [
            "Open with the system terminal, with Tab completion and Ctrl+C",
            "システムの端末で開きます。Tab 補完と Ctrl+C に対応",
            "시스템 터미널에서 열기, Tab 자동 완성 및 Ctrl+C 지원",
            "Im System-Terminal öffnen, mit Tab-Vervollständigung und Ctrl+C",
            "Ouvrir dans le terminal système, avec complétion par tabulation et Ctrl+C",
            "Abrir no terminal do sistema, com conclusão por Tab e Ctrl+C",
            "Открыть в системном терминале с дополнением по Tab и Ctrl+C",
        ],
    ),
    (
        "已在 {terminal} 中打开终端",
        [
            "Opened a terminal in {terminal}",
            "{terminal} で端末を開きました",
            "{terminal}에서 터미널을 열었습니다",
            "Terminal in {terminal} geöffnet",
            "Terminal ouvert dans {terminal}",
            "Terminal aberto no {terminal}",
            "Терминал открыт в {terminal}",
        ],
    ),
    (
        "未找到 docker 命令，请先把 Docker 加入 PATH",
        [
            "docker command not found; add Docker to PATH first",
            "docker コマンドが見つかりません。先に Docker を PATH に追加してください",
            "docker 명령을 찾을 수 없습니다. 먼저 Docker를 PATH에 추가하세요",
            "docker-Befehl nicht gefunden; füge Docker zuerst zu PATH hinzu",
            "Commande docker introuvable ; ajoutez d'abord Docker au PATH",
            "Comando docker não encontrado; adicione o Docker ao PATH primeiro",
            "Команда docker не найдена; сначала добавьте Docker в PATH",
        ],
    ),
    (
        "没有找到可用的终端模拟器",
        [
            "No usable terminal emulator found",
            "利用可能な端末エミュレータが見つかりません",
            "사용 가능한 터미널 에뮬레이터를 찾을 수 없습니다",
            "Kein geeigneter Terminal-Emulator gefunden",
            "Aucun émulateur de terminal disponible",
            "Nenhum emulador de terminal disponível",
            "Доступный эмулятор терминала не найден",
        ],
    ),
    (
        "打开本地终端失败",
        [
            "Failed to open the local terminal",
            "ローカル端末を開けませんでした",
            "로컬 터미널을 열지 못했습니다",
            "Lokales Terminal konnte nicht geöffnet werden",
            "Échec de l'ouverture du terminal local",
            "Falha ao abrir o terminal local",
            "Не удалось открыть локальный терминал",
        ],
    ),
];

static INDEX: OnceLock<HashMap<&'static str, [String; 7]>> = OnceLock::new();

/// Translations keep the anonymous `{}` slots of the source text; `tf!` binds them by name, so
/// number them once when the index is built.
fn numbered(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut index = 0;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        out.push_str(&format!("{{p{index}}}"));
        index += 1;
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// `tf!` renames positional `{}` slots to `{p0}`, `{p1}`, … so it can bind values by name.
/// Lookups use the original spelling with anonymous slots.
fn canonical(key: &str) -> Cow<'_, str> {
    let Some(at) = key.find("{p") else {
        return Cow::Borrowed(key);
    };
    let mut out = String::with_capacity(key.len());
    let mut rest = &key[..at];
    out.push_str(rest);
    rest = &key[at..];
    while let Some(at) = rest.find("{p") {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 2..];
        let digits = tail.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || !tail[digits..].starts_with('}') {
            out.push_str(&rest[at..at + 2]);
            rest = &rest[at + 2..];
            continue;
        }
        out.push_str("{}");
        rest = &tail[digits + 1..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// Looks up a Chinese source string. Every call site passes a literal, so the key is checked by
/// the compiler and the table by the tests below.
pub fn tr(key: &'static str) -> &'static str {
    let index = INDEX.get_or_init(|| {
        PHRASES
            .iter()
            .map(|(chinese, translations)| {
                let values = std::array::from_fn(|i| numbered(translations[i]));
                (*chinese, values)
            })
            .collect()
    });
    let language = current() as usize;
    if language == 0 {
        key
    } else {
        let canonical = canonical(key);
        index
            .get(canonical.as_ref())
            .map(|values| values[language - 1].as_str())
            .unwrap_or(key)
    }
}

/// A translated string with `{name}` placeholders, for messages that interpolate values.
/// Usage: `tf!("当前状态：{status}", status = &self.status)`.
#[macro_export]
macro_rules! tf {
    ($key:literal $(, $name:ident = $value:expr)* $(,)?) => {{
        let mut text = $crate::i18n::tr($key).to_owned();
        $(
            text = text.replace(concat!("{", stringify!($name), "}"), &format!("{}", $value));
        )*
        text
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_all_phrases() {
        let mut keys = std::collections::HashSet::new();
        for (chinese, translations) in PHRASES {
            assert!(keys.insert(*chinese), "duplicate key: {chinese}");
            assert!(!chinese.is_empty());
            for translation in translations {
                assert!(!translation.is_empty(), "missing translation for {chinese}");
            }
        }
    }

    #[test]
    fn placeholders_survive_translation() {
        for (chinese, translations) in PHRASES {
            let expected = chinese.matches('{').count();
            for translation in translations {
                assert_eq!(translation.matches('{').count(), expected, "{chinese}");
            }
        }
    }
}
