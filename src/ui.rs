//! CPUI user interface for cubic.

use crate::config::{AppConfig, ThemeMode, clamp_window_size};
use crate::engine::EngineHandle;
use crate::i18n::{self, Language, tr};
use crate::models::*;
use crate::system_theme::SystemTheme;
use crate::tf;
use cpui::{
    App, Appearance, Bitmap, Color, FileDialog, Font, FontWeight, IconName, Key, Sizing, TableRow,
    Theme, Tone, Ui,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::sync::{OnceLock, mpsc::Receiver};
use std::time::{Duration, Instant};

/// The room a table keeps inside its frame and between two columns.
const COLUMN_GAP: f32 = 12.0;
const ACTION_COLUMN_WIDTH: f32 = 48.0;
/// The margin of a page around its content.
const PAGE_PADDING: f32 = 20.0;
/// The shell the system terminal runs in a container; the pane has no shell field any more.
const TERMINAL_SHELL: &str = "/bin/sh";
/// The logo of the sidebar, decoded once.
static LOGO: OnceLock<Option<Bitmap>> = OnceLock::new();

/// The font used for the value of a read-only row.
#[derive(Clone, Copy)]
enum InfoValue {
    Text,
    Mono,
}

#[derive(Clone, Copy)]
enum CellText {
    Medium,
    Muted,
    Mono,
    SmallMono,
    Number,
}

impl CellText {
    fn show(self, row: &mut TableRow<'_, '_>, value: impl Display) {
        self.show_value(row, value, None);
    }

    fn show_value(self, row: &mut TableRow<'_, '_>, value: impl Display, full: Option<&str>) {
        self.show_value_state(row, value, full, false);
    }

    /// Like [`Self::show_value`], with a spinner and "删除中" badge while the row is being
    /// removed.
    fn show_removal(
        self,
        row: &mut TableRow<'_, '_>,
        value: impl Display,
        full: Option<&str>,
        removing: bool,
    ) {
        self.show_value_state(row, value, full, removing);
    }

    fn show_value_state(
        self,
        row: &mut TableRow<'_, '_>,
        value: impl Display,
        full: Option<&str>,
        removing: bool,
    ) {
        static TARGET: OnceLock<Bitmap> = OnceLock::new();
        let value = value.to_string();
        row.cell(|ui| {
            let theme = ui.theme();
            let bitmap = TARGET.get_or_init(|| Bitmap::from_rgba(1, 1, vec![0; 4]).unwrap());
            // Decorations can show a tooltip without taking clicks or hover styling from the row.
            ui.stack()
                .w(Sizing::Percent(1.0))
                .h_fill()
                .items_center()
                .overflow_hidden()
                .children(|ui| {
                    let size = if matches!(self, Self::SmallMono) {
                        theme.font_size_sm
                    } else {
                        theme.font_size
                    };
                    let mut font = match self {
                        Self::Mono | Self::SmallMono => Font::mono(size),
                        Self::Medium => Font::ui(size).weight(FontWeight::MEDIUM),
                        _ => Font::ui(size),
                    };
                    font.tabular_nums = matches!(self, Self::Number);
                    let content = |ui: &mut Ui<'_>, width: Sizing| {
                        ui.text(&value)
                            .font(font.kind)
                            .font_weight(font.weight)
                            .tabular_nums(font.tabular_nums)
                            .when(matches!(self, Self::SmallMono), |text| text.text_sm())
                            .when(
                                matches!(self, Self::Muted | Self::Mono | Self::SmallMono),
                                |text| text.muted(),
                            )
                            .when(matches!(self, Self::Number), |text| {
                                text.text_align(cpui::Align::End)
                            })
                            .truncate()
                            .w(width);
                    };
                    if removing {
                        ui.row().w_fill().items_center().gap(6).children(|ui| {
                            content(ui, Sizing::FILL);
                            ui.spinner().size(12);
                            ui.badge(tr("删除中")).tone(Tone::Danger);
                        });
                    } else {
                        content(ui, Sizing::Percent(1.0));
                    }
                    let target = ui
                        .image(bitmap)
                        .size(Sizing::Percent(1.0), Sizing::Percent(1.0))
                        .response();
                    if target.hovered() {
                        let width = target.rect().w;
                        if let Some(full) = full.filter(|full| *full != value) {
                            ui.tooltip(&target, full);
                        } else if ui.font_system().measure(font, &value) > width {
                            ui.tooltip(&target, &value);
                        }
                    }
                });
        });
    }
}

fn logo() -> Option<&'static Bitmap> {
    LOGO.get_or_init(|| Bitmap::from_png(include_bytes!("../icons/128x128.png")).ok())
        .as_ref()
}

/// How long the window size has to hold still before it is written to the settings file.
const SIZE_SETTLE: Duration = Duration::from_millis(600);

/// How long a resource command may stay unanswered before its row stops calling itself busy.
const ACTION_TIMEOUT: Duration = Duration::from_secs(90);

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

enum ContainerRowAction {
    Action(ContainerAction),
    Detail(DetailTab),
    OpenTerminal,
    Remove { force: bool },
}

#[derive(Debug, Clone)]
enum ConfirmAction {
    RemoveContainer {
        id: String,
        force: bool,
    },
    RemoveImage {
        id: String,
        force: bool,
    },
    RemoveImageWithContainers {
        id: String,
        force: bool,
        containers: Vec<ContainerInfo>,
    },
    RemoveNetwork(String),
    RemoveVolume(String),
    Prune(PruneTarget),
}

enum ResourceRowAction {
    Detail(DetailTarget),
    Confirm(ConfirmAction),
    TagImage(String),
    ConnectNetwork(String),
}

/// Identifies a row in one of the resource tables whose removal is in flight.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum RemovalKey {
    Image(String),
    Network(String),
    Volume(String),
}

pub struct CubicApp {
    config: AppConfig,
    /// The desktop's light/dark setting, used when the theme radio says 自动.
    system_theme: SystemTheme,
    applied_appearance: Option<Appearance>,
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

    selected_container: Option<String>,
    selected_image: Option<String>,
    selected_network: Option<String>,
    selected_volume: Option<String>,
    selected_compose: Option<usize>,
    /// The column widths the user dragged each table to, one entry per column and negative
    /// where untouched; kept here so a width survives a visit to another page, as
    /// `Table::column_widths` asks the caller to do. A restart puts every table back to its
    /// declared widths.
    container_widths: Vec<f32>,
    image_widths: Vec<f32>,
    network_widths: Vec<f32>,
    volume_widths: Vec<f32>,
    compose_widths: Vec<f32>,

    detail: Option<DetailTarget>,
    detail_open_requested: bool,
    detail_tab: DetailTab,
    details: HashMap<String, Value>,
    logs: HashMap<String, Vec<String>>,
    stats: HashMap<String, StatsSample>,
    /// Why a terminal could not be opened, by container id, drawn in the pane it belongs to.
    terminal_error: HashMap<String, String>,
    active_streams: HashSet<String>,
    /// The commands in flight, by container id, with when they were sent. The row shows the step
    /// and the row menu disables conflicting actions; the timestamp bounds the wait.
    pending_actions: HashMap<String, (ContainerAction, Instant)>,
    /// Removals in flight in the image, network and volume tables, with when they were sent.
    pending_removals: HashMap<RemovalKey, Instant>,

    daemon_events: Vec<String>,
    confirm: Option<ConfirmAction>,
    create_container: ContainerCreateParams,
    pull_reference: String,
    new_network: String,
    new_network_driver: String,
    new_volume: String,
    new_volume_driver: String,
    tag_image_id: Option<String>,
    tag_repo: String,
    tag_name: String,
    connect_network_id: Option<String>,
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
            system_theme: SystemTheme::default(),
            applied_appearance: None,
            engine: None,
            events: None,
            page: Page::Overview,
            search: String::new(),
            show_all: true,
            status: tr("正在连接 Docker…").to_owned(),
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
            container_widths: Vec::new(),
            image_widths: Vec::new(),
            network_widths: Vec::new(),
            volume_widths: Vec::new(),
            compose_widths: Vec::new(),
            detail: None,
            detail_open_requested: false,
            detail_tab: DetailTab::Info,
            details: HashMap::new(),
            logs: HashMap::new(),
            stats: HashMap::new(),
            terminal_error: HashMap::new(),
            active_streams: HashSet::new(),
            pending_actions: HashMap::new(),
            pending_removals: HashMap::new(),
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
            tag_image_id: None,
            tag_repo: String::new(),
            tag_name: "latest".to_owned(),
            connect_network_id: None,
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
    /// Uses the desktop appearance already read before the window was created.
    pub fn with_system_theme(system_theme: SystemTheme) -> Self {
        Self {
            system_theme,
            ..Self::default()
        }
    }

    fn apply_appearance(&mut self, ui: &mut Ui<'_>) {
        let appearance = match self.config.theme {
            ThemeMode::Auto => self.system_theme.appearance().unwrap_or(Appearance::System),
            theme => theme.appearance(),
        };
        if self.applied_appearance != Some(appearance) {
            ui.set_appearance(appearance);
            self.applied_appearance = Some(appearance);
        }
    }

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

    /// Opens the detail sheet of the `index`th container on `tab` — `info`, `logs`, `stats`,
    /// `terminal` or `inspect` — as the buttons over the list do. The offscreen renderer has no
    /// pointer to click with.
    pub fn show_container_detail(&mut self, index: usize, tab: &str) {
        let Some(item) = self.containers.get(index) else {
            return;
        };
        let id = item.id.clone();
        self.detail_tab = match tab {
            "logs" => DetailTab::Logs,
            "stats" => DetailTab::Stats,
            "terminal" => DetailTab::Terminal,
            "inspect" => DetailTab::Inspect,
            _ => DetailTab::Info,
        };
        self.detail = Some(DetailTarget::Container(id.clone()));
        self.detail_open_requested = true;
        self.send(EngineCommand::InspectContainer(id));
    }

