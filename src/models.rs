//! UI-facing data types and the message protocol between the UI thread and the Docker worker.

use crate::i18n::tr;
use crate::tf;
use serde_json::Value;

#[derive(Debug, Clone, Default)]
pub struct Overview {
    pub version: String,
    pub api_version: String,
    pub os: String,
    pub kernel: String,
    pub storage_driver: String,
    pub images: i64,
    pub networks: usize,
    pub volumes: usize,
}

#[derive(Debug, Clone, Default)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub created: i64,
    pub ports: String,
    pub size: String,
}

#[derive(Debug, Clone, Default)]
pub struct ImageInfo {
    pub id: String,
    pub tags: String,
    pub created: i64,
    pub size: u64,
    pub containers: i64,
    /// Short id of the local parent image, when this image was built from another local one.
    pub parent: Option<String>,
    /// Short ids of the images whose parent is this image.
    pub children: Vec<String>,
}

impl ImageInfo {
    /// The individual repository:tag references of the image; a dangling image has none.
    pub fn tag_list(&self) -> Vec<&str> {
        self.tags
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty() && *tag != "<none>")
            .collect()
    }

    /// Docker refuses to delete an image by ID unless it has at most one tag reference;
    /// removing a multi-tag image has to be forced, which drops every tag at once.
    pub fn needs_force_remove(&self) -> bool {
        self.tag_list().len() > 1
    }
}

