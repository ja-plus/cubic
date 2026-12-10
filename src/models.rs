//! UI-facing data types and the message protocol between the UI thread and the Docker worker.

use serde_json::Value;

#[derive(Debug, Clone, Default)]
pub struct Overview {
    pub version: String,
    pub api_version: String,
    pub os: String,
    pub kernel: String,
    pub storage_driver: String,
    pub containers: i64,
    pub running: i64,
    pub paused: i64,
    pub stopped: i64,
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

#[derive(Debug, Clone)]
pub enum ImageAction {
    Remove { force: bool },
    Tag { repository: String, tag: String },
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
    RefreshAll { all_containers: bool },
    RefreshContainers { all: bool },
    RefreshImages,
    RefreshNetworks,
    RefreshVolumes,
    InspectContainer(String),
    InspectImage(String),
    InspectNetwork(String),
    InspectVolume(String),
    ContainerAction { id: String, action: ContainerAction },
    ImageAction { id: String, action: ImageAction },
    CreateContainer(ContainerCreateParams),
    PullImage(String),
    BuildImage(BuildImageParams),
    ComposeList,
    ComposeAction { dir: String, action: ComposeAction },
    CreateNetwork { name: String, driver: String },
    RemoveNetwork(String),
    ConnectNetwork { network: String, container: String },
    DisconnectNetwork { network: String, container: String },
    CreateVolume { name: String, driver: String },
    RemoveVolume(String),
    Prune(PruneTarget),
    StartLogs(String),
    StopLogs(String),
    StartStats(String),
    StopStats(String),
    StartExec { container: String, command: String },
    SendExec { container: String, line: String },
    StopExec(String),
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
    ExecReady {
        container: String,
        exec_id: String,
    },
    ExecOutput {
        container: String,
        text: String,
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
        "刚刚".to_owned()
    } else if delta < 3600 {
        format!("{} 分钟前", delta / 60)
    } else if delta < 86_400 {
        format!("{} 小时前", delta / 3600)
    } else {
        format!("{} 天前", delta / 86_400)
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