    /// The app holding a handful of sample resources, for drawing a page without a daemon
    /// behind it — a screenshot, say. It never opens a session, so the pages keep what they
    /// were given instead of filling in from the engine.
    pub fn sample() -> Self {
        // The status below is translated, so load the saved language before formatting anything.
        let base = Self::default();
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
        let shared_base = id(0xd2);
        let mut images = vec![
            Sample::image(
                &id(0x07),
                "nginx:1.27-alpine, nginx:alpine",
                192,
                ago(43_200),
                1,
                None,
            ),
            Sample::image(
                &id(0x88),
                "ghcr.io/acme/orders-api:2.4.1",
                228,
                ago(600),
                1,
                Some(&shared_base),
            ),
            Sample::image(
                &id(0x3e),
                "ghcr.io/acme/orders-worker:2.4.1",
                196,
                ago(600),
                1,
                Some(&shared_base),
            ),
            Sample::image(&id(0x91), "postgres:16-alpine", 246, ago(20_160), 1, None),
            Sample::image(
                &id(0x4f),
                "grafana/grafana:11.2.0",
                402,
                ago(28_800),
                1,
                None,
            ),
            Sample::image(
                &id(0xc6),
                "prom/prometheus:v2.54.1",
                286,
                ago(40_320),
                1,
                None,
            ),
            Sample::image(&id(0x15), "python:3.12-slim", 124, ago(14_400), 0, None),
            Sample::image(&id(0x6b), "alpine:3.20", 8, ago(57_600), 0, None),
            Sample::image(&shared_base, "<none>", 64, ago(120), 0, None),
        ];
        link_image_children(&mut images);

        Self {
            sample: true,
            status: tr("已连接 Docker Engine").to_owned(),
            overview: Overview {
                version: "27.4.1".to_owned(),
                api_version: "1.47".to_owned(),
                os: "linux".to_owned(),
                kernel: "6.8.0-45-generic".to_owned(),
                storage_driver: "overlay2".to_owned(),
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
            images,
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
            ..base
        }
    }

    fn save_config(&mut self) {
        if let Err(error) = self.config.save() {
            self.status = tf!("保存设置失败：{error}", error = error);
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
                if !subtitle.is_empty() {
                    ui.text(subtitle).text_sm().muted();
                }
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
            "running" => (tr("运行中"), Tone::Success),
            "paused" => (tr("已暂停"), Tone::Warning),
            "restarting" => (tr("重启中"), Tone::Accent),
            "removing" => (tr("删除中"), Tone::Danger),
            "created" => (tr("已创建"), Tone::Accent),
            "dead" => (tr("已失效"), Tone::Danger),
            "exited" => (tr("已停止"), Tone::Neutral),
            "" => ("-", Tone::Neutral),
            other => (other, Tone::Neutral),
        };
        ui.badge(label).tone(tone);
    }

    /// Whether Docker's `state` is a step on the way to another, when a container has no settled
    /// state for a command to act on.
    fn transitioning(state: &str) -> bool {
        matches!(
            state,
            "starting" | "stopping" | "restarting" | "pausing" | "unpausing" | "removing"
        )
    }

    /// The state column: the step the container is in while a command runs, the daemon's state
    /// otherwise. The spinner keeps the row redrawing, so the column follows the daemon.
    fn state_cell(ui: &mut Ui<'_>, state: &str, pending: Option<&ContainerAction>) {
        let Some(action) = pending else {
            Self::state_badge(ui, state);
            return;
        };
        ui.row().gap(6).children(|ui| {
            ui.spinner().size(12);
            let tone = if matches!(action, ContainerAction::Remove { .. }) {
                Tone::Danger
            } else {
                Tone::Accent
            };
            ui.badge(action.progress_label()).tone(tone);
        });
    }

    /// Remembers that `action` is on its way to `id`, so the row shows the step and the bar waits.
    fn begin_action(&mut self, id: &str, action: ContainerAction) {
        self.pending_actions
            .insert(id.to_owned(), (action, Instant::now()));
    }

    /// Remembers that the resource behind `key` is being removed, so its row shows the step and
    /// the row menu disables conflicting actions.
    fn begin_removal(&mut self, key: RemovalKey) {
        self.pending_removals.insert(key, Instant::now());
    }

    fn refresh(&self) {
        self.send(EngineCommand::RefreshAll);
        self.send(EngineCommand::ComposeList);
    }

    fn drain_events(&mut self) {
        let Some(receiver) = self.events.take() else {
            return;
        };
        for event in receiver.try_iter() {
            match event {
                EngineEvent::Status(text) => self.status = text,
                EngineEvent::Error(text) => self.status = tf!("错误：{text}", text = text),
                EngineEvent::Overview(value) => self.overview = value,
                EngineEvent::Containers(items) => {
                    self.containers = items;
                    if self
                        .selected_container
                        .as_ref()
                        .is_some_and(|id| !self.containers.iter().any(|item| &item.id == id))
                    {
                        self.selected_container = None;
                    }
                }
                EngineEvent::Images(items) => {
                    self.images = items;
                    if self
                        .selected_image
                        .as_ref()
                        .is_some_and(|id| !self.images.iter().any(|item| &item.id == id))
                    {
                        self.selected_image = None;
                    }
                }
                EngineEvent::Networks(items) => {
                    self.networks = items;
                    if self
                        .selected_network
                        .as_ref()
                        .is_some_and(|id| !self.networks.iter().any(|item| &item.id == id))
                    {
                        self.selected_network = None;
                    }
                }
                EngineEvent::Volumes(items) => {
                    self.volumes = items;
                    if self
                        .selected_volume
                        .as_ref()
                        .is_some_and(|name| !self.volumes.iter().any(|item| &item.name == name))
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
                EngineEvent::OpenTerminalFailed { container, message } => {
                    self.terminal_error.insert(container, message);
                }
                EngineEvent::ContainerActionDone { id, .. } => {
                    // Whatever the outcome, the row stops calling itself busy. The failure, if
                    // any, is already on the status bar from the error event before this one.
                    self.pending_actions.remove(&id);
                }
                EngineEvent::ImageActionDone { id, action, .. } => {
                    if matches!(
                        action,
                        ImageAction::Remove { .. } | ImageAction::RemoveWithContainers { .. }
                    ) {
                        self.pending_removals.remove(&RemovalKey::Image(id));
                    }
                }
                EngineEvent::ImageInUse {
                    id,
                    force,
                    containers,
                } => {
                    self.confirm = Some(ConfirmAction::RemoveImageWithContainers {
                        id,
                        force,
                        containers,
                    });
                    self.dialog_request = Some("confirm".to_owned());
                }
                EngineEvent::NetworkActionDone { id, .. } => {
                    self.pending_removals.remove(&RemovalKey::Network(id));
                }
                EngineEvent::VolumeActionDone { name, .. } => {
                    self.pending_removals.remove(&RemovalKey::Volume(name));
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
                        tf!("{title} 完成", title = title)
                    } else {
                        tf!("{title} 失败，请查看输出", title = title)
                    };
                }
                EngineEvent::StreamClosed(key) => {
                    self.active_streams.remove(&key);
                }
            }
        }
        self.events = Some(receiver);
    }

    /// Asks the daemon for the lists again, after a daemon event or on a beat while a command is
    /// in flight.
    fn maybe_auto_refresh(&mut self, ui: &mut Ui<'_>) {
        // A command that never answers stops spinning the row; Docker's slowest one — a stop
        // that waits out its grace period — is far below this.
        self.pending_actions
            .retain(|_, (_, since)| since.elapsed() < ACTION_TIMEOUT);
        self.pending_removals
            .retain(|_, since| since.elapsed() < ACTION_TIMEOUT);
        // While a command runs the resource is on its way to another state, and the list has to
        // be asked more often than after a daemon event for the state columns to follow it.
        let polling = !self.pending_actions.is_empty() || !self.pending_removals.is_empty();
        let interval = if polling {
            Duration::from_millis(600)
        } else {
            Duration::from_secs(2)
        };
        if !self.refresh_pending && !polling {
            return;
        }
        let elapsed = self.last_auto_refresh.elapsed();
        if elapsed < interval {
            if polling {
                ui.request_repaint_after(interval - elapsed);
            }
            return;
        }
        self.refresh_pending = false;
        self.last_auto_refresh = Instant::now();
        self.send(EngineCommand::RefreshContainers);
        match self.page {
            Page::Images => self.send(EngineCommand::RefreshImages),
            Page::Networks => self.send(EngineCommand::RefreshNetworks),
            Page::Volumes => self.send(EngineCommand::RefreshVolumes),
            _ => {}
        }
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
                    || item
                        .parent
                        .as_ref()
                        .is_some_and(|parent| parent.contains(&query))
                    || item.children.iter().any(|child| child.contains(&query))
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

    /// What the filter over `page` looks through, named as the page names it.
    fn filter_hint(page: Page) -> &'static str {
        match page {
            Page::Containers => tr("搜索容器：名称 / 镜像 / ID"),
            Page::Images => tr("搜索镜像：标签 / ID"),
            Page::Networks => tr("搜索网络：名称 / 驱动"),
            Page::Volumes => tr("搜索数据卷：名称"),
            _ => "",
        }
    }

    /// The shared surface for controls belonging to a resource table.
    fn table_toolbar(ui: &mut Ui<'_>, controls: impl FnOnce(&mut Ui<'_>)) {
        let background = ui.theme().muted;
        ui.column()
            .w_fill()
            .px(10)
            .py(8)
            .gap(8)
            .bg(background)
            .rounded(8)
            .children(controls)
    }

    /// Keep refresh beside the filter, even when there is a query to clear.
    fn list_filter(&mut self, ui: &mut Ui<'_>) {
        if ui
            .text_input(&mut self.search)
            .placeholder(Self::filter_hint(self.page))
            .clearable()
            .w(220)
            .changed()
        {
            // The page title has already drawn its result count for this frame.
            ui.waker().wake();
        }
        if ui
            .button(tr("刷新"))
            .icon(IconName::Refresh)
            .outline()
            .clicked()
        {
            self.refresh_page();
        }
    }

