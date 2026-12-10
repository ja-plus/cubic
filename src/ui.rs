//! CPUI user interface for cubic.

use crate::config::{AppConfig, ThemeMode, clamp_window_size};
use crate::engine::EngineHandle;
use crate::models::*;
use cpui::{App, Bitmap, Color, FileDialog, IconName, Tone, Ui};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::sync::{OnceLock, mpsc::Receiver};
use std::time::{Duration, Instant};

/// Docker's blue, as the accent of both themes.
const ACCENT_LIGHT: u32 = 0x0284c7;
const ACCENT_DARK: u32 = 0x38bdf8;
/// The room a table keeps inside its frame and between two columns.
const COLUMN_GAP: f32 = 12.0;
/// The margin of a page around its content.
const PAGE_PADDING: f32 = 20.0;
/// The logo of the sidebar, decoded once.
static LOGO: OnceLock<Option<Bitmap>> = OnceLock::new();

fn logo() -> Option<&'static Bitmap> {
    LOGO.get_or_init(|| Bitmap::from_png(include_bytes!("../icons/128x128.png")).ok())
        .as_ref()
}

/// How long the window size has to hold still before it is written to the settings file.
const SIZE_SETTLE: Duration = Duration::from_millis(600);

/// The pages the sidebar opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Containers,
    Images,
    Networks,
    Volumes,
    Compose,
    Build,
    Events,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DetailTab {
    Info,
    Logs,
    Stats,
    Terminal,
    Inspect,
}

#[derive(Debug, Clone)]
enum DetailTarget {
    Container(String),
    Image(String),
    Network(String),
    Volume(String),
}

#[derive(Debug, Clone)]
enum ConfirmAction {
    RemoveContainer { id: String, force: bool },
    RemoveImage { id: String, force: bool },
    RemoveNetwork(String),
    RemoveVolume(String),
    Prune(PruneTarget),
}

pub struct CubicApp {
    config: AppConfig,
    engine: Option<EngineHandle>,
    events: Option<Receiver<EngineEvent>>,

    page: Page,
    search: String,
    show_all: bool,
    status: String,
    /// The pages show the sample set rather than what a daemon reports; see [`CubicApp::sample`].
    sample: bool,
    /// The dialog to open on the next frame; see [`CubicApp::open_dialog`].
    dialog_request: Option<String>,
    /// The page drawn last frame: a filter typed for one list should not follow the user to
    /// another, where it would hide rows for a word that means nothing there.
    page_drawn: Page,

    overview: Overview,
    containers: Vec<ContainerInfo>,
    images: Vec<ImageInfo>,
    networks: Vec<NetworkInfo>,
    volumes: Vec<VolumeInfo>,
    compose_projects: Vec<ComposeProject>,
    task_outputs: Vec<(String, String, bool)>,

    selected_container: Option<usize>,
    selected_image: Option<usize>,
    selected_network: Option<usize>,
    selected_volume: Option<usize>,
    selected_compose: Option<usize>,

    detail: Option<DetailTarget>,
    detail_open_requested: bool,
    detail_tab: DetailTab,
    details: HashMap<String, Value>,
    logs: HashMap<String, Vec<String>>,
    stats: HashMap<String, StatsSample>,
    exec_output: HashMap<String, Vec<String>>,
    exec_command: HashMap<String, String>,
    exec_input: HashMap<String, String>,
    active_streams: HashSet<String>,

    daemon_events: Vec<String>,
    confirm: Option<ConfirmAction>,
    create_container: ContainerCreateParams,
    pull_reference: String,
    new_network: String,
    new_network_driver: String,
    new_volume: String,
    new_volume_driver: String,
    tag_repo: String,
    tag_name: String,
    connect_container: String,
    rename_container: String,
    compose_logs_tail: String,
    compose_build: bool,
    compose_down_volumes: bool,
    build_dockerfile: String,
    build_no_cache: bool,
    refresh_pending: bool,
    last_auto_refresh: Instant,

    /// The window size last seen, and when it last changed.
    window_size: (f32, f32),
    window_size_changed: Option<Instant>,
}

impl Default for CubicApp {
    fn default() -> Self {
        let config = AppConfig::load();
        Self {
            config,
            engine: None,
            events: None,
            page: Page::Overview,
            search: String::new(),
            show_all: true,
            status: "正在连接 Docker…".to_owned(),
            sample: false,
            dialog_request: None,
            page_drawn: Page::Overview,
            overview: Overview::default(),
            containers: Vec::new(),
            images: Vec::new(),
            networks: Vec::new(),
            volumes: Vec::new(),
            compose_projects: Vec::new(),
            task_outputs: Vec::new(),
            selected_container: None,
            selected_image: None,
            selected_network: None,
            selected_volume: None,
            selected_compose: None,
            detail: None,
            detail_open_requested: false,
            detail_tab: DetailTab::Info,
            details: HashMap::new(),
            logs: HashMap::new(),
            stats: HashMap::new(),
            exec_output: HashMap::new(),
            exec_command: HashMap::new(),
            exec_input: HashMap::new(),
            active_streams: HashSet::new(),
            daemon_events: Vec::new(),
            confirm: None,
            create_container: ContainerCreateParams {
                tty: true,
                ..Default::default()
            },
            pull_reference: String::new(),
            new_network: String::new(),
            new_network_driver: "bridge".to_owned(),
            new_volume: String::new(),
            new_volume_driver: "local".to_owned(),
            tag_repo: String::new(),
            tag_name: "latest".to_owned(),
            connect_container: String::new(),
            rename_container: String::new(),
            compose_logs_tail: "200".to_owned(),
            compose_build: false,
            compose_down_volumes: false,
            build_dockerfile: "Dockerfile".to_owned(),
            build_no_cache: false,
            refresh_pending: false,
            last_auto_refresh: Instant::now(),
            window_size: (0.0, 0.0),
            window_size_changed: None,
        }
    }
}

impl CubicApp {
    fn ensure_engine(&mut self, ui: &mut Ui<'_>) {
        if self.engine.is_none() && !self.sample {
            let (engine, events) = EngineHandle::start(ui.waker());
            self.engine = Some(engine);
            self.events = Some(events);
            self.send(EngineCommand::ComposeList);
        }
    }

    fn send(&self, command: EngineCommand) {
        if let Some(engine) = &self.engine {
            engine.send(command);
        }
    }

    /// Opens `page`, as a click in the sidebar does.
    pub fn open(&mut self, page: Page) {
        self.page = page;
    }

    /// Opens the dialog `key` on the next frame, as a click on the button that shows it does.
    /// The pages draw their dialogs every frame; this is how a frame without a pointer opens one.
    pub fn open_dialog(&mut self, key: &str) {
        self.dialog_request = Some(key.to_owned());
    }

    /// The app holding a handful of sample resources, for drawing a page without a daemon
    /// behind it — a screenshot, say. It never opens a session, so the pages keep what they
    /// were given instead of filling in from the engine.
    pub fn sample() -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let ago = |minutes: i64| now - minutes * 60;
        // A full id of sixty-four hex digits, as the engine hands them out; the tables show the
        // first twelve.
        let id = |seed: u64| {
            let mut state = seed | 1;
            (0..64)
                .map(|_| {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    char::from_digit((state >> 33) as u32 % 16, 16).unwrap_or('0')
                })
                .collect::<String>()
        };

