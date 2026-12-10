//! CPUI user interface for dockerc.

use crate::config::{AppConfig, ThemeMode};
use crate::engine::EngineHandle;
use crate::models::*;
use cpui::{App, FileDialog, IconName, Ui};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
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

pub struct DockApp {
    config: AppConfig,
    engine: Option<EngineHandle>,
    events: Option<Receiver<EngineEvent>>,

    page: Page,
    search: String,
    show_all: bool,
    status: String,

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
}

impl Default for DockApp {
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
        }
    }
}

impl DockApp {
    fn ensure_engine(&mut self, ui: &mut Ui<'_>) {
        if self.engine.is_none() {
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

    fn save_config(&mut self) {
        if let Err(error) = self.config.save() {
            self.status = format!("保存设置失败：{error}");
        }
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
            .filter(|(_, item)| query.is_empty() || item.tags.to_lowercase().contains(&query))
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

    fn top_bar(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().gap(8).children(|ui| {
            ui.icon(IconName::Containers);
            ui.heading("DockRC");
            ui.text(format_args!("v0.1.0")).muted();
            ui.spacer();
            ui.text_input(&mut self.search)
                .placeholder("搜索当前列表（名称 / 镜像 / ID）")
                .w(280);
            if ui.button("刷新").icon(IconName::Refresh).clicked() {
                self.refresh();
            }
        });
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>) {
        ui.scroll().w(184).h_fill().children(|ui| {
            ui.column()
                .w(184)
                .h_fill()
                .min_h(420)
                .p(10)
                .gap(2)
                .children(|ui| {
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
                    ui.sidebar_item(&mut self.page, Page::Settings, "设置")
                        .icon(IconName::Settings);
                });
        });
    }

    fn status_bar(&self, ui: &mut Ui<'_>) {
        ui.row()
            .w_fill()
            .px(12)
            .py(6)
            .gap(12)
            .text_sm()
            .muted()
            .children(|ui| {
                ui.text(&self.status);
                ui.spacer();
                ui.text(format_args!(
                    "Engine {} · API {} · {}",
                    self.overview.version, self.overview.api_version, self.overview.os
                ));
            });
    }

    fn overview_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(16).gap(12).children(|ui| {
            ui.heading("Docker 概览");
            ui.grid(220).gap(12).children(|ui| {
                let cards = [
                    ("容器", self.overview.containers, IconName::Containers),
                    ("运行中", self.overview.running, IconName::Play),
                    ("暂停", self.overview.paused, IconName::Pause),
                    ("已停止", self.overview.stopped, IconName::Stop),
                    ("镜像", self.overview.images, IconName::Layers),
                ];
                for (label, value, icon) in cards {
                    ui.card().children(|ui| {
                        ui.row().w_fill().gap(8).children(|ui| {
                            ui.icon(icon);
                            ui.text(label).muted();
                        });
                        ui.title(value);
                    });
                }
            });

            ui.heading("引擎信息");
            ui.card().children(|ui| {
                for (key, value) in [
                    ("版本", self.overview.version.as_str()),
                    ("API", self.overview.api_version.as_str()),
                    ("操作系统", self.overview.os.as_str()),
                    ("内核", self.overview.kernel.as_str()),
                    ("存储驱动", self.overview.storage_driver.as_str()),
                ] {
                    ui.row().w_fill().gap(12).children(|ui| {
                        ui.text(key).muted().w(90);
                        ui.text(value);
                    });
                }
            });

            ui.row().w_fill().gap(8).children(|ui| {
                if ui.button("立即刷新").primary().clicked() {
                    self.refresh();
                }
                if ui.button("清理无用资源").danger().clicked() {
                    self.confirm = Some(ConfirmAction::Prune(PruneTarget::All));
                    ui.open_dialog("confirm");
                }
                if ui.button("容器").clicked() {
                    self.page = Page::Containers;
                }
                if ui.button("镜像").clicked() {
                    self.page = Page::Images;
                }
            });
        });
    }

    fn containers_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_containers();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_container);
        let rows = self.containers.clone();

        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("容器");
                ui.badge(format_args!("{} / {}", visible.len(), rows.len()));
                ui.spacer();
                if ui.checkbox(&mut self.show_all, "显示全部").changed() {
                    self.send(EngineCommand::RefreshContainers { all: self.show_all });
                }
                if ui.button("新建").icon(IconName::Plus).clicked() {
                    ui.open_dialog("create-container");
                }
            });

            ui.row().w_fill().gap(6).children(|ui| {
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
                if ui
                    .button("删除")
                    .icon(IconName::Trash)
                    .danger()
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

            let columns = [
                cpui::TableColumn::new("名称").w(180),
                cpui::TableColumn::new("镜像").w_fill(),
                cpui::TableColumn::new("状态").w(110),
                cpui::TableColumn::new("端口").w(180),
                cpui::TableColumn::new("创建").w(110),
                cpui::TableColumn::new("ID").w(110),
            ];
            ui.table(&columns, visible.len())
                .h_fill()
                .selected(&mut selected)
                .show(|row, index| {
                    let item = &rows[visible[index]];
                    row.text(&item.name);
                    row.text(&item.image).muted();
                    row.text(&item.state);
                    row.text(&item.ports).muted();
                    row.text(relative_time(item.created)).muted();
                    row.text(short_id(&item.id)).muted();
                });
            self.selected_container = selected.and_then(|index| visible.get(index).copied());
        });
    }

    fn images_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_images();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_image);
        let rows = self.images.clone();

        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("镜像");
                ui.badge(format_args!("{}", rows.len()));
                ui.spacer();
                if ui.button("拉取").icon(IconName::DownloadLine).clicked() {
                    ui.open_dialog("pull-image");
                }
                if ui
                    .button("详情")
                    .icon(IconName::Info)
                    .disabled(self.selected_image.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_image() {
                        self.open_detail(DetailTarget::Image(item.id.clone()));
                    }
                }
                if ui
                    .button("打标签")
                    .icon(IconName::Edit)
                    .disabled(self.selected_image.is_none())
                    .clicked()
                {
                    ui.open_dialog("tag-image");
                }
                if ui
                    .button("删除")
                    .icon(IconName::Trash)
                    .danger()
                    .disabled(self.selected_image.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_image() {
                        self.confirm = Some(ConfirmAction::RemoveImage {
                            id: item.id.clone(),
                            force: false,
                        });
                        ui.open_dialog("confirm");
                    }
                }
                if ui.button("清理").danger().clicked() {
                    self.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                    ui.open_dialog("confirm");
                }
            });

            let columns = [
                cpui::TableColumn::new("标签").w_fill(),
                cpui::TableColumn::new("ID").w(110),
                cpui::TableColumn::new("大小").w(100),
                cpui::TableColumn::new("容器").w(70),
                cpui::TableColumn::new("创建").w(110),
            ];
            ui.table(&columns, visible.len())
                .h_fill()
                .selected(&mut selected)
                .show(|row, index| {
                    let item = &rows[visible[index]];
                    row.text(&item.tags);
                    row.text(&item.id).muted();
                    row.text(human_bytes(item.size));
                    row.text(item.containers);
                    row.text(relative_time(item.created)).muted();
                });
            self.selected_image = selected.and_then(|index| visible.get(index).copied());
        });
    }

    fn networks_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_networks();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_network);
        let rows = self.networks.clone();

        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("网络");
                ui.spacer();
                if ui.button("新建").icon(IconName::Plus).clicked() {
                    ui.open_dialog("create-network");
                }
                if ui
                    .button("接入容器")
                    .icon(IconName::ArrowRight)
                    .disabled(self.selected_network.is_none())
                    .clicked()
                {
                    ui.open_dialog("connect-network");
                }
                if ui
                    .button("详情")
                    .icon(IconName::Info)
                    .disabled(self.selected_network.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_network() {
                        self.open_detail(DetailTarget::Network(item.id.clone()));
                    }
                }
                if ui
                    .button("删除")
                    .icon(IconName::Trash)
                    .danger()
                    .disabled(self.selected_network.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_network() {
                        self.confirm = Some(ConfirmAction::RemoveNetwork(item.name.clone()));
                        ui.open_dialog("confirm");
                    }
                }
            });

            let columns = [
                cpui::TableColumn::new("名称").w_fill(),
                cpui::TableColumn::new("驱动").w(110),
                cpui::TableColumn::new("作用域").w(90),
                cpui::TableColumn::new("子网").w(180),
                cpui::TableColumn::new("ID").w(110),
            ];
            ui.table(&columns, visible.len())
                .h_fill()
                .selected(&mut selected)
                .show(|row, index| {
                    let item = &rows[visible[index]];
                    row.text(&item.name);
                    row.text(&item.driver).muted();
                    row.text(&item.scope).muted();
                    row.text(&item.subnet).muted();
                    row.text(short_id(&item.id)).muted();
                });
            self.selected_network = selected.and_then(|index| visible.get(index).copied());
        });
    }

    fn volumes_page(&mut self, ui: &mut Ui<'_>) {
        let visible = self.visible_volumes();
        let mut selected = visible
            .iter()
            .position(|&index| Some(index) == self.selected_volume);
        let rows = self.volumes.clone();

        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("数据卷");
                ui.spacer();
                if ui.button("新建").icon(IconName::Plus).clicked() {
                    ui.open_dialog("create-volume");
                }
                if ui
                    .button("详情")
                    .icon(IconName::Info)
                    .disabled(self.selected_volume.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_volume() {
                        self.open_detail(DetailTarget::Volume(item.name.clone()));
                    }
                }
                if ui
                    .button("删除")
                    .icon(IconName::Trash)
                    .danger()
                    .disabled(self.selected_volume.is_none())
                    .clicked()
                {
                    if let Some(item) = self.selected_volume() {
                        self.confirm = Some(ConfirmAction::RemoveVolume(item.name.clone()));
                        ui.open_dialog("confirm");
                    }
                }
            });

            let columns = [
                cpui::TableColumn::new("名称").w(220),
                cpui::TableColumn::new("驱动").w(100),
                cpui::TableColumn::new("挂载点").w_fill(),
                cpui::TableColumn::new("作用域").w(90),
            ];
            ui.table(&columns, visible.len())
                .h_fill()
                .selected(&mut selected)
                .show(|row, index| {
                    let item = &rows[visible[index]];
                    row.text(&item.name);
                    row.text(&item.driver).muted();
                    row.text(&item.mountpoint).muted();
                    row.text(&item.scope).muted();
                });
            self.selected_volume = selected.and_then(|index| visible.get(index).copied());
        });
    }

    fn compose_page(&mut self, ui: &mut Ui<'_>) {
        let rows = self.compose_projects.clone();
        let mut selected = self.selected_compose;
        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("Compose");
                ui.spacer();
                if ui.button("刷新项目").icon(IconName::Refresh).clicked() {
                    self.send(EngineCommand::ComposeList);
                }
            });

            ui.row().w_fill().gap(8).children(|ui| {
                ui.text("项目目录").w(70);
                ui.text_input(&mut self.config.compose_dir)
                    .placeholder("/path/to/compose/project");
                if ui.button("选择").clicked() {
                    ui.show_file_dialog("compose-dir", FileDialog::open_folder());
                }
            });
            if let Some(paths) = ui.file_dialog_result("compose-dir") {
                if let Some(path) = paths.first() {
                    self.config.compose_dir = path.to_string_lossy().into_owned();
                    self.save_config();
                }
            }

            ui.row().w_fill().gap(8).children(|ui| {
                let dir = self.config.compose_dir.clone();
                let enabled = !dir.trim().is_empty();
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
                ui.text("日志行数").w(70);
                ui.text_input(&mut self.compose_logs_tail).w(90);
                let dir = self.config.compose_dir.clone();
                if ui
                    .button("日志")
                    .icon(IconName::FileText)
                    .disabled(dir.trim().is_empty())
                    .clicked()
                {
                    self.send(EngineCommand::ComposeAction {
                        dir: dir.clone(),
                        action: ComposeAction::Logs {
                            tail: self.compose_logs_tail.clone(),
                        },
                    });
                }
                if ui.button("PS").disabled(dir.trim().is_empty()).clicked() {
                    self.send(EngineCommand::ComposeAction {
                        dir: dir.clone(),
                        action: ComposeAction::Ps,
                    });
                }
                if ui.button("配置").disabled(dir.trim().is_empty()).clicked() {
                    self.send(EngineCommand::ComposeAction {
                        dir: dir.clone(),
                        action: ComposeAction::Config,
                    });
                }
            });

            let columns = [
                cpui::TableColumn::new("项目").w(200),
                cpui::TableColumn::new("状态").w_fill(),
                cpui::TableColumn::new("配置文件").w(320),
                cpui::TableColumn::new("工作目录").w(320),
            ];
            ui.table(&columns, rows.len())
                .h(220)
                .selected(&mut selected)
                .show(|row, index| {
                    let item = &rows[index];
                    row.text(&item.name);
                    row.text(&item.status);
                    row.text(&item.config_files).muted();
                    row.text(&item.working_dir).muted();
                });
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
            ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                for (title, text, ok) in &outputs {
                    ui.card().children(|ui| {
                        ui.row().gap(8).children(|ui| {
                            ui.text(title).font_bold();
                            ui.badge(if *ok { "成功" } else { "失败" });
                        });
                        ui.text(text).mono();
                    });
                }
            });
        });
    }

    fn build_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.heading("从 Dockerfile 构建镜像");
            ui.row().w_fill().gap(8).children(|ui| {
                ui.text("构建上下文").w(90);
                ui.text_input(&mut self.config.build_context)
                    .placeholder("/path/to/project");
                if ui.button("选择").clicked() {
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
                ui.text("镜像标签").w(90);
                ui.text_input(&mut self.config.build_tag)
                    .placeholder("my/app:latest");
                ui.text("Dockerfile").w(90);
                ui.text_input(&mut self.build_dockerfile)
                    .placeholder("Dockerfile");
            });
            ui.row().w_fill().gap(8).children(|ui| {
                ui.checkbox(&mut self.build_no_cache, "不使用缓存");
                let ready = !self.config.build_context.trim().is_empty();
                if ui.button("开始构建").primary().disabled(!ready).clicked() {
                    self.save_config();
                    self.send(EngineCommand::BuildImage(BuildImageParams {
                        context: self.config.build_context.clone(),
                        dockerfile: self.build_dockerfile.clone(),
                        tag: self.config.build_tag.clone(),
                        no_cache: self.build_no_cache,
                    }));
                }
                ui.text("上下文会打包为 tar 发送给 Docker daemon，并遵循 .dockerignore。")
                    .muted();
            });

            ui.heading("构建输出");
            let outputs: Vec<(String, String, bool)> = self
                .task_outputs
                .iter()
                .filter(|(title, _, _)| title.starts_with("构建镜像"))
                .cloned()
                .collect();
            ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
                for (title, text, ok) in &outputs {
                    ui.card().children(|ui| {
                        ui.row().gap(8).children(|ui| {
                            ui.text(title).font_bold();
                            ui.badge(if *ok { "成功" } else { "失败" });
                        });
                        ui.text(text).mono();
                    });
                }
            });
        });
    }

    fn events_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().h_fill().p(16).gap(10).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading("实时事件");
                ui.spacer();
                ui.text("来自 Docker daemon 的 events 流").muted();
            });
            let events = self.daemon_events.clone();
            ui.list(events.len()).h_fill().show(|ui, index| {
                ui.text(&events[index]).mono();
            });
        });
    }

    fn settings_page(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(16).gap(12).children(|ui| {
            ui.heading("设置与维护");
            ui.card().children(|ui| {
                ui.text("外观").font_bold();
                ui.text("自动模式跟随操作系统主题；切换后立即生效并保存。")
                    .muted();
                let mut theme_changed = false;
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text("主题").w(60);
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
            });
            ui.card().children(|ui| {
                ui.text("连接方式").font_bold();
                ui.text("默认读取 DOCKER_HOST、当前上下文与本机 socket / named pipe。")
                    .muted();
                ui.text(format_args!("当前状态：{}", self.status));
            });
            ui.card().children(|ui| {
                ui.text("清理资源").font_bold();
                ui.text("清理未使用的容器、镜像、网络和数据卷，不会删除正在使用的资源。")
                    .muted();
                ui.row().gap(8).children(|ui| {
                    if ui.button("清理容器").danger().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Containers));
                        ui.open_dialog("confirm");
                    }
                    if ui.button("清理镜像").danger().clicked() {
                        self.confirm = Some(ConfirmAction::Prune(PruneTarget::Images));
                        ui.open_dialog("confirm");
                    }
                    if ui.button("清理网络").danger().clicked() {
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
                        ui.text("CPU").w(40);
                        ui.number_input(&mut self.create_container.nano_cpus, 0..=8_000_000_000);
                        ui.text("nano CPUs").muted();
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

impl App for DockApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.ensure_engine(ui);
        self.drain_events();
        self.maybe_auto_refresh();

        ui.menu_bar().children(|ui| {
            ui.menu("操作").children(|ui| {
                if ui.menu_item("刷新全部").clicked() {
                    self.refresh();
                }
                if ui.menu_item("拉取镜像").clicked() {
                    ui.open_dialog("pull-image");
                }
                if ui.menu_item("新建容器").clicked() {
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
                self.top_bar(ui);
                ui.separator();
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