    fn table_toolbar_with_actions(
        &mut self,
        ui: &mut Ui<'_>,
        actions: impl FnOnce(&mut Self, &mut Ui<'_>),
    ) {
        Self::table_toolbar(ui, |ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                self.list_filter(ui);
                ui.spacer();
                actions(self, ui);
            });
        });
    }

    /// Refreshes what the open page shows, rather than the whole engine: the button sits over
    /// one list, and should do what that list needs.
    fn refresh_page(&self) {
        match self.page {
            Page::Containers => self.send(EngineCommand::RefreshContainers),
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
        // pointer nor on the current page. The rows use the strong border colour instead.
        let rows = Theme {
            muted: theme.border_strong,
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
                    ui.sidebar_label(tr("引擎"));
                    ui.sidebar_item(&mut self.page, Page::Overview, tr("概览"))
                        .icon(IconName::Info);
                    ui.sidebar_label(tr("资源"));
                    ui.sidebar_item(&mut self.page, Page::Containers, tr("容器"))
                        .icon(IconName::Containers)
                        .badge(self.containers.len());
                    ui.sidebar_item(&mut self.page, Page::Images, tr("镜像"))
                        .icon(IconName::Layers)
                        .badge(self.images.len());
                    ui.sidebar_item(&mut self.page, Page::Networks, tr("网络"))
                        .icon(IconName::Globe)
                        .badge(self.networks.len());
                    ui.sidebar_item(&mut self.page, Page::Volumes, tr("数据卷"))
                        .icon(IconName::Database)
                        .badge(self.volumes.len());
                    ui.sidebar_item(&mut self.page, Page::Compose, "Compose")
                        .icon(IconName::Package)
                        .badge(self.compose_projects.len());
                    ui.sidebar_item(&mut self.page, Page::Build, tr("构建镜像"))
                        .icon(IconName::Code);
                    ui.sidebar_label(tr("诊断"));
                    ui.sidebar_item(&mut self.page, Page::Events, tr("事件"))
                        .icon(IconName::Clock);
                    ui.spacer();
                });
                // Settings stays put at the foot of the sidebar, whatever the window height.
                ui.separator();
                ui.column().w_fill().p(10).children(|ui| {
                    ui.sidebar_item(&mut self.page, Page::Settings, tr("设置"))
                        .icon(IconName::Settings);
                });
            });
        });
    }

    /// Draws read-only label/value pairs with a single left-aligned label column.
    ///
    /// `ui.form()` right-aligns its labels around the controls they name; with plain values that
    /// leaves a ragged left edge, so these rows keep their own column instead. The floor of five
    /// characters matches the other read-only lists; longer translations simply widen the column.
    fn info_rows(ui: &mut Ui<'_>, rows: &[(&str, &str)], value: InfoValue) {
        let theme = ui.theme();
        let label_width = rows
            .iter()
            .map(|(key, _)| ui.font_system().measure(Font::ui(theme.font_size), key))
            .fold(theme.font_size * 5.0, f32::max);
        ui.column().w_fill().gap(COLUMN_GAP).children(|ui| {
            for (key, text) in rows {
                ui.row()
                    .w_fill()
                    .items_start()
                    .gap(COLUMN_GAP)
                    .children(|ui| {
                        ui.column().w(label_width).children(|ui| {
                            ui.text(*key);
                        });
                        // A nested row gives the text the width left by the label, so a long ID
                        // wraps inside the card instead of running past its edge.
                        ui.row().w_fill().overflow_hidden().children(|ui| {
                            ui.text(*text)
                                .w(Sizing::Percent(1.0))
                                .when(matches!(value, InfoValue::Mono), |text| text.mono());
                        });
                    });
            }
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
                let connected = !self.status.starts_with(tr("错误"));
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

    /// Counts the containers into the overview's three state cards. These come from the same list
    /// the containers page draws rather than the daemon's `info` counters, which can go stale
    /// after a container exits.
    fn container_counts(containers: &[ContainerInfo]) -> (usize, usize, usize) {
        let mut running = 0;
        let mut paused = 0;
        let mut stopped = 0;
        for container in containers {
            match container.state.as_str() {
                "running" | "restarting" => running += 1,
                "paused" => paused += 1,
                _ => stopped += 1,
            }
        }
        (running, paused, stopped)
    }

    fn overview_page(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let containers = self.containers.len();
        let (running, paused, stopped) = Self::container_counts(&self.containers);
        ui.column().w_fill().p(PAGE_PADDING).gap(16).children(|ui| {
            self.page_header(ui, tr("Docker 概览"), "", |app, ui| {
                if ui
                    .button(tr("立即刷新"))
                    .icon(IconName::Refresh)
                    .outline()
                    .clicked()
                {
                    app.refresh();
                }
                if ui
                    .button(tr("清理无用资源"))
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
                    tr("容器"),
                    containers,
                    IconName::Containers,
                    theme.accent,
                );
                Self::stat_card(ui, tr("运行中"), running, IconName::Play, theme.success);
                Self::stat_card(ui, tr("已暂停"), paused, IconName::Pause, theme.warning);
                Self::stat_card(
                    ui,
                    tr("已停止"),
                    stopped,
                    IconName::Stop,
                    theme.muted_foreground,
                );
                Self::stat_card(
                    ui,
                    tr("镜像"),
                    self.overview.images,
                    IconName::Layers,
                    theme.accent,
                );
                Self::stat_card(
                    ui,
                    tr("网络"),
                    self.overview.networks,
                    IconName::Globe,
                    theme.accent,
                );
                Self::stat_card(
                    ui,
                    tr("数据卷"),
                    self.overview.volumes,
                    IconName::Database,
                    theme.accent,
                );
                Self::stat_card(
                    ui,
                    "Compose",
                    self.compose_projects.len(),
                    IconName::Package,
                    theme.accent,
                );
            });

            ui.heading(tr("引擎信息"));
            ui.card().children(|ui| {
                Self::info_rows(
                    ui,
                    &[
                        (tr("版本"), self.overview.version.as_str()),
                        ("API", self.overview.api_version.as_str()),
                        (tr("操作系统"), self.overview.os.as_str()),
                        (tr("内核"), self.overview.kernel.as_str()),
                        (tr("存储驱动"), self.overview.storage_driver.as_str()),
                    ],
                    InfoValue::Mono,
                );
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

    /// Whether one of the app's modal surfaces is open, so a page shortcut stays quiet.
    fn any_dialog_open(ui: &Ui<'_>) -> bool {
        [
            "create-container",
            "pull-image",
            "tag-image",
            "create-network",
            "connect-network",
            "create-volume",
            "rename-container",
            "confirm",
            "detail",
        ]
        .iter()
        .any(|key| ui.is_dialog_open(*key))
    }

    /// An image as a person reads it in a relation: its tags and short id, or `<none>` and the id
    /// when it is a dangling intermediate layer.
    fn image_label(images: &[ImageInfo], id: &str) -> String {
        let id = short_id(id);
        let tags = images
            .iter()
            .find(|image| short_id(&image.id) == id)
            .map(|image| image.tags.as_str())
            .filter(|tags| !tags.is_empty() && *tags != "<none>");
        match tags {
            Some(tags) => format!("{tags} ({id})"),
            None => format!("<none> ({id})"),
        }
    }

    /// Draws a vertical list of clickable related images and returns the id of the one clicked.
    ///
    /// Long labels are shortened with an ellipsis so they stay inside the dialog or detail card;
    /// the tooltip has the full tag list.
    fn image_link_list(ui: &mut Ui<'_>, items: &[(String, String)]) -> Option<String> {
        let theme = ui.theme();
        let mut clicked = None;
        ui.column().w_fill().gap(2).children(|ui| {
            for (id, label) in items {
                ui.row()
                    .w_fill()
                    .items_center()
                    .gap(theme.spacing * 0.5)
                    .children(|ui| {
                        ui.icon(IconName::ArrowRight)
                            .size(theme.font_size_sm + 2.0)
                            .text_color(theme.accent);
                        if let Some(key) = ui
                            .rich_text(|t| {
                                t.link(label.as_str(), id.as_str());
                            })
                            .text_sm()
                            .truncate()
                            .w_fill()
                            .tooltip(label.as_str())
                            .clicked_key()
                        {
                            clicked = Some(key.to_owned());
                        }
                    });
            }
        });
        clicked
    }

    /// Selects an image row in the list, dropping a search filter that would hide it.
    fn select_image(&mut self, id: &str) {
        let short = short_id(id);
        let Some(target) = self
            .images
            .iter()
            .find(|image| short_id(&image.id) == short)
            .map(|image| image.id.clone())
        else {
            return;
        };
        if !self.search.trim().is_empty()
            && !self
                .visible_images()
                .iter()
                .any(|&index| self.images[index].id == target)
        {
            self.search.clear();
        }
        self.selected_image = Some(target);
    }

    /// The references of the images that are here: every tag of every image, never a dangling
    /// image, which has no reference to name it by.
    fn local_image_tags(&self) -> Vec<String> {
        self.images
            .iter()
            .flat_map(|image| image.tag_list())
            .map(str::to_owned)
            .collect()
    }

    /// The height of a table row: the theme's, a little airier.
    fn table_row_height(ui: &Ui<'_>) -> f32 {
        ui.theme().row_height + 6.0
    }

    fn row_menu(row: &mut TableRow<'_, '_>, key: &str, mut content: impl FnMut(&mut Ui<'_>)) {
        row.cell(|ui| {
            ui.key(key, |ui| {
                let trigger = ui
                    .button(tr("行操作"))
                    .icon(IconName::More)
                    .icon_only()
                    .ghost()
                    .tooltip(tr("行操作"))
                    .response();
                ui.dropdown_menu(&trigger)
                    .align(cpui::Align::End)
                    .children(&mut content);
                // The button itself owns the hit when right-clicked, not the table row.
                ui.context_menu(&trigger).children(content);
            });
        });
    }

    fn row_context_menu<T>(
        ui: &mut Ui<'_>,
        table: cpui::TableResponse,
        visible: &[usize],
        rows: &[T],
        key: impl Fn(&T) -> &str,
        mut content: impl FnMut(&mut Ui<'_>, &T),
    ) {
        let response = table.response();
        let target = ui.local_mut(
            (response.id(), "row context"),
            || None,
            |target| {
                if response.secondary_clicked() {
                    *target = table
                        .hovered()
                        .and_then(|index| visible.get(index))
                        .map(|&index| key(&rows[index]).to_owned());
                }
                target.clone()
            },
        );
        // Keep the original resource when the pointer moves into the menu or the list refreshes.
        if let Some(target) = target {
            ui.context_menu(&response).children(|ui| {
                if let Some(item) = visible
                    .iter()
                    .map(|&index| &rows[index])
                    .find(|item| key(item) == target)
                {
                    content(ui, item);
                } else {
                    ui.menu_item(tr("资源已不在列表中")).disabled(true);
                }
            });
        }
    }

    fn containers_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_containers();
        let mut selected = visible.iter().position(|&index| {
            Some(&self.containers[index].id) == self.selected_container.as_ref()
        });
        let rows = self.containers.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = tf!(
                    "显示 {p0} / {p1} 个容器",
                    p0 = visible.len(),
                    p1 = rows.len()
                );
                self.page_header(ui, tr("容器"), &subtitle, |_, _| {});

                Self::table_toolbar(ui, |ui| {
                    ui.row().w_fill().gap(8).children(|ui| {
                        self.list_filter(ui);
                        ui.spacer();
                        if ui.checkbox(&mut self.show_all, tr("显示全部")).changed() {
                            self.refresh_page();
                        }
                        if ui
                            .button(tr("新建"))
                            .icon(IconName::Plus)
                            .primary()
                            .clicked()
                        {
                            self.send(EngineCommand::RefreshImages);
                            ui.open_dialog("create-container");
                        }
                    });
                });

                if visible.is_empty() {
                    ui.empty(tr("没有容器"))
                        .icon(IconName::Containers)
                        .description(if rows.is_empty() {
                            tr("还没有容器。点工具栏的「新建」创建一个。")
                        } else {
                            tr("没有匹配当前筛选条件的容器。")
                        });
                } else {
                    let image = Self::stretch_width(
                        ui,
                        &[136.0, 76.0, 90.0, 66.0, 88.0, ACTION_COLUMN_WIDTH],
                        120.0,
                    );
                    let row_height = Self::table_row_height(ui);
                    let columns = [
                        cpui::TableColumn::new(tr("名称")).w(136).resizable(),
                        cpui::TableColumn::new(tr("镜像")).w(image).resizable(),
                        cpui::TableColumn::new(tr("状态")).w(76).resizable(),
                        cpui::TableColumn::new(tr("端口")).w(90).resizable(),
                        cpui::TableColumn::new(tr("创建")).w(66).resizable(),
                        cpui::TableColumn::new("ID").w(88).resizable(),
                        cpui::TableColumn::new(tr("操作"))
                            .w(ACTION_COLUMN_WIDTH)
                            .align(cpui::Align::Center),
                    ];
                    let pending = self.pending_actions.clone();
                    let mut row_action: Option<(String, ContainerRowAction)> = None;
                    let mut menu = |ui: &mut Ui<'_>, item: &ContainerInfo| {
                        let running = item.state == "running";
                        let paused = item.state == "paused";
                        let busy =
                            pending.contains_key(&item.id) || Self::transitioning(&item.state);
                        let pause = if paused {
                            (ContainerAction::Unpause, IconName::Play, true)
                        } else {
                            (ContainerAction::Pause, IconName::Pause, running)
                        };
                        for (action, icon, enabled) in [
                            (ContainerAction::Start, IconName::Play, !running && !paused),
                            (ContainerAction::Stop, IconName::Stop, running),
                            (ContainerAction::Restart, IconName::Refresh, running),
                            pause,
                        ] {
                            if ui
                                .menu_item(action.label())
                                .icon(icon)
                                .disabled(!enabled || busy)
                                .clicked()
                            {
                                row_action =
                                    Some((item.id.clone(), ContainerRowAction::Action(action)));
                            }
                        }
                        ui.menu_separator();
                        if ui.menu_item(tr("日志")).icon(IconName::FileText).clicked() {
                            row_action = Some((
                                item.id.clone(),
                                ContainerRowAction::Detail(DetailTab::Logs),
                            ));
                        }
                        if ui
                            .menu_item(tr("终端"))
                            .icon(IconName::Terminal)
                            .disabled(!running || busy)
                            .clicked()
                        {
                            row_action = Some((
                                item.id.clone(),
                                ContainerRowAction::Detail(DetailTab::Terminal),
                            ));
                        }
                        if ui
                            .menu_item(tr("在本地终端打开"))
                            .icon(IconName::ExternalLink)
                            .disabled(!running || busy)
                            .clicked()
                        {
                            row_action = Some((item.id.clone(), ContainerRowAction::OpenTerminal));
                        }
                        if ui.menu_item(tr("详情")).icon(IconName::Info).clicked() {
                            row_action = Some((
                                item.id.clone(),
                                ContainerRowAction::Detail(DetailTab::Info),
                            ));
                        }
                        ui.menu_separator();
                        if ui
                            .menu_item(tr("删除"))
                            .icon(IconName::Trash)
                            .danger()
                            .disabled(busy)
                            .clicked()
                        {
                            row_action = Some((
                                item.id.clone(),
                                ContainerRowAction::Remove { force: running },
                            ));
                        }
                    };
                    let table = ui
                        .table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .column_widths(&mut self.container_widths)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            CellText::Medium.show(row, &item.name);
                            CellText::Muted.show(row, &item.image);
                            row.cell(|ui| {
                                let action = pending.get(&item.id).map(|(action, _)| action);
                                Self::state_cell(ui, &item.state, action);
                            });
                            CellText::Muted.show(row, &item.ports);
                            CellText::Muted.show(row, relative_time(item.created));
                            CellText::SmallMono.show_value(row, short_id(&item.id), Some(&item.id));
                            Self::row_menu(row, &item.id, |ui| menu(ui, item));
                        });
                    Self::row_context_menu(ui, table, &visible, &rows, |item| &item.id, menu);
                    if row_action.is_none()
                        && ui.key_pressed(Key::Delete)
                        && !Self::any_dialog_open(ui)
                        && let Some(index) = selected.and_then(|index| visible.get(index)).copied()
                    {
                        let item = &rows[index];
                        let busy =
                            pending.contains_key(&item.id) || Self::transitioning(&item.state);
                        if !busy {
                            row_action = Some((
                                item.id.clone(),
                                ContainerRowAction::Remove {
                                    force: item.state == "running",
                                },
                            ));
                        }
                    }
                    if let Some((id, action)) = row_action {
                        match action {
                            ContainerRowAction::Remove { force } => {
                                self.confirm = Some(ConfirmAction::RemoveContainer { id, force });
                                ui.open_dialog("confirm");
                            }
                            ContainerRowAction::Detail(tab) => {
                                self.open_detail(DetailTarget::Container(id));
                                self.detail_tab = tab;
                            }
                            ContainerRowAction::OpenTerminal => {
                                self.terminal_error.remove(&id);
                                self.send(EngineCommand::OpenExternalTerminal {
                                    container: id,
                                    shell: TERMINAL_SHELL.to_owned(),
                                });
                            }
                            ContainerRowAction::Action(action) => {
                                self.send(EngineCommand::ContainerAction {
                                    id: id.clone(),
                                    action: action.clone(),
                                });
                                self.begin_action(&id, action);
                            }
                        }
                    }
                }
                self.selected_container = selected
                    .and_then(|index| visible.get(index))
                    .map(|&index| rows[index].id.clone());
            });
    }

    fn apply_resource_row_action(&mut self, ui: &mut Ui<'_>, action: ResourceRowAction) {
        match action {
            ResourceRowAction::Detail(target) => self.open_detail(target),
            ResourceRowAction::Confirm(action) => {
                self.confirm = Some(action);
                ui.open_dialog("confirm");
            }
            ResourceRowAction::TagImage(id) => {
                self.tag_image_id = Some(id);
                ui.open_dialog("tag-image");
            }
            ResourceRowAction::ConnectNetwork(id) => {
                self.connect_network_id = Some(id);
                ui.open_dialog("connect-network");
            }
        }
    }

    fn images_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_images();
        let mut selected = visible
            .iter()
            .position(|&index| Some(&self.images[index].id) == self.selected_image.as_ref());
        let rows = self.images.clone();
        let pending = self.pending_removals.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = tf!(
                    "显示 {p0} / {p1} 个镜像",
                    p0 = visible.len(),
                    p1 = rows.len()
                );
                self.page_header(ui, tr("镜像"), &subtitle, |_, _| {});
                self.table_toolbar_with_actions(ui, |app, ui| {
                    if ui
                        .button(tr("拉取"))
                        .icon(IconName::DownloadLine)
                        .primary()
                        .clicked()
                    {
                        ui.open_dialog("pull-image");
                    }
                    if ui
                        .button(tr("清理"))
                        .icon(IconName::Eraser)
                        .danger()
                        .clicked()
                    {
                        app.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                        ui.open_dialog("confirm");
                    }
                });

                if visible.is_empty() {
                    ui.empty(tr("没有镜像")).icon(IconName::Layers).description(
                        if rows.is_empty() {
                            tr("本机还没有镜像。点工具栏的「拉取」下载一个。")
                        } else {
                            tr("没有匹配搜索词的镜像。")
                        },
                    );
                } else {
                    let tags = Self::stretch_width(
                        ui,
                        &[130.0, 84.0, 100.0, 64.0, 88.0, ACTION_COLUMN_WIDTH],
                        180.0,
                    );
                    let mut row_action = None;
                    let row_height = Self::table_row_height(ui);
                    let columns = [
                        cpui::TableColumn::new(tr("标签")).w(tags).resizable(),
                        cpui::TableColumn::new("ID").w(130).resizable(),
                        cpui::TableColumn::new(tr("子镜像"))
                            .w(84)
                            .align(cpui::Align::End)
                            .resizable(),
                        cpui::TableColumn::new(tr("大小"))
                            .w(100)
                            .align(cpui::Align::End)
                            .resizable(),
                        cpui::TableColumn::new(tr("容器"))
                            .w(64)
                            .align(cpui::Align::End)
                            .resizable(),
                        cpui::TableColumn::new(tr("创建")).w(88).resizable(),
                        cpui::TableColumn::new(tr("操作"))
                            .w(ACTION_COLUMN_WIDTH)
                            .align(cpui::Align::Center),
                    ];
                    let mut menu = |ui: &mut Ui<'_>, item: &ImageInfo| {
                        let busy = pending.contains_key(&RemovalKey::Image(item.id.clone()));
                        if ui.menu_item(tr("详情")).icon(IconName::Info).clicked() {
                            row_action = Some(ResourceRowAction::Detail(DetailTarget::Image(
                                item.id.clone(),
                            )));
                        }
                        if ui
                            .menu_item(tr("打标签"))
                            .icon(IconName::Edit)
                            .disabled(busy)
                            .clicked()
                        {
                            row_action = Some(ResourceRowAction::TagImage(item.id.clone()));
                        }
                        ui.menu_separator();
                        if ui
                            .menu_item(tr("删除"))
                            .icon(IconName::Trash)
                            .danger()
                            .disabled(busy)
                            .clicked()
                        {
                            row_action =
                                Some(ResourceRowAction::Confirm(ConfirmAction::RemoveImage {
                                    id: item.id.clone(),
                                    force: item.needs_force_remove(),
                                }));
                        }
                    };
                    let table = ui
                        .table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .column_widths(&mut self.image_widths)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let busy = pending.contains_key(&RemovalKey::Image(item.id.clone()));
                            CellText::Medium.show_removal(row, &item.tags, None, busy);
                            CellText::Mono.show(row, short_id(&item.id));
                            let child_tip = (!item.children.is_empty()).then(|| {
                                let labels = item
                                    .children
                                    .iter()
                                    .map(|child| Self::image_label(&rows, child))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                tf!("子镜像：{p0}", p0 = labels)
                            });
                            CellText::Number.show_value(
                                row,
                                if item.children.is_empty() {
                                    "-".to_owned()
                                } else {
                                    item.children.len().to_string()
                                },
                                child_tip.as_deref(),
                            );
                            CellText::Number.show(row, human_bytes(item.size));
                            CellText::Number.show(row, container_count(item.containers));
                            CellText::Muted.show(row, relative_time(item.created));
                            Self::row_menu(row, &format!("image-{}", item.id), |ui| menu(ui, item));
                        });
                    Self::row_context_menu(ui, table, &visible, &rows, |item| &item.id, menu);
                    if row_action.is_none()
                        && ui.key_pressed(Key::Delete)
                        && !Self::any_dialog_open(ui)
                        && let Some(index) = selected.and_then(|index| visible.get(index)).copied()
                    {
                        let item = &rows[index];
                        if !pending.contains_key(&RemovalKey::Image(item.id.clone())) {
                            row_action =
                                Some(ResourceRowAction::Confirm(ConfirmAction::RemoveImage {
                                    id: item.id.clone(),
                                    force: item.needs_force_remove(),
                                }));
                        }
                    }
                    if let Some(action) = row_action {
                        self.apply_resource_row_action(ui, action);
                    }
                }
                self.selected_image = selected
                    .and_then(|index| visible.get(index))
                    .map(|&index| rows[index].id.clone());
            });
    }

    fn networks_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_networks();
        let mut selected = visible
            .iter()
            .position(|&index| Some(&self.networks[index].id) == self.selected_network.as_ref());
        let rows = self.networks.clone();
        let pending = self.pending_removals.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = tf!(
                    "显示 {p0} / {p1} 个网络",
                    p0 = visible.len(),
                    p1 = rows.len()
                );
                self.page_header(ui, tr("网络"), &subtitle, |_, _| {});
                self.table_toolbar_with_actions(ui, |_, ui| {
                    if ui
                        .button(tr("新建"))
                        .icon(IconName::Plus)
                        .primary()
                        .clicked()
                    {
                        ui.open_dialog("create-network");
                    }
                });

                if visible.is_empty() {
                    ui.empty(tr("没有网络"))
                        .icon(IconName::Globe)
                        .description(tr("没有匹配的网络。点工具栏的「新建」创建一个。"));
                } else {
                    let name = Self::stretch_width(
                        ui,
                        &[110.0, 90.0, 150.0, 120.0, ACTION_COLUMN_WIDTH],
                        120.0,
                    );
                    let mut row_action = None;
                    let row_height = Self::table_row_height(ui);
                    let columns = [
                        cpui::TableColumn::new(tr("名称")).w(name).resizable(),
                        cpui::TableColumn::new(tr("驱动")).w(110).resizable(),
                        cpui::TableColumn::new(tr("作用域")).w(90).resizable(),
                        cpui::TableColumn::new(tr("子网")).w(150).resizable(),
                        cpui::TableColumn::new("ID").w(120).resizable(),
                        cpui::TableColumn::new(tr("操作"))
                            .w(ACTION_COLUMN_WIDTH)
                            .align(cpui::Align::Center),
                    ];
                    let mut menu = |ui: &mut Ui<'_>, item: &NetworkInfo| {
                        let busy = pending.contains_key(&RemovalKey::Network(item.id.clone()));
                        if ui
                            .menu_item(tr("接入容器"))
                            .icon(IconName::ArrowRight)
                            .disabled(busy)
                            .clicked()
                        {
                            row_action = Some(ResourceRowAction::ConnectNetwork(item.id.clone()));
                        }
                        if ui.menu_item(tr("详情")).icon(IconName::Info).clicked() {
                            row_action = Some(ResourceRowAction::Detail(DetailTarget::Network(
                                item.id.clone(),
                            )));
                        }
                        ui.menu_separator();
                        if ui
                            .menu_item(tr("删除"))
                            .icon(IconName::Trash)
                            .danger()
                            .disabled(busy)
                            .clicked()
                        {
                            row_action = Some(ResourceRowAction::Confirm(
                                ConfirmAction::RemoveNetwork(item.id.clone()),
                            ));
                        }
                    };
                    let table = ui
                        .table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .column_widths(&mut self.network_widths)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let busy = pending.contains_key(&RemovalKey::Network(item.id.clone()));
                            CellText::Medium.show_removal(row, &item.name, None, busy);
                            CellText::Muted.show(row, &item.driver);
                            CellText::Muted.show(row, &item.scope);
                            CellText::Mono.show(row, &item.subnet);
                            CellText::Mono.show_value(row, short_id(&item.id), Some(&item.id));
                            Self::row_menu(row, &format!("network-{}", item.id), |ui| {
                                menu(ui, item)
                            });
                        });
                    Self::row_context_menu(ui, table, &visible, &rows, |item| &item.id, menu);
                    if row_action.is_none()
                        && ui.key_pressed(Key::Delete)
                        && !Self::any_dialog_open(ui)
                        && let Some(index) = selected.and_then(|index| visible.get(index)).copied()
                    {
                        let item = &rows[index];
                        if !pending.contains_key(&RemovalKey::Network(item.id.clone())) {
                            row_action = Some(ResourceRowAction::Confirm(
                                ConfirmAction::RemoveNetwork(item.id.clone()),
                            ));
                        }
                    }
                    if let Some(action) = row_action {
                        self.apply_resource_row_action(ui, action);
                    }
                }
                self.selected_network = selected
                    .and_then(|index| visible.get(index))
                    .map(|&index| rows[index].id.clone());
            });
    }

    fn volumes_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_volumes();
        let mut selected = visible
            .iter()
            .position(|&index| Some(&self.volumes[index].name) == self.selected_volume.as_ref());
        let rows = self.volumes.clone();
        let pending = self.pending_removals.clone();

        ui.column()
            .w_fill()
            .h_fill()
            .p(PAGE_PADDING)
            .gap(14)
            .children(|ui| {
                let subtitle = tf!(
                    "显示 {p0} / {p1} 个数据卷",
                    p0 = visible.len(),
                    p1 = rows.len()
                );
                self.page_header(ui, tr("数据卷"), &subtitle, |_, _| {});
                self.table_toolbar_with_actions(ui, |_, ui| {
                    if ui
                        .button(tr("新建"))
                        .icon(IconName::Plus)
                        .primary()
                        .clicked()
                    {
                        ui.open_dialog("create-volume");
                    }
                });

                if visible.is_empty() {
                    ui.empty(tr("没有数据卷"))
                        .icon(IconName::Database)
                        .description(tr("没有匹配的数据卷。点工具栏的「新建」创建一个。"));
                } else {
                    let mountpoint =
                        Self::stretch_width(ui, &[220.0, 100.0, 90.0, ACTION_COLUMN_WIDTH], 180.0);
                    let mut row_action = None;
                    let row_height = Self::table_row_height(ui);
                    let columns = [
                        cpui::TableColumn::new(tr("名称")).w(220).resizable(),
                        cpui::TableColumn::new(tr("驱动")).w(100).resizable(),
                        cpui::TableColumn::new(tr("挂载点"))
                            .w(mountpoint)
                            .resizable(),
                        cpui::TableColumn::new(tr("作用域")).w(90).resizable(),
                        cpui::TableColumn::new(tr("操作"))
                            .w(ACTION_COLUMN_WIDTH)
                            .align(cpui::Align::Center),
                    ];
                    let mut menu = |ui: &mut Ui<'_>, item: &VolumeInfo| {
                        let busy = pending.contains_key(&RemovalKey::Volume(item.name.clone()));
                        if ui.menu_item(tr("详情")).icon(IconName::Info).clicked() {
                            row_action = Some(ResourceRowAction::Detail(DetailTarget::Volume(
                                item.name.clone(),
                            )));
                        }
                        ui.menu_separator();
                        if ui
                            .menu_item(tr("删除"))
                            .icon(IconName::Trash)
                            .danger()
                            .disabled(busy)
                            .clicked()
                        {
                            row_action = Some(ResourceRowAction::Confirm(
                                ConfirmAction::RemoveVolume(item.name.clone()),
                            ));
                        }
                    };
                    let table = ui
                        .table(&columns, visible.len())
                        .row_height(row_height)
                        .h_fill()
                        .selected(&mut selected)
                        .column_widths(&mut self.volume_widths)
                        .show(|row, index| {
                            let item = &rows[visible[index]];
                            let busy = pending.contains_key(&RemovalKey::Volume(item.name.clone()));
                            CellText::Medium.show_removal(row, &item.name, None, busy);
                            CellText::Muted.show(row, &item.driver);
                            CellText::Mono.show(row, &item.mountpoint);
                            CellText::Muted.show(row, &item.scope);
                            Self::row_menu(row, &format!("volume-{}", item.name), |ui| {
                                menu(ui, item)
                            });
                        });
                    Self::row_context_menu(ui, table, &visible, &rows, |item| &item.name, menu);
                    if row_action.is_none()
                        && ui.key_pressed(Key::Delete)
                        && !Self::any_dialog_open(ui)
                        && let Some(index) = selected.and_then(|index| visible.get(index)).copied()
                    {
                        let item = &rows[index];
                        if !pending.contains_key(&RemovalKey::Volume(item.name.clone())) {
                            row_action = Some(ResourceRowAction::Confirm(
                                ConfirmAction::RemoveVolume(item.name.clone()),
                            ));
                        }
                    }
                    if let Some(action) = row_action {
                        self.apply_resource_row_action(ui, action);
                    }
                }
                self.selected_volume = selected
                    .and_then(|index| visible.get(index))
                    .map(|&index| rows[index].name.clone());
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
                let subtitle = tf!("发现 {p0} 个 Compose 项目", p0 = rows.len());
                self.page_header(ui, "Compose", &subtitle, |app, ui| {
                    if ui
                        .button(tr("刷新项目"))
                        .icon(IconName::Refresh)
                        .outline()
                        .clicked()
                    {
                        app.send(EngineCommand::ComposeList);
                    }
                });

                ui.card().children(|ui| {
                    let dir = self.config.compose_dir.clone();
                    let enabled = !dir.trim().is_empty();
                    ui.form().children(|ui| {
                        ui.field(tr("项目目录")).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.text_input(&mut self.config.compose_dir)
                                    .placeholder("/path/to/compose/project")
                                    .w_fill();
                                if ui
                                    .button(tr("选择"))
                                    .icon(IconName::Folder)
                                    .outline()
                                    .clicked()
                                {
                                    ui.show_file_dialog("compose-dir", FileDialog::open_folder());
                                }
                            });
                        });
                        if let Some(paths) = ui.file_dialog_result("compose-dir") {
                            if let Some(path) = paths.first() {
                                self.config.compose_dir = path.to_string_lossy().into_owned();
                                self.save_config();
                            }
                        }
                        ui.field(tr("操作")).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.checkbox(&mut self.compose_build, tr("构建镜像"));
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
                                ui.checkbox(&mut self.compose_down_volumes, tr("同时删除卷"));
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
                                    .button(tr("重启"))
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
                                    .button(tr("拉取"))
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
                        });
                        ui.field(tr("日志行数")).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.text_input(&mut self.compose_logs_tail).w(90);
                                if ui
                                    .button(tr("日志"))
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
                                    .button(tr("配置"))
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
                    });
                });

                if rows.is_empty() {
                    ui.empty(tr("没有 Compose 项目"))
                        .icon(IconName::Package)
                        .description(tr(
                            "本机还没有运行中的 Compose 项目。填写项目目录后点 Up 启动一个。",
                        ));
                } else {
                    let config = Self::stretch_width(ui, &[160.0, 90.0, 200.0], 160.0);
                    let row_height = Self::table_row_height(ui);
                    let columns = [
                        cpui::TableColumn::new(tr("项目")).w(160).resizable(),
                        cpui::TableColumn::new(tr("状态")).w(90).resizable(),
                        cpui::TableColumn::new(tr("配置文件")).w(config).resizable(),
                        cpui::TableColumn::new(tr("工作目录")).w(200).resizable(),
                    ];
                    ui.table(&columns, rows.len())
                        .row_height(row_height)
                        .h(240)
                        .selected(&mut selected)
                        .column_widths(&mut self.compose_widths)
                        .show(|row, index| {
                            let item = &rows[index];
                            CellText::Medium.show(row, &item.name);
                            CellText::Muted.show(row, &item.status);
                            CellText::Mono.show(row, &item.config_files);
                            CellText::Mono.show(row, &item.working_dir);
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

                ui.heading(tr("命令输出"));
                let outputs: Vec<(String, String, bool)> = self
                    .task_outputs
                    .iter()
                    .filter(|(title, _, _)| title.starts_with("Compose"))
                    .cloned()
                    .collect();
                if outputs.is_empty() {
                    ui.text(tr(
                        "还没有运行过命令。选择项目目录后点 Up / Down / 日志等按钮。",
                    ))
                    .muted();
                }
                ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                    for (title, text, ok) in &outputs {
                        ui.card().children(|ui| {
                            ui.row().gap(8).children(|ui| {
                                ui.text(title).font_bold();
                                ui.badge(if *ok { tr("成功") } else { tr("失败") })
                                    .tone(if *ok { Tone::Success } else { Tone::Danger });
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
                    tr("构建镜像"),
                    tr("把构建上下文打包发给 Docker daemon，遵循 .dockerignore"),
                    |_, _| {},
                );
                ui.card().children(|ui| {
                    ui.form().children(|ui| {
                        ui.field(tr("构建上下文")).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.text_input(&mut self.config.build_context)
                                    .placeholder("/path/to/project")
                                    .w_fill();
                                if ui
                                    .button(tr("选择"))
                                    .icon(IconName::Folder)
                                    .outline()
                                    .clicked()
                                {
                                    ui.show_file_dialog("build-dir", FileDialog::open_folder());
                                }
                            });
                        });
                        if let Some(paths) = ui.file_dialog_result("build-dir") {
                            if let Some(path) = paths.first() {
                                self.config.build_context = path.to_string_lossy().into_owned();
                                self.save_config();
                            }
                        }
                        ui.field(tr("镜像标签")).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.text_input(&mut self.config.build_tag)
                                    .placeholder("my/app:latest")
                                    .w_fill();
                                ui.text_input(&mut self.build_dockerfile)
                                    .placeholder("Dockerfile")
                                    .w(200);
                            });
                        });
                        ui.field(tr("构建选项")).children(|ui| {
                            ui.checkbox(&mut self.build_no_cache, tr("不使用缓存"));
                        });
                    });
                    ui.row().w_fill().justify_end().children(|ui| {
                        let ready = !self.config.build_context.trim().is_empty();
                        if ui
                            .button(tr("开始构建"))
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

                ui.heading(tr("构建输出"));
                let outputs: Vec<(String, String, bool)> = self
                    .task_outputs
                    .iter()
                    .filter(|(title, _, _)| title.starts_with(tr("构建镜像")))
                    .cloned()
                    .collect();
                if outputs.is_empty() {
                    ui.text(tr("还没有构建过。填好上下文和标签后点「开始构建」。"))
                        .muted();
                }
                ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                    for (title, text, ok) in &outputs {
                        ui.card().children(|ui| {
                            ui.row().gap(8).children(|ui| {
                                ui.text(title).font_bold();
                                ui.badge(if *ok { tr("成功") } else { tr("失败") })
                                    .tone(if *ok { Tone::Success } else { Tone::Danger });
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
                self.page_header(
                    ui,
                    tr("实时事件"),
                    tr("来自 Docker daemon 的 events 流"),
                    |_, _| {},
                );
                let events = self.daemon_events.clone();
                if events.is_empty() {
                    ui.empty(tr("还没有事件"))
                        .icon(IconName::Clock)
                        .description(tr("启动、停止或删除容器后，这里会实时出现对应事件。"));
                } else {
                    ui.list(events.len()).h_fill().show(|ui, index| {
                        ui.text(&events[index]).mono().text_sm();
                    });
                }
            });
    }

    fn settings_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(PAGE_PADDING).gap(14).children(|ui| {
            self.page_header(
                ui,
                tr("设置与维护"),
                tr("外观、连接方式与资源清理"),
                |_, _| {},
            );
            ui.card().children(|ui| {
                let accent = ui.theme().accent;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Contrast).size(18).text_color(accent);
                    ui.text(tr("外观")).font_bold();
                });
                let previous_theme = self.config.theme;
                ui.form().children(|ui| {
                    ui.field(tr("主题")).children(|ui| {
                        let height = ui.theme().control_height;
                        ui.row().h(height).gap(18).children(|ui| {
                            ui.radio(&mut self.config.theme, ThemeMode::Auto, tr("自动"));
                            ui.radio(&mut self.config.theme, ThemeMode::Light, tr("浅色"));
                            ui.radio(&mut self.config.theme, ThemeMode::Dark, tr("深色"));
                        });
                    });
                });
                if self.config.theme != previous_theme {
                    self.apply_appearance(ui);
                    self.save_config();
                }
            });
            ui.card().children(|ui| {
                let accent = ui.theme().accent;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Globe).size(18).text_color(accent);
                    ui.text(tr("语言")).font_bold();
                });
                let previous_language = self.config.language;
                ui.form().children(|ui| {
                    ui.field(tr("界面语言")).children(|ui| {
                        ui.select(&mut self.config.language, &Language::OPTIONS)
                            .w(220)
                            .changed();
                    });
                });
                if self.config.language != previous_language {
                    i18n::set_language(self.config.language);
                    ui.set_locale(self.config.language.locale());
                    self.save_config();
                }
            });
            ui.card().children(|ui| {
                let accent = ui.theme().accent;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Cloud).size(18).text_color(accent);
                    ui.text(tr("连接方式")).font_bold();
                });
                ui.text(tr(
                    "默认读取 DOCKER_HOST、当前上下文与本机 socket / named pipe。",
                ))
                .muted()
                .text_sm();
                ui.text(tf!("当前状态：{p0}", p0 = self.status)).text_sm();
            });
            ui.card().children(|ui| {
                let danger = ui.theme().danger;
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.icon(IconName::Eraser).size(18).text_color(danger);
                    ui.text(tr("清理资源")).font_bold();
                });
                ui.text(tr(
                    "清理未使用的容器、镜像、网络和数据卷，不会删除正在使用的资源。",
                ))
                .muted()
                .text_sm();
                ui.row().w_fill().gap(8).children(|ui| {
                    if ui.button(tr("清理容器")).outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Containers));
                        ui.open_dialog("confirm");
                    }
                    if ui.button(tr("清理镜像")).outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                        ui.open_dialog("confirm");
                    }
                    if ui.button(tr("清理网络")).outline().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Networks));
                        ui.open_dialog("confirm");
                    }
                    if ui.button(tr("清理数据卷")).danger().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Volumes));
                        ui.open_dialog("confirm");
                    }
                });
            });
        });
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
            DetailTarget::Container(id) => tf!("容器 {p0}", p0 = short_id(id)),
            DetailTarget::Image(id) => tf!("镜像 {p0}", p0 = short_id(id)),
            DetailTarget::Network(id) => tf!("网络 {p0}", p0 = short_id(id)),
            DetailTarget::Volume(name) => tf!("数据卷 {name}", name = name),
        };
        ui.sheet("detail").children(|ui| {
            Self::modal_header(ui, "detail", &title);
            match target {
                DetailTarget::Container(id) => self.container_detail(ui, &id),
                DetailTarget::Image(id) => self.image_detail(ui, &id),
                DetailTarget::Network(id) => self.json_detail(ui, &format!("network:{id}")),
                DetailTarget::Volume(name) => self.json_detail(ui, &format!("volume:{name}")),
            }
        });
    }

    fn image_detail(&mut self, ui: &mut Ui<'_>, id: &str) {
        ui.tabs(
            &mut self.detail_tab,
            &[
                (DetailTab::Info, tr("信息")),
                (DetailTab::Inspect, "Inspect"),
            ],
        );
        match self.detail_tab {
            DetailTab::Info => {
                let Some(item) = self.images.iter().find(|item| item.id == id).cloned() else {
                    ui.text(tr("资源已不在列表中")).muted();
                    return;
                };
                let none = tr("无").to_owned();
                let parent = item
                    .parent
                    .as_deref()
                    .map(|parent| Self::image_label(&self.images, parent))
                    .unwrap_or(none);
                let children_items = item
                    .children
                    .iter()
                    .map(|child| (child.clone(), Self::image_label(&self.images, child)))
                    .collect::<Vec<_>>();
                let size = human_bytes(item.size);
                let containers = container_count(item.containers);
                let created = relative_time(item.created);
                let id = short_id(&item.id);
                ui.card().children(|ui| {
                    Self::info_rows(
                        ui,
                        &[
                            (tr("标签"), item.tags.as_str()),
                            ("ID", id.as_str()),
                            (tr("父镜像"), parent.as_str()),
                            (tr("大小"), size.as_str()),
                            (tr("容器"), containers.as_str()),
                            (tr("创建"), created.as_str()),
                        ],
                        InfoValue::Text,
                    );
                });
                let mut jump = None;
                if !children_items.is_empty() {
                    let theme = ui.theme();
                    ui.card().children(|ui| {
                        ui.row().w_fill().items_center().gap(8).children(|ui| {
                            ui.icon(IconName::Layers).size(16).text_color(theme.accent);
                            ui.text(tr("子镜像")).font_bold();
                            ui.badge(children_items.len().to_string());
                        });
                        jump = Self::image_link_list(ui, &children_items);
                    });
                    ui.row()
                        .w_fill()
                        .items_start()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.danger.alpha(0.1))
                        .children(|ui| {
                            ui.icon(IconName::Error).size(15).text_color(theme.danger);
                            ui.text(tf!(
                                "该镜像有 {p0} 个子镜像，需先删除子镜像后才能删除此镜像。",
                                p0 = item.children.len()
                            ))
                            .text_sm()
                            .text_color(theme.danger);
                        });
                }
                if let Some(child) = jump {
                    ui.close_dialog("detail");
                    self.select_image(&child);
                }
            }
            _ => self.json_detail(ui, &format!("image:{id}")),
        }
    }

    fn container_detail(&mut self, ui: &mut Ui<'_>, id: &str) {
        // What the daemon says about the container, and whether it is on its way somewhere: what
        // a tab may ask of it depends on both. A shell or a stats stream is a process, and only a
        // running container has room for one.
        let state = self
            .containers
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.state.clone())
            .unwrap_or_default();
        let running = state == "running";
        let busy = self.pending_actions.contains_key(id) || Self::transitioning(&state);
        ui.tabs(
            &mut self.detail_tab,
            &[
                (DetailTab::Info, tr("信息")),
                (DetailTab::Logs, tr("日志")),
                (DetailTab::Stats, tr("统计")),
                (DetailTab::Terminal, tr("终端")),
                (DetailTab::Inspect, "Inspect"),
            ],
        );
        match self.detail_tab {
            DetailTab::Info => {
                let summary = self.containers.iter().find(|item| item.id == id).cloned();
                if let Some(item) = summary {
                    ui.card().children(|ui| {
                        Self::info_rows(
                            ui,
                            &[
                                (tr("名称"), item.name.as_str()),
                                ("ID", item.id.as_str()),
                                (tr("镜像"), item.image.as_str()),
                                (tr("状态"), item.state.as_str()),
                                (tr("状态描述"), item.status.as_str()),
                                (tr("端口"), item.ports.as_str()),
                                (tr("可写层"), item.size.as_str()),
                            ],
                            InfoValue::Text,
                        );
                    });
                }
                let wait = busy.then_some(tr("容器正在切换状态，请稍候"));
                ui.row().gap(8).children(|ui| {
                    let rename = ui
                        .button(tr("重命名"))
                        .icon(IconName::Edit)
                        .disabled(busy)
                        .response();
                    ui.tooltip(&rename, wait.unwrap_or(tr("给容器换一个名字")));
                    if rename.clicked() {
                        self.rename_container.clear();
                        ui.open_dialog("rename-container");
                    }
                    let remove = ui
                        .button(tr("强制删除"))
                        .icon(IconName::Trash)
                        .danger()
                        .disabled(busy)
                        .response();
                    ui.tooltip(&remove, wait.unwrap_or(tr("不等待容器停止就删除它")));
                    if remove.clicked() {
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
                        if ui.button(tr("暂停日志")).icon(IconName::Pause).clicked() {
                            self.send(EngineCommand::StopLogs(id.to_owned()));
                            self.active_streams.remove(&key);
                        }
                    } else if ui
                        .button(tr("跟随日志"))
                        .icon(IconName::Play)
                        .primary()
                        .clicked()
                    {
                        self.send(EngineCommand::StartLogs(id.to_owned()));
                        self.active_streams.insert(key.clone());
                    }
                    if ui.button(tr("清空")).clicked() {
                        self.logs.remove(&key);
                    }
                    ui.badge(tf!(
                        "{p0} 行",
                        p0 = self.logs.get(&key).map(Vec::len).unwrap_or(0)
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
                let streaming = self.active_streams.contains(&key);
                ui.row().gap(8).children(|ui| {
                    if streaming {
                        if ui.button(tr("停止统计")).clicked() {
                            self.send(EngineCommand::StopStats(id.to_owned()));
                            self.active_streams.remove(&key);
                        }
                    } else {
                        let start = ui
                            .button(tr("开始统计"))
                            .primary()
                            .disabled(!running)
                            .response();
                        ui.tooltip(&start, tr("运行中的容器才有统计"));
                        if start.clicked() {
                            self.send(EngineCommand::StartStats(id.to_owned()));
                            self.active_streams.insert(key.clone());
                        }
                    }
                });
                if let Some(sample) = self.stats.get(id) {
                    ui.card().children(|ui| {
                        ui.text("CPU").muted();
                        ui.progress((sample.cpu_percent / 100.0).clamp(0.0, 1.0));
                        ui.text(format_args!("{:.2}%", sample.cpu_percent))
                            .font_bold();
                        ui.text(tr("内存")).muted();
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
                        ui.text(tf!(
                            "网络 ↓ {p0}  ↑ {p1}  · PID {p2}",
                            p0 = human_bytes(sample.rx_bytes),
                            p1 = human_bytes(sample.tx_bytes),
                            p2 = sample.pids
                        ));
                    });
                } else if running {
                    ui.text(tr("尚未收到统计数据。")).muted();
                } else {
                    ui.text(tr("容器未运行，没有统计数据。")).muted();
                }
            }
            DetailTab::Terminal => {
                let theme = ui.theme();
                let hint = if state.is_empty() {
                    tr("容器列表尚未更新，稍后再试")
                } else if Self::transitioning(&state) {
                    tr("容器正在切换状态，请稍候")
                } else if state == "paused" {
                    tr("容器已暂停，切到「继续」恢复运行后才能进入终端")
                } else {
                    tr("容器未运行，切到「启动」让它跑起来才能进入终端")
                };
                ui.row().w_fill().gap(8).children(|ui| {
                    let local = ui
                        .button(tr("在本地终端打开"))
                        .icon(IconName::ExternalLink)
                        .primary()
                        .disabled(!running || busy)
                        .response();
                    ui.tooltip(&local, tr("用系统自带终端打开，支持 Tab 补全与 Ctrl+C"));
                    if local.clicked() {
                        self.terminal_error.remove(id);
                        self.send(EngineCommand::OpenExternalTerminal {
                            container: id.to_owned(),
                            shell: TERMINAL_SHELL.to_owned(),
                        });
                    }
                });
                // Why the terminal is not there, in the pane the terminal would be in — the status
                // bar at the foot of the window is behind this sheet.
                if !running {
                    ui.row()
                        .w_fill()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.muted)
                        .children(|ui| {
                            ui.icon(IconName::Warning)
                                .size(15)
                                .text_color(theme.warning);
                            ui.text(hint).text_sm().muted();
                        });
                }
                if let Some(error) = self.terminal_error.get(id) {
                    ui.row()
                        .w_fill()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.danger.alpha(0.1))
                        .children(|ui| {
                            ui.icon(IconName::Error).size(15).text_color(theme.danger);
                            ui.text(error).text_sm().text_color(theme.danger);
                        });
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
            .unwrap_or_else(|| tr("正在加载详情…").to_owned());
        ui.scroll().w_fill().h_fill().p(8).children(|ui| {
            ui.text(json).mono();
        });
    }

    fn modal_header(ui: &mut Ui<'_>, key: &str, title: &str) {
        let theme = ui.theme();
        ui.row()
            .w_fill()
            .items_center()
            .gap(theme.spacing)
            .children(|ui| {
                ui.heading(title).font_semibold().truncate().w_fill();
                if ui
                    .button(tr("关闭"))
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .tooltip(tr("关闭"))
                    .clicked()
                {
                    ui.close_dialog(key);
                }
            });
    }

    fn dialog<'a>(ui: &mut Ui<'a>, key: &str, title: &str, body: impl FnOnce(&mut Ui<'a>)) {
        ui.dialog(key).children(|ui| {
            Self::modal_header(ui, key, title);
            body(ui);
        });
    }

    /// What a prune of the given target removes, and what it leaves alone.
    fn prune_description(target: PruneTarget) -> &'static str {
        match target {
            PruneTarget::Containers => tr("删除所有已停止的容器，运行中的容器不受影响。"),
            PruneTarget::Images => tr(
                "删除没有标签且未被任何容器（包括已停止容器）使用的悬空镜像；带标签的镜像和它们依赖的中间层会保留。",
            ),
            PruneTarget::Networks => {
                tr("删除没有被任何容器使用的自定义网络；Docker 预定义网络会保留。")
            }
            PruneTarget::Volumes => tr("删除没有被任何容器使用的匿名数据卷；命名数据卷会保留。"),
            PruneTarget::All => tr(
                "清理已停止的容器、悬空的镜像、未使用的自定义网络和匿名数据卷；运行中的容器、带标签的镜像及其依赖的中间层，以及正在使用的资源都会保留。",
            ),
        }
    }

    fn dialogs(&mut self, ui: &mut Ui<'_>) {
        Self::dialog(ui, "create-container", tr("新建容器"), |ui| {
            ui.scroll().w_fill().h(480).children(|ui| {
                ui.form().children(|ui| {
                    ui.field(tr("镜像")).children(|ui| {
                        ui.row().w_fill().gap(8).children(|ui| {
                            ui.text_input(&mut self.create_container.image)
                                .placeholder("nginx:latest")
                                .w_fill();
                            // Most containers are made from an image that is already here, so
                            // the field offers them; a reference that is not can still be
                            // typed.
                            let picker = ui
                                .button("")
                                .icon(IconName::ChevronDown)
                                .icon_only()
                                .ghost()
                                .response();
                            ui.tooltip(&picker, tr("从本地镜像中选择"));
                            ui.popover(&picker).w(360.0).children(|ui| {
                                let tags = self.local_image_tags();
                                if tags.is_empty() {
                                    ui.text(tr("还没有本地镜像")).muted();
                                } else {
                                    // Seven rows: a menu row is the theme's row height plus
                                    // its padding, and the list scrolls past them.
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
                    });
                    ui.field(tr("名称")).children(|ui| {
                        ui.text_input(&mut self.create_container.name)
                            .placeholder(tr("可选"))
                            .w_fill();
                    });
                    ui.field(tr("端口")).children(|ui| {
                        ui.text_input(&mut self.create_container.ports)
                            .placeholder("8080:80")
                            .w_fill();
                    });
                    ui.field(tr("环境变量")).children(|ui| {
                        ui.text_input(&mut self.create_container.env)
                            .placeholder(tr("KEY=value，每行一条"))
                            .w_fill();
                    });
                    ui.field(tr("挂载")).children(|ui| {
                        ui.text_input(&mut self.create_container.volumes)
                            .placeholder("/host:/container")
                            .w_fill();
                    });
                    ui.field(tr("命令")).children(|ui| {
                        ui.text_input(&mut self.create_container.command)
                            .placeholder(tr("可选，例如 /bin/sh -c echo hi"))
                            .w_fill();
                    });
                    ui.field(tr("入口点")).children(|ui| {
                        ui.text_input(&mut self.create_container.entrypoint)
                            .placeholder(tr("可选"))
                            .w_fill();
                    });
                    ui.field(tr("网络")).children(|ui| {
                        ui.text_input(&mut self.create_container.network_mode)
                            .placeholder("bridge / host / none")
                            .w_fill();
                    });
                    ui.field(tr("重启")).children(|ui| {
                        ui.select(
                            &mut self.create_container.restart_policy,
                            &[
                                (String::new(), tr("不重启")),
                                ("always".to_owned(), "always"),
                                ("unless-stopped".to_owned(), "unless-stopped"),
                                ("on-failure".to_owned(), "on-failure"),
                            ],
                        );
                    });
                    ui.field(tr("内存 MB"))
                        .description(tr("留空则不限制"))
                        .children(|ui| {
                            ui.number_input(&mut self.create_container.memory_mb, 0..=1_048_576);
                        });
                    ui.field("CPU")
                        .description("nano CPUs，1 CPU = 1e9")
                        .children(|ui| {
                            ui.number_input(
                                &mut self.create_container.nano_cpus,
                                0..=8_000_000_000,
                            );
                        });
                    ui.field(tr("工作目录")).children(|ui| {
                        ui.text_input(&mut self.create_container.working_dir)
                            .placeholder("/app")
                            .w_fill();
                    });
                    ui.field(tr("用户")).children(|ui| {
                        ui.text_input(&mut self.create_container.user)
                            .placeholder("uid:gid")
                            .w_fill();
                    });
                    ui.field(tr("标签")).children(|ui| {
                        ui.text_input(&mut self.create_container.labels)
                            .placeholder(tr("KEY=value，每行一条"))
                            .w_fill();
                    });
                    ui.field(tr("运行")).children(|ui| {
                        ui.row().w_fill().gap(8).children(|ui| {
                            ui.checkbox(&mut self.create_container.privileged, tr("特权模式"));
                            ui.checkbox(&mut self.create_container.tty, tr("分配 TTY"));
                        });
                    });
                });
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("create-container");
                }
                if ui
                    .button(tr("创建"))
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

        Self::dialog(ui, "pull-image", tr("拉取镜像"), |ui| {
            ui.text(tr(
                "输入镜像引用，例如 nginx:latest 或 registry.example.com/app:v1",
            ))
            .muted();
            ui.text_input(&mut self.pull_reference)
                .placeholder(tr("镜像引用"))
                .autofocus();
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("pull-image");
                }
                if ui
                    .button(tr("拉取"))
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

        Self::dialog(ui, "tag-image", tr("为镜像打标签"), |ui| {
            let image = self
                .tag_image_id
                .as_ref()
                .and_then(|id| self.images.iter().find(|image| &image.id == id));
            ui.form().children(|ui| {
                ui.field(tr("镜像")).children(|ui| {
                    ui.text(image.map_or("-", |image| image.tags.as_str()));
                });
                ui.field(tr("仓库")).children(|ui| {
                    ui.text_input(&mut self.tag_repo)
                        .placeholder("my/app")
                        .w_fill();
                });
                ui.field(tr("标签")).children(|ui| {
                    ui.text_input(&mut self.tag_name)
                        .placeholder("latest")
                        .w_fill();
                });
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("tag-image");
                }
                if ui
                    .button(tr("确定"))
                    .primary()
                    .disabled(image.is_none() || self.tag_repo.trim().is_empty())
                    .clicked()
                {
                    if let Some(item) = image {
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
        if !ui.is_dialog_open("tag-image") {
            self.tag_image_id = None;
        }

        Self::dialog(ui, "create-network", tr("新建网络"), |ui| {
            ui.form().children(|ui| {
                ui.field(tr("名称")).children(|ui| {
                    ui.text_input(&mut self.new_network)
                        .placeholder("my-network")
                        .w_fill();
                });
                ui.field(tr("驱动")).children(|ui| {
                    ui.text_input(&mut self.new_network_driver)
                        .placeholder("bridge")
                        .w_fill();
                });
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("create-network");
                }
                if ui
                    .button(tr("创建"))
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

        Self::dialog(ui, "connect-network", tr("接入容器"), |ui| {
            let network = self.connect_network_id.as_ref().and_then(|id| {
                self.networks
                    .iter()
                    .find(|network| &network.id == id)
                    .cloned()
            });
            let containers: Vec<(String, String)> = self
                .containers
                .iter()
                .map(|container| (container.name.clone(), container.name.clone()))
                .collect();
            let stopped: Vec<String> = self
                .containers
                .iter()
                .filter(|container| container.state != "running" && container.state != "paused")
                .map(|container| container.name.clone())
                .collect();
            ui.form().children(|ui| {
                ui.field(tr("网络")).children(|ui| {
                    ui.text(
                        network
                            .as_ref()
                            .map_or("-", |network| network.name.as_str()),
                    );
                });
                ui.field(tr("容器")).children(|ui| {
                    ui.combobox(&mut self.connect_container, &containers)
                        .placeholder(tr("选择容器"))
                        .disabled_options(&stopped)
                        .w_fill();
                });
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("connect-network");
                }
                if ui
                    .button(tr("接入"))
                    .primary()
                    .disabled(network.is_none() || self.connect_container.trim().is_empty())
                    .clicked()
                {
                    if let Some(network) = network {
                        self.send(EngineCommand::ConnectNetwork {
                            network: network.id.clone(),
                            container: self.connect_container.trim().to_owned(),
                        });
                    }
                    self.connect_container.clear();
                    ui.close_dialog("connect-network");
                }
            });
        });
        if !ui.is_dialog_open("connect-network") {
            self.connect_network_id = None;
        }

        Self::dialog(ui, "create-volume", tr("新建数据卷"), |ui| {
            ui.form().children(|ui| {
                ui.field(tr("名称")).children(|ui| {
                    ui.text_input(&mut self.new_volume)
                        .placeholder("my-volume")
                        .w_fill();
                });
                ui.field(tr("驱动")).children(|ui| {
                    ui.text_input(&mut self.new_volume_driver)
                        .placeholder("local")
                        .w_fill();
                });
            });
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("create-volume");
                }
                if ui
                    .button(tr("创建"))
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

        Self::dialog(ui, "rename-container", tr("重命名容器"), |ui| {
            ui.text_input(&mut self.rename_container)
                .placeholder(tr("新名称"))
                .autofocus();
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button(tr("取消")).clicked() {
                    ui.close_dialog("rename-container");
                }
                if ui
                    .button(tr("确定"))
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

        let blocked_children = match &self.confirm {
            Some(ConfirmAction::RemoveImage { id, .. }) => self
                .images
                .iter()
                .find(|image| &image.id == id)
                .map(|image| image.children.clone())
                .filter(|children| !children.is_empty()),
            _ => None,
        };
        let blocked_containers = match &self.confirm {
            Some(ConfirmAction::RemoveImageWithContainers { containers, .. }) => {
                Some(containers.clone())
            }
            _ => None,
        };
        let blocked_items = blocked_children.as_ref().map(|children| {
            children
                .iter()
                .map(|child| (child.clone(), Self::image_label(&self.images, child)))
                .collect::<Vec<_>>()
        });
        let remove_image_tags = match &self.confirm {
            Some(ConfirmAction::RemoveImage { id, .. }) => self
                .images
                .iter()
                .find(|image| &image.id == id)
                .and_then(|image| {
                    let tags = image.tag_list();
                    (tags.len() > 1)
                        .then(|| tags.into_iter().map(str::to_owned).collect::<Vec<_>>())
                }),
            _ => None,
        };
        let remove_image_force = match &self.confirm {
            Some(ConfirmAction::RemoveImage { force, .. }) => *force || remove_image_tags.is_some(),
            _ => false,
        };
        let mut clicked_child: Option<String> = None;
        let confirmed = {
            let title = match &self.confirm {
                Some(ConfirmAction::RemoveContainer { force, .. }) => {
                    if *force {
                        tr("强制删除容器？")
                    } else {
                        tr("删除容器？")
                    }
                }
                Some(ConfirmAction::RemoveImage { .. }) => {
                    if remove_image_force {
                        tr("强制删除镜像？")
                    } else {
                        tr("删除镜像？")
                    }
                }
                Some(ConfirmAction::RemoveImageWithContainers { .. }) => {
                    tr("删除镜像并删除依赖的容器？")
                }
                Some(ConfirmAction::RemoveNetwork(_)) => tr("删除网络？"),
                Some(ConfirmAction::RemoveVolume(_)) => tr("删除数据卷？"),
                Some(ConfirmAction::Prune(_)) => tr("清理未使用资源？"),
                None => tr("确认操作"),
            };
            let mut confirmed = false;
            Self::dialog(ui, "confirm", title, |ui| {
                if let Some(ConfirmAction::Prune(target)) = &self.confirm {
                    ui.text(Self::prune_description(*target)).text_sm();
                }
                ui.text(tr("此操作不可撤销。")).muted();
                if let Some(items) = &blocked_items {
                    let theme = ui.theme();
                    ui.row()
                        .w_fill()
                        .items_start()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.danger.alpha(0.1))
                        .children(|ui| {
                            ui.icon(IconName::Error).size(15).text_color(theme.danger);
                            ui.column().w_fill().gap(6).children(|ui| {
                                ui.text(tf!(
                                    "该镜像有 {p0} 个子镜像，需先删除子镜像后才能删除此镜像。",
                                    p0 = items.len()
                                ))
                                .text_sm()
                                .text_color(theme.danger);
                                ui.text(tr("子镜像"))
                                    .text_sm()
                                    .font_medium()
                                    .text_color(theme.danger);
                                if let Some(child) = Self::image_link_list(ui, items) {
                                    clicked_child = Some(child);
                                }
                            });
                        });
                }
                if let Some(containers) = &blocked_containers {
                    let theme = ui.theme();
                    ui.row()
                        .w_fill()
                        .items_start()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.danger.alpha(0.1))
                        .children(|ui| {
                            ui.icon(IconName::Error).size(15).text_color(theme.danger);
                            ui.column().w_fill().gap(6).children(|ui| {
                                ui.text(tr(
                                    "该镜像被以下已停止的容器使用，无法直接删除。确认后将先删除这些容器，再删除镜像。",
                                ))
                                .text_sm()
                                .text_color(theme.danger);
                                ui.column().w_fill().gap(2).children(|ui| {
                                    for container in containers {
                                        ui.row().w_fill().items_center().gap(6).children(|ui| {
                                            ui.icon(IconName::Containers)
                                                .size(13)
                                                .text_color(theme.danger);
                                            ui.text(&container.name)
                                                .text_sm()
                                                .text_color(theme.danger)
                                                .truncate()
                                                .w_fill();
                                            ui.text(short_id(&container.id))
                                                .text_sm()
                                                .mono()
                                                .text_color(theme.danger);
                                        });
                                    }
                                });
                            });
                        });
                }
                if let Some(tags) = &remove_image_tags {
                    let theme = ui.theme();
                    ui.row()
                        .w_fill()
                        .items_start()
                        .gap(8)
                        .px(10)
                        .py(8)
                        .rounded(8)
                        .bg(theme.danger.alpha(0.1))
                        .children(|ui| {
                            ui.icon(IconName::Error).size(15).text_color(theme.danger);
                            ui.column().w_fill().gap(4).children(|ui| {
                                ui.text(tf!(
                                    "该镜像被多个标签引用，强制删除会同时移除它的全部 {p0} 个标签。",
                                    p0 = tags.len()
                                ))
                                .text_sm()
                                .text_color(theme.danger);
                                ui.column().w_fill().gap(2).children(|ui| {
                                    for tag in tags {
                                        ui.text(tag)
                                            .text_sm()
                                            .mono()
                                            .w(Sizing::Percent(1.0))
                                            .text_color(theme.danger);
                                    }
                                });
                            });
                        });
                }
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    let cancel = ui.button(tr("取消")).outline().response();
                    let accept_label = if blocked_containers.is_some() {
                        tr("一并删除")
                    } else {
                        tr("确认")
                    };
                    let accept = ui
                        .button(accept_label)
                        .danger()
                        .disabled(blocked_children.is_some())
                        .clicked();
                    if cancel.clicked() || accept {
                        ui.close_dialog("confirm");
                    } else if cancel.rect().w == 0.0 && ui.is_dialog_open("confirm") {
                        ui.focus(&cancel);
                    }
                    confirmed = accept;
                });
            });
            if clicked_child.is_some() {
                ui.close_dialog("confirm");
            }
            confirmed
        };
        if !ui.is_dialog_open("confirm") {
            let action = self.confirm.take();
            if confirmed && let Some(action) = action {
                let command = match action {
                    ConfirmAction::RemoveContainer { id, force } => {
                        let action = ContainerAction::Remove { force };
                        self.begin_action(&id, action.clone());
                        EngineCommand::ContainerAction { id, action }
                    }
                    ConfirmAction::RemoveImage { id, .. } => {
                        self.begin_removal(RemovalKey::Image(id.clone()));
                        EngineCommand::ImageAction {
                            id,
                            action: ImageAction::Remove {
                                force: remove_image_force,
                            },
                        }
                    }
                    ConfirmAction::RemoveImageWithContainers {
                        id,
                        force,
                        containers,
                    } => {
                        self.begin_removal(RemovalKey::Image(id.clone()));
                        EngineCommand::ImageAction {
                            id,
                            action: ImageAction::RemoveWithContainers {
                                force,
                                containers: containers
                                    .into_iter()
                                    .map(|container| container.id)
                                    .collect(),
                            },
                        }
                    }
                    ConfirmAction::RemoveNetwork(id) => {
                        self.begin_removal(RemovalKey::Network(id.clone()));
                        EngineCommand::RemoveNetwork(id)
                    }
                    ConfirmAction::RemoveVolume(name) => {
                        self.begin_removal(RemovalKey::Volume(name.clone()));
                        EngineCommand::RemoveVolume(name)
                    }
                    ConfirmAction::Prune(target) => EngineCommand::Prune(target),
                };
                self.send(command);
            }
        }
        if let Some(child) = clicked_child {
            self.select_image(&child);
        }
    }
}

impl App for CubicApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.system_theme.watch(ui.waker());
        self.apply_appearance(ui);
        self.ensure_engine(ui);
        if self.page != self.page_drawn {
            self.page_drawn = self.page;
            self.search.clear();
        }
        self.drain_events();
        if let Some(key) = self.dialog_request.take() {
            ui.open_dialog(key);
        }
        self.maybe_auto_refresh(ui);
        self.remember_window_size(ui);

        ui.menu_bar().children(|ui| {
            ui.menu(tr("操作")).children(|ui| {
                if ui.menu_item(tr("刷新全部")).clicked() {
                    self.refresh();
                }
                if ui.menu_item(tr("拉取镜像")).clicked() {
                    ui.open_dialog("pull-image");
                }
                if ui.menu_item(tr("新建容器")).clicked() {
                    self.send(EngineCommand::RefreshImages);
                    ui.open_dialog("create-container");
                }
            });
            ui.menu(tr("清理")).children(|ui| {
                if ui.menu_item(tr("清理无用资源")).clicked() {
                    self.confirm = Some(ConfirmAction::Prune(PruneTarget::All));
                    ui.open_dialog("confirm");
                }
            });
        });

        ui.row().fill().children(|ui| {
            self.sidebar(ui);
            ui.column().w_fill().h_fill().children(|ui| {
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

    fn image(
        id: &str,
        tags: &str,
        megabytes: u64,
        created: i64,
        containers: i64,
        parent: Option<&str>,
    ) -> ImageInfo {
        ImageInfo {
            id: short_id(id),
            tags: tags.to_owned(),
            created,
            size: megabytes * 1_000_000,
            containers,
            parent: parent.map(short_id),
            children: Vec::new(),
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