        Self {
            sample: true,
            status: "已连接 Docker Engine".to_owned(),
            overview: Overview {
                version: "27.4.1".to_owned(),
                api_version: "1.47".to_owned(),
                os: "linux".to_owned(),
                kernel: "6.8.0-45-generic".to_owned(),
                storage_driver: "overlay2".to_owned(),
                containers: 8,
                running: 4,
                paused: 1,
                stopped: 3,
                images: 9,
                networks: 3,
                volumes: 4,
            },
            containers: vec![
                Sample::container(
                    &id(0x31),
                    "orders-web",
                    "nginx:1.27-alpine",
                    "running",
                    "Up 2 hours",
                    ago(118),
                    "8080→80",
                ),
                Sample::container(
                    &id(0x72),
                    "orders-api",
                    "ghcr.io/acme/orders-api:2.4.1",
                    "running",
                    "Up 2 hours",
                    ago(120),
                    "3000→3000",
                ),
                Sample::container(
                    &id(0xa5),
                    "orders-worker",
                    "ghcr.io/acme/orders-worker:2.4.1",
                    "running",
                    "Up 2 hours",
                    ago(120),
                    "",
                ),
                Sample::container(
                    &id(0x1c),
                    "orders-db",
                    "postgres:16-alpine",
                    "running",
                    "Up 2 hours",
                    ago(126),
                    "5432",
                ),
                Sample::container(
                    &id(0xe4),
                    "grafana",
                    "grafana/grafana:11.2.0",
                    "paused",
                    "Up 5 hours (Paused)",
                    ago(320),
                    "3001→3000",
                ),
                Sample::container(
                    &id(0x58),
                    "prometheus",
                    "prom/prometheus:v2.54.1",
                    "exited",
                    "Exited (1) 3 hours ago",
                    ago(1400),
                    "9090→9090",
                ),
                Sample::container(
                    &id(0xb9),
                    "nightly-import",
                    "python:3.12-slim",
                    "exited",
                    "Exited (0) 9 hours ago",
                    ago(700),
                    "",
                ),
                Sample::container(
                    &id(0x2d),
                    "smoke-test",
                    "alpine:3.20",
                    "exited",
                    "Exited (0) 2 days ago",
                    ago(2900),
                    "",
                ),
            ],
            images: vec![
                Sample::image(
                    &id(0x07),
                    "nginx:1.27-alpine, nginx:alpine",
                    192,
                    ago(43_200),
                    1,
                ),
                Sample::image(&id(0x88), "ghcr.io/acme/orders-api:2.4.1", 228, ago(600), 1),
                Sample::image(
                    &id(0x3e),
                    "ghcr.io/acme/orders-worker:2.4.1",
                    196,
                    ago(600),
                    1,
                ),
                Sample::image(&id(0x91), "postgres:16-alpine", 246, ago(20_160), 1),
                Sample::image(&id(0x4f), "grafana/grafana:11.2.0", 402, ago(28_800), 1),
                Sample::image(&id(0xc6), "prom/prometheus:v2.54.1", 286, ago(40_320), 1),
                Sample::image(&id(0x15), "python:3.12-slim", 124, ago(14_400), 0),
                Sample::image(&id(0x6b), "alpine:3.20", 8, ago(57_600), 0),
                Sample::image(&id(0xd2), "<none>", 64, ago(120), 0),
            ],
            networks: vec![
                Sample::network(&id(0x21), "bridge", "bridge", "local", "172.17.0.0/16", 3),
                Sample::network(&id(0x9a), "host", "host", "local", "", 0),
                Sample::network(
                    &id(0x5c),
                    "orders_default",
                    "bridge",
                    "local",
                    "172.20.0.0/16",
                    4,
                ),
            ],
            volumes: vec![
                Sample::volume("orders_pgdata"),
                Sample::volume("orders_assets"),
                Sample::volume("prometheus-data"),
                Sample::volume("grafana-storage"),
            ],
            compose_projects: vec![
                Sample::compose(
                    "orders",
                    "running(3)",
                    "/srv/orders/compose.yaml",
                    "/srv/orders",
                ),
                Sample::compose(
                    "monitoring",
                    "exited(1)",
                    "/srv/monitoring/compose.yaml",
                    "/srv/monitoring",
                ),
            ],
            ..Self::default()
        }
    }

    fn save_config(&mut self) {
        if let Err(error) = self.config.save() {
            self.status = format!("保存设置失败：{error}");
        }
    }

    /// Remembers the window size the user left the window at.
    ///
    /// Resizing draws frames continuously, so the size is written only once it has held still for
    /// [`SIZE_SETTLE`]; a maximized window's size is not saved, as it is the screen's, not theirs.
    fn remember_window_size(&mut self, ui: &mut Ui<'_>) {
        let size = ui.window_size();
        if size == self.window_size {
            if let Some(changed) = self.window_size_changed
                && changed.elapsed() >= SIZE_SETTLE
            {
                self.window_size_changed = None;
                let size = clamp_window_size(size, None);
                if !ui.window_maximized() && self.config.window_size != Some(size) {
                    self.config.window_size = Some(size);
                    self.save_config();
                }
            } else if self.window_size_changed.is_some() {
                ui.request_repaint_after(SIZE_SETTLE);
            }
            return;
        }
        self.window_size = size;
        // The first frame reports the size the window opened at; that is not a resize.
        self.window_size_changed = Some(Instant::now());
    }

    /// A page title with its subtitle, and the actions of the page at the right.
    fn page_header(
        &mut self,
        ui: &mut Ui<'_>,
        title: &str,
        subtitle: &str,
        actions: impl FnOnce(&mut Self, &mut Ui<'_>),
    ) {
        ui.row().w_fill().items_center().gap(12).children(|ui| {
            ui.column().gap(2).children(|ui| {
                ui.heading(title);
                ui.text(subtitle).text_sm().muted();
            });
            ui.spacer();
            actions(self, ui);
        });
    }

    /// A labelled figure for the overview: a tinted icon, the caption and the value.
    fn stat_card(
        ui: &mut Ui<'_>,
        label: &str,
        value: impl std::fmt::Display,
        icon: IconName,
        color: Color,
    ) {
        ui.card().p(14).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.row()
                    .size(26, 26)
                    .center()
                    .rounded(7)
                    .bg(color.alpha(0.12))
                    .children(|ui| {
                        ui.icon(icon).size(15).text_color(color);
                    });
                ui.text(label).text_sm().muted();
            });
            ui.title(value);
        });
    }

    /// A coloured badge for a container's state.
    fn state_badge(ui: &mut Ui<'_>, state: &str) {
        let (label, tone) = match state {
            "running" => ("运行中", Tone::Success),
            "paused" => ("已暂停", Tone::Warning),
            "restarting" => ("重启中", Tone::Accent),
            "removing" => ("删除中", Tone::Danger),
            "created" => ("已创建", Tone::Accent),
            "dead" => ("已失效", Tone::Danger),
            "exited" => ("已停止", Tone::Neutral),
            "" => ("-", Tone::Neutral),
            other => (other, Tone::Neutral),
        };
        ui.badge(label).tone(tone);
    }

    fn refresh(&self) {
        self.send(EngineCommand::RefreshAll {
            all_containers: self.show_all,
        });
        self.send(EngineCommand::ComposeList);
    }

    fn drain_events(&mut self) {
        let Some(receiver) = self.events.take() else {
            return;
        };
        for event in receiver.try_iter() {
            match event {
                EngineEvent::Status(text) => self.status = text,
                EngineEvent::Error(text) => self.status = format!("错误：{text}"),
                EngineEvent::Overview(value) => self.overview = value,
                EngineEvent::Containers(items) => {
                    self.containers = items;
                    if self
                        .selected_container
                        .is_some_and(|i| i >= self.containers.len())
                    {
                        self.selected_container = None;
                    }
                }
                EngineEvent::Images(items) => {
                    self.images = items;
                    if self.selected_image.is_some_and(|i| i >= self.images.len()) {
                        self.selected_image = None;
                    }
                }
                EngineEvent::Networks(items) => {
                    self.networks = items;
                    if self
                        .selected_network
                        .is_some_and(|i| i >= self.networks.len())
                    {
                        self.selected_network = None;
                    }
                }
                EngineEvent::Volumes(items) => {
                    self.volumes = items;
                    if self
                        .selected_volume
                        .is_some_and(|i| i >= self.volumes.len())
                    {
                        self.selected_volume = None;
                    }
                }
                EngineEvent::Detail { key, value } => {
                    self.details.insert(key, value);
                }
                EngineEvent::Logs { id, chunk } => {
                    let lines = self.logs.entry(id).or_default();
                    for line in chunk.text.lines() {
                        let prefix = match chunk.stream {
                            LogStream::StdErr => "ERR ",
                            LogStream::System => "SYS ",
                            LogStream::StdOut => "",
                        };
                        lines.push(format!("{prefix}{line}"));
                    }
                    if lines.len() > 4000 {
                        lines.drain(..lines.len() - 4000);
                    }
                }
                EngineEvent::Stats { id, sample } => {
                    self.stats.insert(id, sample);
                }
                EngineEvent::ExecReady { container, exec_id } => {
                    self.status = format!("终端已就绪：{exec_id}");
                    self.active_streams.insert(format!("exec:{container}"));
                }
                EngineEvent::ExecOutput { container, text } => {
                    let lines = self.exec_output.entry(container).or_default();
                    lines.extend(text.lines().map(str::to_owned));
                    if lines.len() > 4000 {
                        lines.drain(..lines.len() - 4000);
                    }
                }
                EngineEvent::DaemonEvent(text) => {
                    self.daemon_events.insert(0, text);
                    self.daemon_events.truncate(200);
                    self.refresh_pending = true;
                }
                EngineEvent::ComposeProjects(items) => {
                    self.compose_projects = items;
                }
                EngineEvent::TaskOutput { title, text, ok } => {
                    self.task_outputs.insert(0, (title.clone(), text, ok));
                    self.task_outputs.truncate(12);
                    self.status = if ok {
                        format!("{title} 完成")
                    } else {
                        format!("{title} 失败，请查看输出")
                    };
                }
                EngineEvent::StreamClosed(key) => {
                    self.active_streams.remove(&key);
                }
            }
        }
        self.events = Some(receiver);
    }

    fn maybe_auto_refresh(&mut self) {
        if !self.refresh_pending {
            return;
        }
        if self.last_auto_refresh.elapsed() >= Duration::from_secs(2) {
            self.refresh_pending = false;
            self.last_auto_refresh = Instant::now();
            self.send(EngineCommand::RefreshContainers { all: self.show_all });
            match self.page {
                Page::Images => self.send(EngineCommand::RefreshImages),
                Page::Networks => self.send(EngineCommand::RefreshNetworks),
                Page::Volumes => self.send(EngineCommand::RefreshVolumes),
                _ => {}
            }
        }
    }

    fn selected_container(&self) -> Option<&ContainerInfo> {
        self.selected_container.and_then(|i| self.containers.get(i))
    }

    fn selected_image(&self) -> Option<&ImageInfo> {
        self.selected_image.and_then(|i| self.images.get(i))
    }

    fn selected_network(&self) -> Option<&NetworkInfo> {
        self.selected_network.and_then(|i| self.networks.get(i))
    }

    fn selected_volume(&self) -> Option<&VolumeInfo> {
        self.selected_volume.and_then(|i| self.volumes.get(i))
    }

    fn visible_containers(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        self.containers
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                let state_ok = self.show_all || item.state == "running";
                let search_ok = query.is_empty()
                    || item.name.to_lowercase().contains(&query)
                    || item.image.to_lowercase().contains(&query)
                    || item.id.contains(&query);
                state_ok && search_ok
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn visible_images(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        self.images
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                query.is_empty()
                    || item.tags.to_lowercase().contains(&query)
                    || item.id.contains(&query)
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn visible_networks(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        self.networks
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                query.is_empty()
                    || item.name.to_lowercase().contains(&query)
                    || item.driver.to_lowercase().contains(&query)
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn visible_volumes(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        self.volumes
            .iter()
            .enumerate()
            .filter(|(_, item)| query.is_empty() || item.name.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    /// Whether `page` shows a list that can be filtered: the pages that do not — the overview,
    /// the build form, the event stream, the settings — carry no filter.
    fn lists(page: Page) -> bool {
        matches!(
            page,
            Page::Containers | Page::Images | Page::Networks | Page::Volumes
        )
    }

    /// What the filter over `page` looks through, named as the page names it.
    fn filter_hint(page: Page) -> &'static str {
        match page {
            Page::Containers => "搜索容器：名称 / 镜像 / ID",
            Page::Images => "搜索镜像：标签 / ID",
            Page::Networks => "搜索网络：名称 / 驱动",
            Page::Volumes => "搜索数据卷：名称",
            _ => "",
        }
    }

    /// The bar over a list: its filter, a way to clear it, and a refresh of that list alone.
    fn list_bar(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        ui.row()
            .w_fill()
            .px(16)
            .py(8)
            .gap(8)
            .bg(theme.surface)
            .children(|ui| {
                ui.text_input(&mut self.search)
                    .placeholder(Self::filter_hint(self.page))
                    .w(320);
                if !self.search.is_empty() {
                    let clear = ui
                        .button("")
                        .icon(IconName::Close)
                        .icon_only()
                        .ghost()
                        .response();
                    ui.tooltip(&clear, "清除筛选");
                    if clear.clicked() {
                        self.search.clear();
                    }
                }
                ui.spacer();
                if ui
                    .button("刷新")
                    .icon(IconName::Refresh)
                    .outline()
                    .clicked()
                {
                    self.refresh_page();
                }
            });
    }

    /// Refreshes what the open page shows, rather than the whole engine: the button sits over
    /// one list, and should do what that list needs.
    fn refresh_page(&self) {
        match self.page {
            Page::Containers => self.send(EngineCommand::RefreshContainers { all: self.show_all }),
            Page::Images => self.send(EngineCommand::RefreshImages),
            Page::Networks => self.send(EngineCommand::RefreshNetworks),
            Page::Volumes => self.send(EngineCommand::RefreshVolumes),
            Page::Compose => self.send(EngineCommand::ComposeList),
            _ => self.refresh(),
        }
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        // The rail paints the fill of its rows from the theme's muted, which is also the colour
        // of the rail itself: a muted row on a muted rail would not show, neither under the
        // pointer nor on the current page. The rows are drawn with a deeper shade instead.
        let rows = cpui::Theme {
            muted: theme.muted.mix(theme.foreground, 0.18),
            ..theme
        };
        ui.column().w(208).h_fill().bg(theme.muted).children(|ui| {
            ui.with_theme(rows, |ui| {
                // Brand: the whale logo, the name and the version.
                ui.row().w_fill().px(14).py(12).gap(10).children(|ui| {
                    if let Some(logo) = logo() {
                        ui.image(logo).size(30, 30).alt("Cubic");
                    }
                    ui.column().gap(0).children(|ui| {
                        ui.text("Cubic").font_bold().text_size(15.0);
                        ui.text("Docker Manager").text_sm().muted();
                    });
                });
                ui.separator();
                ui.column().w_fill().p(10).gap(2).children(|ui| {
                    ui.sidebar_label("引擎");
                    ui.sidebar_item(&mut self.page, Page::Overview, "概览")
                        .icon(IconName::Info);
                    ui.sidebar_label("资源");
                    ui.sidebar_item(&mut self.page, Page::Containers, "容器")
                        .icon(IconName::Containers)
                        .badge(self.containers.len());
                    ui.sidebar_item(&mut self.page, Page::Images, "镜像")
                        .icon(IconName::Layers)
                        .badge(self.images.len());
                    ui.sidebar_item(&mut self.page, Page::Networks, "网络")
                        .icon(IconName::Globe)
                        .badge(self.networks.len());
                    ui.sidebar_item(&mut self.page, Page::Volumes, "数据卷")
                        .icon(IconName::Database)
                        .badge(self.volumes.len());
                    ui.sidebar_item(&mut self.page, Page::Compose, "Compose")
                        .icon(IconName::Package)
                        .badge(self.compose_projects.len());
                    ui.sidebar_item(&mut self.page, Page::Build, "构建镜像")
                        .icon(IconName::Code);
                    ui.sidebar_label("诊断");
                    ui.sidebar_item(&mut self.page, Page::Events, "事件")
                        .icon(IconName::Clock);
                    ui.spacer();
                });
                // Settings stays put at the foot of the sidebar, whatever the window height.
                ui.separator();
                ui.column().w_fill().p(10).children(|ui| {
                    ui.sidebar_item(&mut self.page, Page::Settings, "设置")
                        .icon(IconName::Settings);
                });
            });
        });
    }

    fn status_bar(&self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        ui.row()
            .w_fill()
            .px(16)
            .py(7)
            .gap(8)
            .bg(theme.surface)
            .text_sm()
            .muted()
            .children(|ui| {
                // Green while the daemon answers, red once a command has failed.
                let connected = !self.status.starts_with("错误");
                ui.icon(if connected {
                    IconName::Success
                } else {
                    IconName::Error
                })
                .size(13)
                .text_color(if connected {
                    theme.success
                } else {
                    theme.danger
                });
                ui.text(&self.status);
                ui.spacer();
                ui.text(format_args!(
                    "Engine {} · API {} · {}",
                    self.overview.version, self.overview.api_version, self.overview.os
                ));
            });
    }

    fn overview_page(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        ui.column().w_fill().p(PAGE_PADDING).gap(16).children(|ui| {
            let subtitle = format!(
                "Docker Engine {} · API {} · {}",
                self.overview.version, self.overview.api_version, self.overview.os
            );
            self.page_header(ui, "Docker 概览", &subtitle, |app, ui| {
                if ui
                    .button("立即刷新")
                    .icon(IconName::Refresh)
                    .outline()
                    .clicked()
                {
                    app.refresh();
                }
                if ui
                    .button("清理无用资源")
                    .icon(IconName::Trash)
                    .danger()
                    .clicked()
                {
                    app.confirm = Some(ConfirmAction::Prune(PruneTarget::All));
                    ui.open_dialog("confirm");
                }
            });

            ui.grid(168).gap(12).children(|ui| {
                Self::stat_card(
                    ui,
                    "容器",
                    self.overview.containers,
                    IconName::Containers,
                    theme.accent,
                );
                Self::stat_card(
                    ui,
                    "运行中",
                    self.overview.running,
                    IconName::Play,
                    theme.success,
                );
                Self::stat_card(
                    ui,
                    "已暂停",
                    self.overview.paused,
                    IconName::Pause,
                    theme.warning,
                );
                Self::stat_card(
                    ui,
                    "已停止",
                    self.overview.stopped,
                    IconName::Stop,
                    theme.muted_foreground,
                );
                Self::stat_card(
                    ui,
                    "镜像",
                    self.overview.images,
                    IconName::Layers,
                    Color::hex(0x8b5cf6),
                );
                Self::stat_card(
                    ui,
                    "网络",
                    self.overview.networks,
                    IconName::Globe,
                    Color::hex(0x0d9488),
                );
                Self::stat_card(
                    ui,
                    "数据卷",
                    self.overview.volumes,
                    IconName::Database,
                    Color::hex(0xe11d48),
                );
                Self::stat_card(
                    ui,
                    "Compose",
                    self.compose_projects.len(),
                    IconName::Package,
                    Color::hex(0xf97316),
                );
            });

            ui.heading("引擎信息");
            ui.card().gap(0).children(|ui| {
                let rows = [
                    ("版本", self.overview.version.as_str()),
                    ("API", self.overview.api_version.as_str()),
                    ("操作系统", self.overview.os.as_str()),
                    ("内核", self.overview.kernel.as_str()),
                    ("存储驱动", self.overview.storage_driver.as_str()),
                ];
                let last = rows.len() - 1;
                for (index, (key, value)) in rows.iter().enumerate() {
                    ui.row().w_fill().py(7).gap(12).children(|ui| {
                        ui.text(key).muted().w(96);
                        ui.text(*value).mono();
                    });
                    if index != last {
                        ui.separator();
                    }
                }
            });
        });
    }

    /// The width the elastic column of a table gets, so that its rows span the whole table.
    ///
    /// A table is as wide as the page, but lays its columns out inside a band as narrow as their
    /// own minimum, where a `w_fill` column collapses to that minimum and the row stops short of
    /// the frame, cutting long names with it. `fixed` holds the widths of the other columns.
    fn stretch_width(ui: &mut Ui<'_>, fixed: &[f32], min: f32) -> f32 {
        // The room read is what the page leaves its content; the frame pads a pixel on each
        // side, and a gap separates every pair of columns, with one more at each end of a row.
        let columns = fixed.len() + 1;
        let room = ui.available_width() - 2.0 - COLUMN_GAP * (columns + 1) as f32;
        (room - fixed.iter().sum::<f32>()).max(min)
    }

    /// The references of the images that are here: every tag of every image, never a dangling
    /// image, which has no reference to name it by.
    fn local_image_tags(&self) -> Vec<String> {
        self.images
            .iter()
            .flat_map(|image| image.tags.split(','))
            .map(str::trim)
            .filter(|tag| !tag.is_empty() && *tag != "<none>")
            .map(str::to_owned)
            .collect()
    }

    /// The height of a table row: the theme's, a little airier.
    fn table_row_height(ui: &Ui<'_>) -> f32 {
        ui.theme().row_height + 6.0
    }

    /// A row's first cell: the title, and the line that parts the row from the next one.
    ///
    /// The framework's table draws no lines between rows. Its cells are centred in a row, so
    /// this one takes the row's height and hangs a rule from its bottom edge, past the row's
    /// padding on both sides to meet the frame. `span` is the width between the frame's edges,
    /// and the last row of a table has no line, as the frame closes it.
    fn row_title(ui: &mut Ui<'_>, title: impl Display, span: f32, row_height: f32, divider: bool) {
        // A strut of the row's height: the cells of a row are centred in it, so this one has to
        // span the row for the line to land on its bottom edge.
        ui.row().size(0.0, row_height).children(|_| {});
        if divider {
            // The divider every other border is drawn with, and one device pixel thick: a whole
            // logical pixel lands on two of them at a scaled display and reads as a heavy line.
            let rule = ui.theme().border;
            let hairline = 1.0 / ui.scale_factor();
            let style = cpui::Style::default()
                .absolute()
                .left(-COLUMN_GAP)
                .bottom(0.0)
                .w(span)
                .h(hairline)
                .bg(rule);
            ui.row().style(style).children(|_| {});
        }
        ui.text(title).font_medium();
    }

    fn containers_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_containers();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_container);
        let rows = self.containers.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = format!("显示 {} / {} 个容器", visible.len(), rows.len());
                self.page_header(ui, "容器", &subtitle, |app, ui| {
                    if ui.checkbox(&mut app.show_all, "显示全部").changed() {
                        app.send(EngineCommand::RefreshContainers { all: app.show_all });
                    }
                    if ui.button("新建").icon(IconName::Plus).primary().clicked() {
                        app.send(EngineCommand::RefreshImages);
                        ui.open_dialog("create-container");
                    }
                });

                // The actions of the selected container, grouped by what they do to it.
                let theme = ui.theme();
                ui.row()
                    .w_fill()
                    .px(10)
                    .py(8)
                    .gap(6)
                    .bg(theme.muted)
                    .rounded(8)
                    .children(|ui| {
                        let id = self.selected_container().map(|item| item.id.clone());
                        let state = self.selected_container().map(|item| item.state.clone());
                        let running = state.as_deref() == Some("running");
                        let paused = state.as_deref() == Some("paused");
                        let enabled = id.is_some();
                        if ui
                            .button("启动")
                            .icon(IconName::Play)
                            .disabled(!enabled || running)
                            .clicked()
                        {
                            if let Some(id) = &id {
                                self.send(EngineCommand::ContainerAction {
                                    id: id.clone(),
                                    action: ContainerAction::Start,
                                });
                            }
                        }
                        if ui
                            .button("停止")
                            .icon(IconName::Stop)
                            .disabled(!enabled || !running)
                            .clicked()
                        {
                            if let Some(id) = &id {
                                self.send(EngineCommand::ContainerAction {
                                    id: id.clone(),
                                    action: ContainerAction::Stop,
                                });
                            }
                        }
                        if ui
                            .button("重启")
                            .icon(IconName::Refresh)
                            .disabled(!enabled)
                            .clicked()
                        {
                            if let Some(id) = &id {
                                self.send(EngineCommand::ContainerAction {
                                    id: id.clone(),
                                    action: ContainerAction::Restart,
                                });
                            }
                        }
                        if paused {
                            if ui.button("继续").icon(IconName::Play).clicked() {
                                if let Some(id) = &id {
                                    self.send(EngineCommand::ContainerAction {
                                        id: id.clone(),
                                        action: ContainerAction::Unpause,
                                    });
                                }
                            }
                        } else if ui
                            .button("暂停")
                            .icon(IconName::Pause)
                            .disabled(!enabled || !running)
                            .clicked()
                        {
                            if let Some(id) = &id {
                                self.send(EngineCommand::ContainerAction {
                                    id: id.clone(),
                                    action: ContainerAction::Pause,
                                });
                            }
                        }
                        ui.vertical_separator();
                        if ui
                            .button("日志")
                            .icon(IconName::FileText)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.open_container_detail(DetailTab::Logs);
                        }
                        if ui
                            .button("终端")
                            .icon(IconName::Terminal)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.open_container_detail(DetailTab::Terminal);
                        }
                        if ui
                            .button("详情")
                            .icon(IconName::Info)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.open_container_detail(DetailTab::Info);
                        }
                        ui.spacer();
                        if ui
                            .button("删除")
                            .icon(IconName::Trash)
                            .outline()
                            .disabled(!enabled)
                            .clicked()
                        {
                            if let Some(item) = self.selected_container() {
                                self.confirm = Some(ConfirmAction::RemoveContainer {
                                    id: item.id.clone(),
                                    force: item.state == "running",
                                });
                                ui.open_dialog("confirm");
                            }
                        }
                    });

                if visible.is_empty() {
                    ui.empty("没有容器").icon(IconName::Containers).description(
                        if rows.is_empty() {
                            "还没有容器。点右上角「新建」创建一个。"
                        } else {
                            "没有匹配当前筛选条件的容器。"
                        },
                    );
                } else {
                    let image = Self::stretch_width(ui, &[148.0, 76.0, 96.0, 66.0, 100.0], 120.0);
                    let row_height = Self::table_row_height(ui);
                    let span = ui.available_width() - 2.0;
                    let columns = [
                        cpui::TableColumn::new("名称").w(148),
                        cpui::TableColumn::new("镜像").w(image),
                        cpui::TableColumn::new("状态").w(76),
                        cpui::TableColumn::new("端口").w(96),
                        cpui::TableColumn::new("创建").w(66),
                        cpui::TableColumn::new("ID").w(100),
                    ];
                    ui.table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let last = index + 1 == visible.len();
                            row.cell(|ui| Self::row_title(ui, &item.name, span, row_height, !last));
                            row.text(&item.image).muted();
                            row.cell(|ui| Self::state_badge(ui, &item.state));
                            row.text(&item.ports).muted();
                            row.text(relative_time(item.created)).muted();
                            row.text(short_id(&item.id)).mono().muted().text_sm();
                        });
                }
                self.selected_container = selected.and_then(|index| visible.get(index).copied());
            });
    }

    fn images_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_images();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_image);
        let rows = self.images.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = format!("显示 {} / {} 个镜像", visible.len(), rows.len());
                self.page_header(ui, "镜像", &subtitle, |app, ui| {
                    if ui
                        .button("拉取")
                        .icon(IconName::DownloadLine)
                        .primary()
                        .clicked()
                    {
                        ui.open_dialog("pull-image");
                    }
                    if ui
                        .button("详情")
                        .icon(IconName::Info)
                        .disabled(app.selected_image.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_image() {
                            app.open_detail(DetailTarget::Image(item.id.clone()));
                        }
                    }
                    if ui
                        .button("打标签")
                        .icon(IconName::Edit)
                        .disabled(app.selected_image.is_none())
                        .clicked()
                    {
                        ui.open_dialog("tag-image");
                    }
                    if ui
                        .button("删除")
                        .icon(IconName::Trash)
                        .outline()
                        .disabled(app.selected_image.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_image() {
                            app.confirm = Some(ConfirmAction::RemoveImage {
                                id: item.id.clone(),
                                force: false,
                            });
                            ui.open_dialog("confirm");
                        }
                    }
                    if ui.button("清理").icon(IconName::Eraser).danger().clicked() {
                        app.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                        ui.open_dialog("confirm");
                    }
                });

                if visible.is_empty() {
                    ui.empty("没有镜像")
                        .icon(IconName::Layers)
                        .description(if rows.is_empty() {
                            "本机还没有镜像。点右上角「拉取」下载一个。"
                        } else {
                            "没有匹配搜索词的镜像。"
                        });
                } else {
                    let tags = Self::stretch_width(ui, &[130.0, 110.0, 80.0, 100.0], 200.0);
                    let row_height = Self::table_row_height(ui);
                    let span = ui.available_width() - 2.0;
                    let columns = [
                        cpui::TableColumn::new("标签").w(tags),
                        cpui::TableColumn::new("ID").w(130),
                        cpui::TableColumn::new("大小")
                            .w(110)
                            .align(cpui::Align::End),
                        cpui::TableColumn::new("容器").w(80).align(cpui::Align::End),
                        cpui::TableColumn::new("创建").w(100),
                    ];
                    ui.table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let last = index + 1 == visible.len();
                            row.cell(|ui| Self::row_title(ui, &item.tags, span, row_height, !last));
                            row.text(&item.id).mono().muted();
                            row.text(human_bytes(item.size));
                            row.text(container_count(item.containers));
                            row.text(relative_time(item.created)).muted();
                        });
                }
                self.selected_image = selected.and_then(|index| visible.get(index).copied());
            });
    }

    fn networks_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_networks();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_network);
        let rows = self.networks.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = format!("显示 {} / {} 个网络", visible.len(), rows.len());
                self.page_header(ui, "网络", &subtitle, |app, ui| {
                    if ui.button("新建").icon(IconName::Plus).primary().clicked() {
                        ui.open_dialog("create-network");
                    }
                    if ui
                        .button("接入容器")
                        .icon(IconName::ArrowRight)
                        .disabled(app.selected_network.is_none())
                        .clicked()
                    {
                        ui.open_dialog("connect-network");
                    }
                    if ui
                        .button("详情")
                        .icon(IconName::Info)
                        .disabled(app.selected_network.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_network() {
                            app.open_detail(DetailTarget::Network(item.id.clone()));
                        }
                    }
                    if ui
                        .button("删除")
                        .icon(IconName::Trash)
                        .outline()
                        .disabled(app.selected_network.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_network() {
                            app.confirm = Some(ConfirmAction::RemoveNetwork(item.name.clone()));
                            ui.open_dialog("confirm");
                        }
                    }
                });

                if visible.is_empty() {
                    ui.empty("没有网络")
                        .icon(IconName::Globe)
                        .description("没有匹配的网络。点右上角「新建」创建一个。");
                } else {
                    let name = Self::stretch_width(ui, &[110.0, 90.0, 150.0, 120.0], 120.0);
                    let row_height = Self::table_row_height(ui);
                    let span = ui.available_width() - 2.0;
                    let columns = [
                        cpui::TableColumn::new("名称").w(name),
                        cpui::TableColumn::new("驱动").w(110),
                        cpui::TableColumn::new("作用域").w(90),
                        cpui::TableColumn::new("子网").w(150),
                        cpui::TableColumn::new("ID").w(120),
                    ];
                    ui.table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let last = index + 1 == visible.len();
                            row.cell(|ui| Self::row_title(ui, &item.name, span, row_height, !last));
                            row.text(&item.driver).muted();
                            row.text(&item.scope).muted();
                            row.text(&item.subnet).mono().muted();
                            row.text(short_id(&item.id)).mono().muted();
                        });
                }
                self.selected_network = selected.and_then(|index| visible.get(index).copied());
            });
    }

    fn volumes_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_volumes();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_volume);
        let rows = self.volumes.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = format!("显示 {} / {} 个数据卷", visible.len(), rows.len());
                self.page_header(ui, "数据卷", &subtitle, |app, ui| {
                    if ui.button("新建").icon(IconName::Plus).primary().clicked() {
                        ui.open_dialog("create-volume");
                    }
                    if ui
                        .button("详情")
                        .icon(IconName::Info)
                        .disabled(app.selected_volume.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_volume() {
                            app.open_detail(DetailTarget::Volume(item.name.clone()));
                        }
                    }
                    if ui
                        .button("删除")
                        .icon(IconName::Trash)
                        .outline()
                        .disabled(app.selected_volume.is_none())
                        .clicked()
                    {
                        if let Some(item) = app.selected_volume() {
                            app.confirm = Some(ConfirmAction::RemoveVolume(item.name.clone()));
                            ui.open_dialog("confirm");
                        }
                    }
                });

                if visible.is_empty() {
                    ui.empty("没有数据卷")
                        .icon(IconName::Database)
                        .description("没有匹配的数据卷。点右上角「新建」创建一个。");
                } else {
                    let mountpoint = Self::stretch_width(ui, &[220.0, 100.0, 90.0], 180.0);
                    let row_height = Self::table_row_height(ui);
                    let span = ui.available_width() - 2.0;
                    let columns = [
                        cpui::TableColumn::new("名称").w(220),
                        cpui::TableColumn::new("驱动").w(100),
                        cpui::TableColumn::new("挂载点").w(mountpoint),
                        cpui::TableColumn::new("作用域").w(90),
                    ];
                    ui.table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let last = index + 1 == visible.len();
                            row.cell(|ui| Self::row_title(ui, &item.name, span, row_height, !last));
                            row.text(&item.driver).muted();
                            row.text(&item.mountpoint).mono().muted();
                            row.text(&item.scope).muted();
                        });
                }
                self.selected_volume = selected.and_then(|index| visible.get(index).copied());
            });
    }

    fn compose_page(&mut self, ui: &mut Ui<'_>) {
        let rows = self.compose_projects.clone();
        let mut selected = self.selected_compose;
        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = format!("发现 {} 个 Compose 项目", rows.len());
                self.page_header(ui, "Compose", &subtitle, |app, ui| {
                    if ui
                        .button("刷新项目")
                        .icon(IconName::Refresh)
                        .outline()
                        .clicked()
                    {
                        app.send(EngineCommand::ComposeList);
                    }
                });

                ui.card().gap(12).children(|ui| {
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("项目目录").w(72).muted();
                        ui.text_input(&mut self.config.compose_dir)
                            .placeholder("/path/to/compose/project")
                            .w_fill();
                        if ui.button("选择").icon(IconName::Folder).outline().clicked() {
                            ui.show_file_dialog("compose-dir", FileDialog::open_folder());
                        }
                    });
                    if let Some(paths) = ui.file_dialog_result("compose-dir") {
                        if let Some(path) = paths.first() {
                            self.config.compose_dir = path.to_string_lossy().into_owned();
                            self.save_config();
                        }
                    }

                    let dir = self.config.compose_dir.clone();
                    let enabled = !dir.trim().is_empty();
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.checkbox(&mut self.compose_build, "构建镜像");
                        if ui
                            .button("Up")
                            .icon(IconName::Play)
                            .primary()
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Up {
                                    build: self.compose_build,
                                },
                            });
                        }
                        ui.vertical_separator();
                        ui.checkbox(&mut self.compose_down_volumes, "同时删除卷");
                        if ui
                            .button("Down")
                            .icon(IconName::Stop)
                            .danger()
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Down {
                                    volumes: self.compose_down_volumes,
                                },
                            });
                        }
                        ui.vertical_separator();
                        if ui
                            .button("重启")
                            .icon(IconName::Refresh)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Restart,
                            });
                        }
                        if ui
                            .button("拉取")
                            .icon(IconName::DownloadLine)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Pull,
                            });
                        }
                    });

                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("日志行数").w(72).muted();
                        ui.text_input(&mut self.compose_logs_tail).w(90);
                        if ui
                            .button("日志")
                            .icon(IconName::FileText)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Logs {
                                    tail: self.compose_logs_tail.clone(),
                                },
                            });
                        }
                        if ui
                            .button("PS")
                            .icon(IconName::List)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Ps,
                            });
                        }
                        if ui
                            .button("配置")
                            .icon(IconName::FileConfig)
                            .disabled(!enabled)
                            .clicked()
                        {
                            self.send(EngineCommand::ComposeAction {
                                dir: dir.clone(),
                                action: ComposeAction::Config,
                            });
                        }
                    });
                });

                if rows.is_empty() {
                    ui.empty("没有 Compose 项目")
                        .icon(IconName::Package)
                        .description(
                            "本机还没有运行中的 Compose 项目。填写项目目录后点 Up 启动一个。",
                        );
                } else {
                    let config = Self::stretch_width(ui, &[160.0, 90.0, 200.0], 160.0);
                    let row_height = Self::table_row_height(ui);
                    let span = ui.available_width() - 2.0;
                    let columns = [
                        cpui::TableColumn::new("项目").w(160),
                        cpui::TableColumn::new("状态").w(90),
                        cpui::TableColumn::new("配置文件").w(config),
                        cpui::TableColumn::new("工作目录").w(200),
                    ];
                    ui.table(&columns, rows.len())
                        .row_height(row_height)
                        .h(240)
                        .selected(&mut selected)
                        .show(|row, index| {
                            let item = &rows[index];
                            let last = index + 1 == rows.len();
                            row.cell(|ui| Self::row_title(ui, &item.name, span, row_height, !last));
                            row.text(&item.status).muted();
                            row.text(&item.config_files).mono().muted();
                            row.text(&item.working_dir).mono().muted();
                        });
                }
                if selected != self.selected_compose {
                    self.selected_compose = selected;
                    if let Some(item) = selected.and_then(|index| rows.get(index)) {
                        if !item.working_dir.is_empty() {
                            self.config.compose_dir = item.working_dir.clone();
                            self.save_config();
                        }
                    }
                }

                ui.heading("命令输出");
                let outputs: Vec<(String, String, bool)> = self
                    .task_outputs
                    .iter()
                    .filter(|(title, _, _)| title.starts_with("Compose"))
                    .cloned()
                    .collect();
                if outputs.is_empty() {
                    ui.text("还没有运行过命令。选择项目目录后点 Up / Down / 日志等按钮。")
                        .muted();
                }
                ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                    for (title, text, ok) in &outputs {
                        ui.card().children(|ui| {
                            ui.row().gap(8).children(|ui| {
                                ui.text(title).font_bold();
                                ui.badge(if *ok { "成功" } else { "失败" }).tone(if *ok {
                                    Tone::Success
                                } else {
                                    Tone::Danger
                                });
                            });
                            ui.text(text).mono().text_sm();
                        });
                    }
                });
            });
    }

    fn build_page(&mut self, ui: &mut Ui<'_>) {
        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                self.page_header(
                    ui,
                    "构建镜像",
                    "把构建上下文打包发给 Docker daemon，遵循 .dockerignore",
                    |_, _| {},
                );
                ui.card().gap(12).children(|ui| {
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("构建上下文").w(84).muted();
                        ui.text_input(&mut self.config.build_context)
                            .placeholder("/path/to/project")
                            .w_fill();
                        if ui.button("选择").icon(IconName::Folder).outline().clicked() {
                            ui.show_file_dialog("build-dir", FileDialog::open_folder());
                        }
                    });
                    if let Some(paths) = ui.file_dialog_result("build-dir") {
                        if let Some(path) = paths.first() {
                            self.config.build_context = path.to_string_lossy().into_owned();
                            self.save_config();
                        }
                    }
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("镜像标签").w(84).muted();
                        ui.text_input(&mut self.config.build_tag)
                            .placeholder("my/app:latest")
                            .w_fill();
                        ui.text("Dockerfile").muted();
                        ui.text_input(&mut self.build_dockerfile)
                            .placeholder("Dockerfile")
                            .w(200);
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.checkbox(&mut self.build_no_cache, "不使用缓存");
                        ui.spacer();
                        let ready = !self.config.build_context.trim().is_empty();
                        if ui
                            .button("开始构建")
                            .icon(IconName::Code)
                            .primary()
                            .disabled(!ready)
                            .clicked()
                        {
                            self.save_config();
                            self.send(EngineCommand::BuildImage(BuildImageParams {
                                context: self.config.build_context.clone(),
                                dockerfile: self.build_dockerfile.clone(),
                                tag: self.config.build_tag.clone(),
                                no_cache: self.build_no_cache,
                            }));
                        }
                    });
                });

                ui.heading("构建输出");
                let outputs: Vec<(String, String, bool)> = self
                    .task_outputs
                    .iter()
                    .filter(|(title, _, _)| title.starts_with("构建镜像"))
                    .cloned()
                    .collect();
                if outputs.is_empty() {
                    ui.text("还没有构建过。填好上下文和标签后点「开始构建」。")
                        .muted();
                }
                ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                    for (title, text, ok) in &outputs {
                        ui.card().children(|ui| {
                            ui.row().gap(8).children(|ui| {
                                ui.text(title).font_bold();
                                ui.badge(if *ok { "成功" } else { "失败" }).tone(if *ok {
                                    Tone::Success
                                } else {
                                    Tone::Danger
                                });
                            });
                            ui.text(text).mono().text_sm();
                        });
                    }
                });
            });
    }

    fn events_page(&mut self, ui: &mut Ui<'_>) {
        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                self.page_header(ui, "实时事件", "来自 Docker daemon 的 events 流", |_, _| {});
                let events = self.daemon_events.clone();
                if events.is_empty() {
                    ui.empty("还没有事件")
                        .icon(IconName::Clock)
                        .description("启动、停止或删除容器后，这里会实时出现对应事件。");
                } else {
                    ui.list(events.len()).h_fill().show(|ui, index| {
                        ui.text(&events[index]).mono().text_sm();
                    });
                }
            });
    }

    fn settings_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(PAGE_PADDING).gap(14).children(|ui| {
            self.page_header(ui, "设置与维护", "外观、连接方式与资源清理", |_, _| {});
            ui.card().children(|ui| {
                let accent = ui.theme().accent;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Contrast).size(18).text_color(accent);
                    ui.text("外观").font_bold();
                });
                ui.text("自动模式跟随操作系统主题；切换后立即生效并保存。")
                    .muted()
                    .text_sm();
                let mut theme_changed = false;
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("主题").w(60).muted();
                    if ui
                        .select(
                            &mut self.config.theme,
                            &[
                                (ThemeMode::Auto, "自动"),
                                (ThemeMode::Light, "浅色"),
                                (ThemeMode::Dark, "深色"),
                            ],
                        )
                        .changed()
                    {
                        theme_changed = true;
                    }
                });
                if theme_changed {
                    ui.set_appearance(self.config.theme.appearance());
                    self.save_config();
                }
                ui.separator();
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("窗口").w(60).muted();
                    let (width, height) = self.window_size;
                    ui.text(format_args!("{width:.0} × {height:.0}")).mono();
                    ui.text("调整窗口大小后会自动记住，下次启动沿用。")
                        .muted()
                        .text_sm();
                });
            });
            ui.card().children(|ui| {
                let accent = ui.theme().accent;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Cloud).size(18).text_color(accent);
                    ui.text("连接方式").font_bold();
                });
                ui.text("默认读取 DOCKER_HOST、当前上下文与本机 socket / named pipe。")
                    .muted()
                    .text_sm();
                ui.text(format_args!("当前状态：{}", self.status)).text_sm();
            });
            ui.card().children(|ui| {
                let danger = ui.theme().danger;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Eraser).size(18).text_color(danger);
                    ui.text("清理资源").font_bold();
                });
                ui.text("清理未使用的容器、镜像、网络和数据卷，不会删除正在使用的资源。")
                    .muted()
                    .text_sm();
                ui.row().w_fill().gap(8).children(|ui| {
                    if ui.button("清理容器").outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Containers));
                        ui.open_dialog("confirm");
                    }
                    if ui.button("清理镜像").outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                        ui.open_dialog("confirm");
                    }
                    if ui.button("清理网络").outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Networks));
                        ui.open_dialog("confirm");
                    }
                    if ui.button("清理数据卷").danger().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Volumes));
                        ui.open_dialog("confirm");
                    }
                });
            });
        });
    }

    fn open_container_detail(&mut self, tab: DetailTab) {
        if let Some(item) = self.selected_container() {
            let id = item.id.clone();
            self.detail = Some(DetailTarget::Container(id.clone()));
            self.detail_open_requested = true;
            self.detail_tab = tab;
            self.send(EngineCommand::InspectContainer(id));
        }
    }

    fn open_detail(&mut self, target: DetailTarget) {
        match &target {
            DetailTarget::Container(id) => {
                self.send(EngineCommand::InspectContainer(id.clone()));
            }
            DetailTarget::Image(id) => {
                self.send(EngineCommand::InspectImage(id.clone()));
            }
            DetailTarget::Network(id) => {
                self.send(EngineCommand::InspectNetwork(id.clone()));
            }
            DetailTarget::Volume(name) => {
                self.send(EngineCommand::InspectVolume(name.clone()));
            }
        }
        self.detail_tab = DetailTab::Info;
        self.detail = Some(target);
        self.detail_open_requested = true;
    }

    fn detail_sheet(&mut self, ui: &mut Ui<'_>) {
        let Some(target) = self.detail.clone() else {
            return;
        };
        let title = match &target {
            DetailTarget::Container(id) => format!("容器 {}", short_id(id)),
            DetailTarget::Image(id) => format!("镜像 {}", short_id(id)),
            DetailTarget::Network(id) => format!("网络 {}", short_id(id)),
            DetailTarget::Volume(name) => format!("数据卷 {name}"),
        };
        ui.sheet("detail").title(title).children(|ui| {
            ui.row().w_fill().justify_end().children(|ui| {
                if ui.button("关闭").clicked() {
                    ui.close_dialog("detail");
                }
            });
            match target {
                DetailTarget::Container(id) => self.container_detail(ui, &id),
                DetailTarget::Image(id) => self.json_detail(ui, &format!("image:{id}")),
                DetailTarget::Network(id) => self.json_detail(ui, &format!("network:{id}")),
                DetailTarget::Volume(name) => self.json_detail(ui, &format!("volume:{name}")),
            }
        });
    }

    fn container_detail(&mut self, ui: &mut Ui<'_>, id: &str) {
        ui.tabs(
            &mut self.detail_tab,
            &[
                (DetailTab::Info, "信息"),
                (DetailTab::Logs, "日志"),
                (DetailTab::Stats, "统计"),
                (DetailTab::Terminal, "终端"),
                (DetailTab::Inspect, "Inspect"),
            ],
        );
        match self.detail_tab {
            DetailTab::Info => {
                let summary = self.containers.iter().find(|item| item.id == id).cloned();
                if let Some(item) = summary {
                    ui.card().children(|ui| {
                        for (key, value) in [
                            ("名称", item.name),
                            ("ID", item.id),
                            ("镜像", item.image),
                            ("状态", item.state),
                            ("状态描述", item.status),
                            ("端口", item.ports),
                            ("可写层", item.size),
                        ] {
                            ui.row().w_fill().gap(10).children(|ui| {
                                ui.text(key).muted().w(80);
                                ui.text(value);
                            });
                        }
                    });
                }
                ui.row().gap(8).children(|ui| {
                    if ui.button("重命名").icon(IconName::Edit).clicked() {
                        self.rename_container.clear();
                        ui.open_dialog("rename-container");
                    }
                    if ui
                        .button("强制删除")
                        .icon(IconName::Trash)
                        .danger()
                        .clicked()
                    {
                        self.confirm = Some(ConfirmAction::RemoveContainer {
                            id: id.to_owned(),
                            force: true,
                        });
                        ui.open_dialog("confirm");
                    }
                });
            }
            DetailTab::Logs => {
                let key = format!("logs:{id}");
                let running = self.active_streams.contains(&key);
                ui.row().w_fill().gap(8).children(|ui| {
                    if running {
                        if ui.button("暂停日志").icon(IconName::Pause).clicked() {
                            self.send(EngineCommand::StopLogs(id.to_owned()));
                            self.active_streams.remove(&key);
                        }
                    } else if ui
                        .button("跟随日志")
                        .icon(IconName::Play)
                        .primary()
                        .clicked()
                    {
                        self.send(EngineCommand::StartLogs(id.to_owned()));
                        self.active_streams.insert(key.clone());
                    }
                    if ui.button("清空").clicked() {
                        self.logs.remove(&key);
                    }
                    ui.badge(format_args!(
                        "{} 行",
                        self.logs.get(&key).map(Vec::len).unwrap_or(0)
                    ));
                });
                let lines = self.logs.get(&key).cloned().unwrap_or_default();
                ui.list(lines.len())
                    .h_fill()
                    .stick_to_end()
                    .show(|ui, index| {
                        ui.text(&lines[index]).mono();
                    });
            }
            DetailTab::Stats => {
                let key = format!("stats:{id}");
                let running = self.active_streams.contains(&key);
                ui.row().gap(8).children(|ui| {
                    if running {
                        if ui.button("停止统计").clicked() {
                            self.send(EngineCommand::StopStats(id.to_owned()));
                            self.active_streams.remove(&key);
                        }
                    } else if ui.button("开始统计").primary().clicked() {
                        self.send(EngineCommand::StartStats(id.to_owned()));
                        self.active_streams.insert(key.clone());
                    }
                });
                if let Some(sample) = self.stats.get(id) {
                    ui.card().children(|ui| {
                        ui.text("CPU").muted();
                        ui.progress((sample.cpu_percent / 100.0).clamp(0.0, 1.0));
                        ui.text(format_args!("{:.2}%", sample.cpu_percent))
                            .font_bold();
                        ui.text("内存").muted();
                        ui.progress(if sample.mem_limit > 0 {
                            (sample.mem_used as f64 / sample.mem_limit as f64).min(1.0)
                        } else {
                            0.0
                        });
                        ui.text(format_args!(
                            "{} / {}",
                            human_bytes(sample.mem_used),
                            human_bytes(sample.mem_limit)
                        ));
                        ui.text(format_args!(
                            "网络 ↓ {}  ↑ {}  · PID {}",
                            human_bytes(sample.rx_bytes),
                            human_bytes(sample.tx_bytes),
                            sample.pids
                        ));
                    });
                } else {
                    ui.text("尚未收到统计数据。").muted();
                }
            }
            DetailTab::Terminal => {
                let key = format!("exec:{id}");
                let running = self.active_streams.contains(&key);
                let command = self
                    .exec_command
                    .entry(id.to_owned())
                    .or_insert_with(|| "/bin/sh".to_owned())
                    .clone();
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text_input(
                        self.exec_command
                            .entry(id.to_owned())
                            .or_insert_with(|| "/bin/sh".to_owned()),
                    )
                    .mono()
                    .w_fill();
                    if running {
                        if ui.button("断开").clicked() {
                            self.send(EngineCommand::StopExec(id.to_owned()));
                            self.active_streams.remove(&key);
                        }
                    } else if ui.button("连接").primary().clicked() {
                        self.send(EngineCommand::StartExec {
                            container: id.to_owned(),
                            command,
                        });
                    }
                });
                let output = self.exec_output.get(id).cloned().unwrap_or_default();
                ui.list(output.len())
                    .h(260)
                    .stick_to_end()
                    .show(|ui, index| {
                        ui.text(&output[index]).mono();
                    });
                let submitted = {
                    let input = self.exec_input.entry(id.to_owned()).or_default();
                    ui.text_input(input)
                        .mono()
                        .placeholder("输入命令，回车发送")
                        .submitted()
                };
                if submitted {
                    let line = self.exec_input.get(id).cloned().unwrap_or_default();
                    if !line.trim().is_empty() {
                        self.send(EngineCommand::SendExec {
                            container: id.to_owned(),
                            line,
                        });
                    }
                    if let Some(input) = self.exec_input.get_mut(id) {
                        input.clear();
                    }
                }
            }
            DetailTab::Inspect => self.json_detail(ui, &format!("container:{id}")),
        }
    }

    fn json_detail(&mut self, ui: &mut Ui<'_>, key: &str) {
        let json = self
            .details
            .get(key)
            .and_then(|value| serde_json::to_string_pretty(value).ok())
            .unwrap_or_else(|| "正在加载详情…".to_owned());
        ui.scroll().w_fill().h_fill().p(8).children(|ui| {
            ui.text(json).mono();
        });
    }

    fn dialogs(&mut self, ui: &mut Ui<'_>) {
        ui.dialog("create-container")
            .title("新建容器")
            .children(|ui| {
                ui.scroll().w_fill().h(480).gap(8).children(|ui| {
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("镜像").w(70);
                        ui.text_input(&mut self.create_container.image)
                            .placeholder("nginx:latest");
                        // Most containers are made from an image that is already here, so the
                        // field offers them; a reference that is not can still be typed.
                        let picker = ui
                            .button("")
                            .icon(IconName::ChevronDown)
                            .icon_only()
                            .ghost()
                            .response();
                        ui.tooltip(&picker, "从本地镜像中选择");
                        ui.popover(&picker).w(360.0).children(|ui| {
                            let tags = self.local_image_tags();
                            if tags.is_empty() {
                                ui.text("还没有本地镜像").muted();
                            } else {
                                // Seven rows: a menu row is the theme's row height plus its
                                // padding, and the list scrolls past them.
                                let rows = (ui.theme().row_height + 4.0) * 7.0;
                                ui.scroll().w_fill().h(rows).children(|ui| {
                                    for tag in &tags {
                                        if ui.menu_item(tag).icon(IconName::Layers).clicked() {
                                            self.create_container.image = tag.clone();
                                        }
                                    }
                                });
                            }
                        });
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("名称").w(70);
                        ui.text_input(&mut self.create_container.name)
                            .placeholder("可选");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("端口").w(70);
                        ui.text_input(&mut self.create_container.ports)
                            .placeholder("8080:80");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("环境变量").w(70);
                        ui.text_input(&mut self.create_container.env)
                            .placeholder("KEY=value，每行一条");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("挂载").w(70);
                        ui.text_input(&mut self.create_container.volumes)
                            .placeholder("/host:/container");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("命令").w(70);
                        ui.text_input(&mut self.create_container.command)
                            .placeholder("可选，例如 /bin/sh -c echo hi");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("入口点").w(70);
                        ui.text_input(&mut self.create_container.entrypoint)
                            .placeholder("可选");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("网络").w(70);
                        ui.text_input(&mut self.create_container.network_mode)
                            .placeholder("bridge / host / none");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("重启").w(70);
                        ui.select(
                            &mut self.create_container.restart_policy,
                            &[
                                (String::new(), "不重启"),
                                ("always".to_owned(), "always"),
                                ("unless-stopped".to_owned(), "unless-stopped"),
                                ("on-failure".to_owned(), "on-failure"),
                            ],
                        );
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("内存 MB").w(70);
                        ui.number_input(&mut self.create_container.memory_mb, 0..=1_048_576);
                        ui.text("留空则不限制").muted();
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("CPU").w(70);
                        ui.number_input(&mut self.create_container.nano_cpus, 0..=8_000_000_000);
                        ui.text("nano CPUs，1 CPU = 1e9").muted();
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("工作目录").w(70);
                        ui.text_input(&mut self.create_container.working_dir)
                            .placeholder("/app");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("用户").w(70);
                        ui.text_input(&mut self.create_container.user)
                            .placeholder("uid:gid");
                    });
                    ui.row().w_fill().gap(8).children(|ui| {
                        ui.text("标签").w(70);
                        ui.text_input(&mut self.create_container.labels)
                            .placeholder("KEY=value，每行一条");
                    });
                    ui.checkbox(&mut self.create_container.privileged, "特权模式");
                    ui.checkbox(&mut self.create_container.tty, "分配 TTY");
                });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    if ui.button("取消").clicked() {
                        ui.close_dialog("create-container");
                    }
                    if ui
                        .button("创建")
                        .primary()
                        .disabled(self.create_container.image.trim().is_empty())
                        .clicked()
                    {
                        self.send(EngineCommand::CreateContainer(
                            self.create_container.clone(),
                        ));
                        self.create_container = ContainerCreateParams {
                            tty: true,
                            ..Default::default()
                        };
                        ui.close_dialog("create-container");
                    }
                });
            });

        ui.dialog("pull-image").title("拉取镜像").children(|ui| {
            ui.text("输入镜像引用，例如 nginx:latest 或 registry.example.com/app:v1")
                .muted();
            ui.text_input(&mut self.pull_reference)
                .placeholder("镜像引用")
                .autofocus();
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button("取消").clicked() {
                    ui.close_dialog("pull-image");
                }
                if ui
                    .button("拉取")
                    .primary()
                    .disabled(self.pull_reference.trim().is_empty())
                    .clicked()
                {
                    self.send(EngineCommand::PullImage(
                        self.pull_reference.trim().to_owned(),
                    ));
                    self.pull_reference.clear();
                    ui.close_dialog("pull-image");
                }
            });
        });

        ui.dialog("tag-image").title("为镜像打标签").children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.text("仓库").w(60);
                ui.text_input(&mut self.tag_repo).placeholder("my/app");
            });
            ui.row().w_fill().gap(8).children(|ui| {
                ui.text("标签").w(60);
                ui.text_input(&mut self.tag_name).placeholder("latest");
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button("取消").clicked() {
                    ui.close_dialog("tag-image");
                }
                if ui
                    .button("确定")
                    .primary()
                    .disabled(self.tag_repo.trim().is_empty())
                    .clicked()
                {
                    if let Some(item) = self.selected_image() {
                        self.send(EngineCommand::ImageAction {
                            id: item.id.clone(),
                            action: ImageAction::Tag {
                                repository: self.tag_repo.trim().to_owned(),
                                tag: self.tag_name.trim().to_owned(),
                            },
                        });
                    }
                    ui.close_dialog("tag-image");
                }
            });
        });

        ui.dialog("create-network")
            .title("新建网络")
            .children(|ui| {
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("名称").w(60);
                    ui.text_input(&mut self.new_network)
                        .placeholder("my-network");
                });
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("驱动").w(60);
                    ui.text_input(&mut self.new_network_driver)
                        .placeholder("bridge");
                });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    if ui.button("取消").clicked() {
                        ui.close_dialog("create-network");
                    }
                    if ui
                        .button("创建")
                        .primary()
                        .disabled(self.new_network.trim().is_empty())
                        .clicked()
                    {
                        self.send(EngineCommand::CreateNetwork {
                            name: self.new_network.trim().to_owned(),
                            driver: self.new_network_driver.trim().to_owned(),
                        });
                        self.new_network.clear();
                        ui.close_dialog("create-network");
                    }
                });
            });

        ui.dialog("connect-network")
            .title("接入容器")
            .children(|ui| {
                ui.text(format_args!(
                    "网络：{}",
                    self.selected_network()
                        .map(|n| n.name.as_str())
                        .unwrap_or("-")
                ))
                .muted();
                ui.text_input(&mut self.connect_container)
                    .placeholder("容器名称或 ID");
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    if ui.button("取消").clicked() {
                        ui.close_dialog("connect-network");
                    }
                    if ui
                        .button("接入")
                        .primary()
                        .disabled(self.connect_container.trim().is_empty())
                        .clicked()
                    {
                        if let Some(network) = self.selected_network() {
                            self.send(EngineCommand::ConnectNetwork {
                                network: network.name.clone(),
                                container: self.connect_container.trim().to_owned(),
                            });
                        }
                        self.connect_container.clear();
                        ui.close_dialog("connect-network");
                    }
                });
            });

        ui.dialog("create-volume")
            .title("新建数据卷")
            .children(|ui| {
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("名称").w(60);
                    ui.text_input(&mut self.new_volume).placeholder("my-volume");
                });
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("驱动").w(60);
                    ui.text_input(&mut self.new_volume_driver)
                        .placeholder("local");
                });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    if ui.button("取消").clicked() {
                        ui.close_dialog("create-volume");
                    }
                    if ui
                        .button("创建")
                        .primary()
                        .disabled(self.new_volume.trim().is_empty())
                        .clicked()
                    {
                        self.send(EngineCommand::CreateVolume {
                            name: self.new_volume.trim().to_owned(),
                            driver: self.new_volume_driver.trim().to_owned(),
                        });
                        self.new_volume.clear();
                        ui.close_dialog("create-volume");
                    }
                });
            });

        ui.dialog("rename-container")
            .title("重命名容器")
            .children(|ui| {
                ui.text_input(&mut self.rename_container)
                    .placeholder("新名称")
                    .autofocus();
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    if ui.button("取消").clicked() {
                        ui.close_dialog("rename-container");
                    }
                    if ui
                        .button("确定")
                        .primary()
                        .disabled(self.rename_container.trim().is_empty())
                        .clicked()
                    {
                        if let DetailTarget::Container(id) = self
                            .detail
                            .clone()
                            .unwrap_or(DetailTarget::Container(String::new()))
                        {
                            if !id.is_empty() {
                                self.send(EngineCommand::ContainerAction {
                                    id,
                                    action: ContainerAction::Rename {
                                        name: self.rename_container.trim().to_owned(),
                                    },
                                });
                            }
                        }
                        ui.close_dialog("rename-container");
                    }
                });
            });

        let confirmed = {
            let title = match &self.confirm {
                Some(ConfirmAction::RemoveContainer { force, .. }) => {
                    if *force {
                        "强制删除容器？"
                    } else {
                        "删除容器？"
                    }
                }
                Some(ConfirmAction::RemoveImage { .. }) => "删除镜像？",
                Some(ConfirmAction::RemoveNetwork(_)) => "删除网络？",
                Some(ConfirmAction::RemoveVolume(_)) => "删除数据卷？",
                Some(ConfirmAction::Prune(_)) => "清理未使用资源？",
                None => "确认操作",
            };
            ui.alert_dialog("confirm", title)
                .description("此操作不可撤销。")
                .confirm("确认")
                .danger()
                .confirmed()
        };
        if confirmed {
            if let Some(action) = self.confirm.take() {
                let command = match action {
                    ConfirmAction::RemoveContainer { id, force } => {
                        EngineCommand::ContainerAction {
                            id,
                            action: ContainerAction::Remove { force },
                        }
                    }
                    ConfirmAction::RemoveImage { id, force } => EngineCommand::ImageAction {
                        id,
                        action: ImageAction::Remove { force },
                    },
                    ConfirmAction::RemoveNetwork(name) => EngineCommand::RemoveNetwork(name),
                    ConfirmAction::RemoveVolume(name) => EngineCommand::RemoveVolume(name),
                    ConfirmAction::Prune(target) => EngineCommand::Prune(target),
                };
                self.send(command);
            }
        }
    }
}