/// Fills every image's `children` from the other images' `parent` links. All ids are compared
/// shortened, as the lists carry them.
pub fn link_image_children(images: &mut [ImageInfo]) {
    let mut children: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    for image in images.iter() {
        if let Some(parent) = &image.parent {
            children
                .entry(parent.clone())
                .or_default()
                .push(image.id.clone());
        }
    }
    for image in images.iter_mut() {
        if let Some(mut ids) = children.remove(&image.id) {
            ids.sort();
            image.children = ids;
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct NetworkInfo {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub subnet: String,
    pub containers: usize,
}

#[derive(Debug, Clone, Default)]
pub struct VolumeInfo {
    pub name: String,
    pub driver: String,
    pub mountpoint: String,
    pub created: String,
    pub scope: String,
}

#[derive(Debug, Clone, Default)]
pub struct ComposeProject {
    pub name: String,
    pub status: String,
    pub config_files: String,
    pub working_dir: String,
}

#[derive(Debug, Clone, Default)]
pub struct StatsSample {
    pub cpu_percent: f64,
    pub mem_used: u64,
    pub mem_limit: u64,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub pids: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogStream {
    StdOut,
    StdErr,
    System,
}

#[derive(Debug, Clone)]
pub struct LogChunk {
    pub stream: LogStream,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum ContainerAction {
    Start,
    Stop,
    Restart,
    Pause,
    Unpause,
    Kill,
    Remove { force: bool },
    Rename { name: String },
}

impl ContainerAction {
    /// The verb the page puts on the action: "启动", "停止", …
    pub fn label(&self) -> &'static str {
        match self {
            Self::Start => tr("启动"),
            Self::Stop => tr("停止"),
            Self::Restart => tr("重启"),
            Self::Pause => tr("暂停"),
            Self::Unpause => tr("继续"),
            Self::Kill => tr("结束进程"),
            Self::Remove { .. } => tr("删除"),
            Self::Rename { .. } => tr("重命名"),
        }
    }

    /// What the container is doing while the action runs, as its state column says it:
    /// "启动中", "重启中", … — the words Docker itself would report as a state.
    pub fn progress_label(&self) -> &'static str {
        match self {
            Self::Start => tr("启动中"),
            Self::Stop => tr("停止中"),
            Self::Restart => tr("重启中"),
            Self::Pause => tr("暂停中"),
            Self::Unpause => tr("恢复中"),
            Self::Kill => tr("结束中"),
            Self::Remove { .. } => tr("删除中"),
            Self::Rename { .. } => tr("重命名中"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ImageAction {
    Remove {
        force: bool,
    },
    /// Delete the containers using the image, then delete the image itself.
    RemoveWithContainers {
        force: bool,
        containers: Vec<String>,
    },
    Tag {
        repository: String,
        tag: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PruneTarget {
    Containers,
    Images,
    Networks,
    Volumes,
    All,
}

#[derive(Debug, Clone, Default)]
pub struct ContainerCreateParams {
    pub image: String,
    pub name: String,
    pub ports: String,
    pub env: String,
    pub volumes: String,
    pub command: String,
    pub entrypoint: String,
    pub network_mode: String,
    pub restart_policy: String,
    pub memory_mb: i64,
    pub nano_cpus: i64,
    pub working_dir: String,
    pub user: String,
    pub labels: String,
    pub privileged: bool,
    pub tty: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BuildImageParams {
    pub context: String,
    pub dockerfile: String,
    pub tag: String,
    pub no_cache: bool,
}

#[derive(Debug, Clone)]
pub enum ComposeAction {
    Up { build: bool },
    Down { volumes: bool },
    Restart,
    Logs { tail: String },
    Ps,
    Pull,
    Config,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum EngineCommand {
    RefreshAll,
    RefreshContainers,
    RefreshImages,
    RefreshNetworks,
    RefreshVolumes,
    InspectContainer(String),
    InspectImage(String),
    InspectNetwork(String),
    InspectVolume(String),
    ContainerAction {
        id: String,
        action: ContainerAction,
    },
    ImageAction {
        id: String,
        action: ImageAction,
    },
    CreateContainer(ContainerCreateParams),
    PullImage(String),
    BuildImage(BuildImageParams),
    ComposeList,
    ComposeAction {
        dir: String,
        action: ComposeAction,
    },
    CreateNetwork {
        name: String,
        driver: String,
    },
    RemoveNetwork(String),
    ConnectNetwork {
        network: String,
        container: String,
    },
    DisconnectNetwork {
        network: String,
        container: String,
    },
    CreateVolume {
        name: String,
        driver: String,
    },
    RemoveVolume(String),
    Prune(PruneTarget),
    StartLogs(String),
    StopLogs(String),
    StartStats(String),
    StopStats(String),
    /// Open a shell in `container` with the platform's own terminal emulator, so line editing,
    /// completion and Ctrl+C are handled by a real terminal rather than this app's input row.
    OpenExternalTerminal {
        container: String,
        shell: String,
    },
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    Status(String),
    Error(String),
    Overview(Overview),
    Containers(Vec<ContainerInfo>),
    Images(Vec<ImageInfo>),
    Networks(Vec<NetworkInfo>),
    Volumes(Vec<VolumeInfo>),
    Detail {
        key: String,
        value: Value,
    },
    Logs {
        id: String,
        chunk: LogChunk,
    },
    Stats {
        id: String,
        sample: StatsSample,
    },
    /// A terminal could not be opened in `container` — it is not running, or has no emulator.
    /// The page draws `message` in the terminal pane, where the user is looking.
    OpenTerminalFailed {
        container: String,
        message: String,
    },
    /// A command on a container has finished, whether it worked or not: the page stops showing
    /// the container as busy. Sent for every [`ContainerAction`], or the buttons would keep
    /// spinning.
    ContainerActionDone {
        id: String,
        action: ContainerAction,
        error: Option<String>,
    },
    /// An image command has finished, whether it worked or not: the page stops showing a
    /// pending removal.
    ImageActionDone {
        id: String,
        action: ImageAction,
        error: Option<String>,
    },
    /// Docker refused to remove `id` because stopped containers still use it. The page asks the
    /// user whether those containers may be removed first.
    ImageInUse {
        id: String,
        force: bool,
        containers: Vec<ContainerInfo>,
    },
    /// Removing a network has finished, whether it worked or not.
    NetworkActionDone {
        id: String,
        error: Option<String>,
    },
    /// Removing a volume has finished, whether it worked or not.
    VolumeActionDone {
        name: String,
        error: Option<String>,
    },
    DaemonEvent(String),
    StreamClosed(String),
    ComposeProjects(Vec<ComposeProject>),
    TaskOutput {
        title: String,
        text: String,
        ok: bool,
    },
}

pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

pub fn short_id(id: &str) -> String {
    let clean = id.strip_prefix("sha256:").unwrap_or(id);
    clean.chars().take(12).collect()
}

/// The number of containers made from an image, or a dash when the daemon left it out: it
/// answers -1 rather than 0 when it does not count them.
pub fn container_count(count: i64) -> String {
    if count < 0 {
        "-".to_owned()
    } else {
        count.to_string()
    }
}

pub fn relative_time(seconds: i64) -> String {
    if seconds <= 0 {
        return "-".to_owned();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let delta = (now - seconds).max(0);
    if delta < 60 {
        tr("刚刚").to_owned()
    } else if delta < 3600 {
        tf!("{p0} 分钟前", p0 = delta / 60)
    } else if delta < 86_400 {
        tf!("{p0} 小时前", p0 = delta / 3600)
    } else {
        tf!("{p0} 天前", p0 = delta / 86_400)
    }
}

pub fn split_args(input: &str) -> Vec<String> {
    input
        .split_whitespace()
        .map(str::to_owned)
        .filter(|part| !part.is_empty())
        .collect()
}

pub fn parse_key_values(input: &str) -> Vec<String> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}