impl App for CubicApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.ensure_engine(ui);
        if let Some(key) = self.dialog_request.take() {
            ui.open_dialog(key);
        }
        if self.page != self.page_drawn {
            self.page_drawn = self.page;
            self.search.clear();
        }
        self.drain_events();
        self.maybe_auto_refresh();
        self.remember_window_size(ui);

        // Docker's blue, so the whole interface reads as one product.
        let theme = ui.theme();
        let accent = Color::hex(if theme.is_dark() {
            ACCENT_DARK
        } else {
            ACCENT_LIGHT
        });
        ui.set_theme(theme.with_accent(accent));

        ui.menu_bar().children(|ui| {
            ui.menu("操作").children(|ui| {
                if ui.menu_item("刷新全部").clicked() {
                    self.refresh();
                }
                if ui.menu_item("拉取镜像").clicked() {
                    ui.open_dialog("pull-image");
                }
                if ui.menu_item("新建容器").clicked() {
                    self.send(EngineCommand::RefreshImages);
                    ui.open_dialog("create-container");
                }
            });
            ui.menu("清理").children(|ui| {
                if ui.menu_item("清理无用资源").clicked() {
                    self.confirm = Some(ConfirmAction::Prune(PruneTarget::All));
                    ui.open_dialog("confirm");
                }
            });
        });

        ui.row().fill().children(|ui| {
            self.sidebar(ui);
            ui.column().w_fill().h_fill().children(|ui| {
                if Self::lists(self.page) {
                    self.list_bar(ui);
                    ui.separator();
                }
                ui.column().w_fill().h_fill().children(|ui| {
                    match self.page {
                        Page::Overview => ui
                            .scroll()
                            .w_fill()
                            .h_fill()
                            .children(|ui| self.overview_page(ui)),
                        Page::Containers => self.containers_page(ui),
                        Page::Images => self.images_page(ui),
                        Page::Networks => self.networks_page(ui),
                        Page::Volumes => self.volumes_page(ui),
                        Page::Compose => self.compose_page(ui),
                        Page::Build => self.build_page(ui),
                        Page::Events => self.events_page(ui),
                        Page::Settings => ui
                            .scroll()
                            .w_fill()
                            .h_fill()
                            .children(|ui| self.settings_page(ui)),
                    };
                });
                self.status_bar(ui);
            });
        });

        if self.detail_open_requested {
            self.detail_open_requested = false;
            ui.open_dialog("detail");
        }
        self.detail_sheet(ui);
        self.dialogs(ui);
    }
}

/// The handful of resources [`CubicApp::sample`] draws: plausible ones, no daemon behind them.
struct Sample;

impl Sample {
    fn container(
        id: &str,
        name: &str,
        image: &str,
        state: &str,
        status: &str,
        created: i64,
        ports: &str,
    ) -> ContainerInfo {
        ContainerInfo {
            id: id.to_owned(),
            name: name.to_owned(),
            image: image.to_owned(),
            state: state.to_owned(),
            status: status.to_owned(),
            created,
            ports: ports.to_owned(),
            size: "0B".to_owned(),
        }
    }

    fn image(id: &str, tags: &str, megabytes: u64, created: i64, containers: i64) -> ImageInfo {
        ImageInfo {
            id: id.to_owned(),
            tags: tags.to_owned(),
            created,
            size: megabytes * 1_000_000,
            containers,
        }
    }

    fn network(
        id: &str,
        name: &str,
        driver: &str,
        scope: &str,
        subnet: &str,
        containers: usize,
    ) -> NetworkInfo {
        NetworkInfo {
            id: id.to_owned(),
            name: name.to_owned(),
            driver: driver.to_owned(),
            scope: scope.to_owned(),
            subnet: subnet.to_owned(),
            containers,
        }
    }

    fn volume(name: &str) -> VolumeInfo {
        VolumeInfo {
            name: name.to_owned(),
            driver: "local".to_owned(),
            mountpoint: format!("/var/lib/docker/volumes/{name}/_data"),
            created: "2026-11-02T09:14:00Z".to_owned(),
            scope: "local".to_owned(),
        }
    }

    fn compose(name: &str, status: &str, config: &str, dir: &str) -> ComposeProject {
        ComposeProject {
            name: name.to_owned(),
            status: status.to_owned(),
            config_files: config.to_owned(),
            working_dir: dir.to_owned(),
        }
    }
}
