//! Docker worker: owns the bollard client and a Tokio runtime, talks to CPUI through channels.

use crate::models::*;
use bollard::Docker;
use bollard::body_full;
use bollard::container::LogOutput;
use bollard::exec::{CreateExecOptions, StartExecOptions, StartExecResults};
use bollard::models::{
    ContainerCreateBody, ContainerSummary, HostConfig, Network as DockerNetwork,
    NetworkConnectRequest, NetworkCreateRequest, NetworkDisconnectRequest, RestartPolicy,
    RestartPolicyNameEnum, Volume as DockerVolume,
};
use bollard::query_parameters::{
    BuildImageOptionsBuilder, CreateContainerOptionsBuilder, CreateImageOptionsBuilder,
    ListContainersOptionsBuilder, ListImagesOptionsBuilder, LogsOptionsBuilder,
    RemoveContainerOptionsBuilder, RemoveImageOptionsBuilder, RemoveVolumeOptionsBuilder,
    RenameContainerOptionsBuilder, StatsOptionsBuilder, TagImageOptionsBuilder,
};
use bytes::Bytes;
use cpui::Waker;
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command as ProcessCommand;
use std::sync::{Arc, Mutex, mpsc};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::runtime::Builder;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::task::JoinHandle;

type EventSender = mpsc::Sender<EngineEvent>;

#[derive(Clone)]
pub struct EngineHandle {
    tx: tokio_mpsc::UnboundedSender<EngineCommand>,
}

impl EngineHandle {
    pub fn start(waker: Waker) -> (Self, mpsc::Receiver<EngineEvent>) {
        let (tx, rx) = tokio_mpsc::unbounded_channel();
        let (event_tx, event_rx) = mpsc::channel();
        let waker = Arc::new(waker);

        std::thread::Builder::new()
            .name("dockerc-engine".to_owned())
            .spawn(move || {
                let runtime = match Builder::new_current_thread().enable_all().build() {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        emit(&event_tx, &waker, EngineEvent::Error(error.to_string()));
                        return;
                    }
                };
                runtime.block_on(run(rx, event_tx, waker));
            })
            .expect("failed to start Docker worker thread");

        (Self { tx }, event_rx)
    }

    pub fn send(&self, command: EngineCommand) {
        if self.tx.send(command).is_err() {
            // The worker is gone; the UI shows the last error from the channel.
        }
    }
}

fn emit(sender: &EventSender, waker: &Waker, event: EngineEvent) {
    let _ = sender.send(event);
    waker.wake();
}

fn error_event(sender: &EventSender, waker: &Waker, context: &str, error: impl std::fmt::Display) {
    emit(
        sender,
        waker,
        EngineEvent::Error(format!("{context}: {error}")),
    );
}

async fn run(
    mut commands: tokio_mpsc::UnboundedReceiver<EngineCommand>,
    events: EventSender,
    waker: Arc<Waker>,
) {
    let docker = match Docker::connect_with_defaults() {
        Ok(docker) => Arc::new(docker),
        Err(error) => {
            error_event(&events, &waker, "连接 Docker 失败", error);
            return;
        }
    };

    emit(
        &events,
        &waker,
        EngineEvent::Status("已连接 Docker daemon".to_owned()),
    );

    let mut streams: HashMap<String, JoinHandle<()>> = HashMap::new();
    let mut executors: HashMap<String, Pin<Box<dyn AsyncWrite + Send>>> = HashMap::new();
    let shared_streams = Arc::new(Mutex::new(HashMap::<String, ()>::new()));

    // Daemon event stream drives background refreshes.
    {
        let docker = docker.clone();
        let events = events.clone();
        let waker = waker.clone();
        let guard = shared_streams.clone();
        let handle = tokio::spawn(async move {
            guard.lock().unwrap().insert("daemon-events".to_owned(), ());
            let stream = docker.events(None);
            tokio::pin!(stream);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(event) => {
                        let typ = event.typ.map(|v| v.to_string()).unwrap_or_default();
                        let name = event
                            .actor
                            .and_then(|a| a.attributes)
                            .and_then(|m| m.get("name").cloned())
                            .unwrap_or_default();
                        let action = event.action.unwrap_or_default();
                        if !typ.is_empty() && !action.is_empty() {
                            emit(
                                &events,
                                &waker,
                                EngineEvent::DaemonEvent(format!("{typ} · {name} · {action}")),
                            );
                        }
                    }
                    Err(error) => {
                        error_event(&events, &waker, "事件流", error);
                        break;
                    }
                }
            }
            guard.lock().unwrap().remove("daemon-events");
        });
        streams.insert("daemon-events".to_owned(), handle);
    }

    refresh_all(&docker, true, &events, &waker).await;

    while let Some(command) = commands.recv().await {
        match command {
            EngineCommand::RefreshAll { all_containers } => {
                refresh_all(&docker, all_containers, &events, &waker).await;
            }
            EngineCommand::RefreshContainers { all } => {
                refresh_containers(&docker, all, &events, &waker).await;
            }
            EngineCommand::RefreshImages => refresh_images(&docker, &events, &waker).await,
            EngineCommand::RefreshNetworks => refresh_networks(&docker, &events, &waker).await,
            EngineCommand::RefreshVolumes => refresh_volumes(&docker, &events, &waker).await,
            EngineCommand::InspectContainer(id) => {
                match docker.inspect_container(&id, None).await {
                    Ok(detail) => {
                        if let Ok(value) = serde_json::to_value(detail) {
                            emit(
                                &events,
                                &waker,
                                EngineEvent::Detail {
                                    key: format!("container:{id}"),
                                    value,
                                },
                            );
                        }
                    }
                    Err(error) => error_event(&events, &waker, "检查容器", error),
                }
            }
            EngineCommand::InspectNetwork(id) => match docker
                .inspect_network(
                    &id,
                    None::<bollard::query_parameters::InspectNetworkOptions>,
                )
                .await
            {
                Ok(detail) => {
                    if let Ok(value) = serde_json::to_value(detail) {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Detail {
                                key: format!("network:{id}"),
                                value,
                            },
                        );
                    }
                }
                Err(error) => error_event(&events, &waker, "检查网络", error),
            },
            EngineCommand::InspectVolume(id) => match docker.inspect_volume(&id).await {
                Ok(detail) => {
                    if let Ok(value) = serde_json::to_value(detail) {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Detail {
                                key: format!("volume:{id}"),
                                value,
                            },
                        );
                    }
                }
                Err(error) => error_event(&events, &waker, "检查数据卷", error),
            },
            EngineCommand::InspectImage(id) => match docker
                .inspect_image(&id, None::<bollard::query_parameters::InspectImageOptions>)
                .await
            {
                Ok(detail) => {
                    if let Ok(value) = serde_json::to_value(detail) {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Detail {
                                key: format!("image:{id}"),
                                value,
                            },
                        );
                    }
                }
                Err(error) => error_event(&events, &waker, "检查镜像", error),
            },
            EngineCommand::ContainerAction { id, action } => {
                let result = match action {
                    ContainerAction::Start => docker.start_container(&id, None).await.map(|_| ()),
                    ContainerAction::Stop => docker.stop_container(&id, None).await.map(|_| ()),
                    ContainerAction::Restart => {
                        docker.restart_container(&id, None).await.map(|_| ())
                    }
                    ContainerAction::Pause => docker.pause_container(&id).await,
                    ContainerAction::Unpause => docker.unpause_container(&id).await,
                    ContainerAction::Kill => docker.kill_container(&id, None).await,
                    ContainerAction::Remove { force } => {
                        let options = RemoveContainerOptionsBuilder::default()
                            .force(force)
                            .v(true)
                            .build();
                        docker.remove_container(&id, Some(options)).await
                    }
                    ContainerAction::Rename { name } => {
                        let options = RenameContainerOptionsBuilder::default().name(&name).build();
                        docker.rename_container(&id, options).await
                    }
                };
                match result {
                    Ok(()) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("容器操作完成：{id}")),
                        );
                        refresh_containers(&docker, true, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "容器操作失败", error),
                }
            }
            EngineCommand::ImageAction { id, action } => {
                let result = match action {
                    ImageAction::Remove { force } => {
                        let options = RemoveImageOptionsBuilder::default().force(force).build();
                        docker
                            .remove_image(&id, Some(options), None)
                            .await
                            .map(|_| ())
                    }
                    ImageAction::Tag { repository, tag } => {
                        let options = TagImageOptionsBuilder::default()
                            .repo(&repository)
                            .tag(&tag)
                            .build();
                        docker.tag_image(&id, Some(options)).await
                    }
                };
                match result {
                    Ok(()) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status("镜像操作完成".to_owned()),
                        );
                        refresh_images(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "镜像操作失败", error),
                }
            }
            EngineCommand::CreateContainer(params) => {
                match create_container(&docker, params).await {
                    Ok(id) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("容器已创建：{}", short_id(&id))),
                        );
                        refresh_containers(&docker, true, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "创建容器失败", error),
                }
            }
            EngineCommand::PullImage(reference) => {
                let options = CreateImageOptionsBuilder::default()
                    .from_image(&reference)
                    .build();
                let mut stream = docker.create_image(Some(options), None, None);
                let mut last_status = String::new();
                while let Some(item) = stream.next().await {
                    match item {
                        Ok(info) => {
                            let status = info.status.unwrap_or_default();
                            if !status.is_empty() && status != last_status {
                                last_status = status.clone();
                                emit(&events, &waker, EngineEvent::Status(status));
                            }
                        }
                        Err(error) => {
                            error_event(&events, &waker, "拉取镜像失败", error);
                            break;
                        }
                    }
                }
                emit(
                    &events,
                    &waker,
                    EngineEvent::Status(format!("拉取完成：{reference}")),
                );
                refresh_images(&docker, &events, &waker).await;
            }
            EngineCommand::BuildImage(params) => {
                let title = format!("构建镜像 {}", params.tag.trim());
                let mut output = String::new();
                let mut ok = true;
                let archive = match build_context_archive(&params) {
                    Ok(archive) => archive,
                    Err(error) => {
                        error_event(&events, &waker, &title, error);
                        ok = false;
                        Vec::new()
                    }
                };
                if ok {
                    let mut options = BuildImageOptionsBuilder::default()
                        .dockerfile(if params.dockerfile.trim().is_empty() {
                            "Dockerfile"
                        } else {
                            params.dockerfile.trim()
                        })
                        .nocache(params.no_cache)
                        .rm(true)
                        .forcerm(true);
                    if !params.tag.trim().is_empty() {
                        options = options.t(params.tag.trim());
                    }
                    let mut stream = docker.build_image(
                        options.build(),
                        None,
                        Some(body_full(Bytes::from(archive))),
                    );
                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(info) => {
                                if let Some(stream) = info.stream {
                                    output.push_str(&stream);
                                }
                                if let Some(status) = info.status {
                                    output.push_str(&status);
                                    output.push('\n');
                                }
                                if let Some(detail) = info.error_detail {
                                    output.push_str(&detail.message.unwrap_or_default());
                                    output.push('\n');
                                    ok = false;
                                }
                            }
                            Err(error) => {
                                output.push_str(&error.to_string());
                                output.push('\n');
                                ok = false;
                                break;
                            }
                        }
                    }
                }
                emit(
                    &events,
                    &waker,
                    EngineEvent::TaskOutput {
                        title: title.clone(),
                        text: output,
                        ok,
                    },
                );
                if ok {
                    emit(
                        &events,
                        &waker,
                        EngineEvent::Status(format!("{title} 完成")),
                    );
                    refresh_images(&docker, &events, &waker).await;
                }
            }
            EngineCommand::ComposeList => {
                match run_compose(&["compose", "ls", "--format", "json"], None) {
                    Ok((_, text)) => {
                        let projects = parse_compose_projects(&text);
                        emit(&events, &waker, EngineEvent::ComposeProjects(projects));
                    }
                    Err(error) => error_event(&events, &waker, "读取 Compose 项目", error),
                }
            }
            EngineCommand::ComposeAction { dir, action } => {
                let title = format!("Compose {}", compose_action_name(&action));
                let (args, cwd): (Vec<String>, String) = match action {
                    ComposeAction::Up { build } => {
                        let mut args = vec!["compose".to_owned(), "up".to_owned(), "-d".to_owned()];
                        if build {
                            args.push("--build".to_owned());
                        }
                        (args, dir)
                    }
                    ComposeAction::Down { volumes } => {
                        let mut args = vec!["compose".to_owned(), "down".to_owned()];
                        if volumes {
                            args.push("-v".to_owned());
                        }
                        (args, dir)
                    }
                    ComposeAction::Restart => {
                        (vec!["compose".to_owned(), "restart".to_owned()], dir)
                    }
                    ComposeAction::Logs { tail } => (
                        vec![
                            "compose".to_owned(),
                            "logs".to_owned(),
                            "--tail".to_owned(),
                            tail,
                        ],
                        dir,
                    ),
                    ComposeAction::Ps => (vec!["compose".to_owned(), "ps".to_owned()], dir),
                    ComposeAction::Pull => (vec!["compose".to_owned(), "pull".to_owned()], dir),
                    ComposeAction::Config => (vec!["compose".to_owned(), "config".to_owned()], dir),
                };
                let args_ref: Vec<&str> = args.iter().map(String::as_str).collect();
                match run_compose(&args_ref, Some(&cwd)) {
                    Ok((ok, text)) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::TaskOutput {
                                title: title.clone(),
                                text,
                                ok,
                            },
                        );
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("{title} 完成")),
                        );
                    }
                    Err(error) => {
                        error_event(&events, &waker, &title, error.clone());
                        emit(
                            &events,
                            &waker,
                            EngineEvent::TaskOutput {
                                title,
                                text: error,
                                ok: false,
                            },
                        );
                    }
                }
                if let Ok((_, text)) = run_compose(&["compose", "ls", "--format", "json"], None) {
                    emit(
                        &events,
                        &waker,
                        EngineEvent::ComposeProjects(parse_compose_projects(&text)),
                    );
                }
            }
            EngineCommand::CreateNetwork { name, driver } => {
                let config = NetworkCreateRequest {
                    name: name.clone(),
                    driver: Some(driver),
                    ..Default::default()
                };
                match docker.create_network(config).await {
                    Ok(_) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("网络已创建：{name}")),
                        );
                        refresh_networks(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "创建网络失败", error),
                }
            }
            EngineCommand::RemoveNetwork(name) => match docker.remove_network(&name).await {
                Ok(()) => {
                    emit(
                        &events,
                        &waker,
                        EngineEvent::Status(format!("网络已删除：{name}")),
                    );
                    refresh_networks(&docker, &events, &waker).await;
                }
                Err(error) => error_event(&events, &waker, "删除网络失败", error),
            },
            EngineCommand::ConnectNetwork { network, container } => {
                let config = NetworkConnectRequest {
                    container: container.clone(),
                    endpoint_config: None,
                };
                match docker.connect_network(&network, config).await {
                    Ok(()) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status("容器已接入网络".to_owned()),
                        );
                        refresh_networks(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "接入网络失败", error),
                }
            }
            EngineCommand::DisconnectNetwork { network, container } => {
                let config = NetworkDisconnectRequest {
                    container: container.clone(),
                    force: Some(true),
                };
                match docker.disconnect_network(&network, config).await {
                    Ok(()) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status("容器已断开网络".to_owned()),
                        );
                        refresh_networks(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "断开网络失败", error),
                }
            }
            EngineCommand::CreateVolume { name, driver } => {
                let config = bollard::models::VolumeCreateRequest {
                    name: Some(name.clone()),
                    driver: Some(driver),
                    ..Default::default()
                };
                match docker.create_volume(config).await {
                    Ok(_) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("数据卷已创建：{name}")),
                        );
                        refresh_volumes(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "创建数据卷失败", error),
                }
            }
            EngineCommand::RemoveVolume(name) => {
                let options = RemoveVolumeOptionsBuilder::default().force(true).build();
                match docker.remove_volume(&name, Some(options)).await {
                    Ok(()) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!("数据卷已删除：{name}")),
                        );
                        refresh_volumes(&docker, &events, &waker).await;
                    }
                    Err(error) => error_event(&events, &waker, "删除数据卷失败", error),
                }
            }
            EngineCommand::Prune(target) => {
                let result: Result<Value, bollard::errors::Error> = match target {
                    PruneTarget::Containers => docker
                        .prune_containers(None)
                        .await
                        .map(|r| serde_json::to_value(r).unwrap_or(json!({}))),
                    PruneTarget::Images => docker
                        .prune_images(None::<bollard::query_parameters::PruneImagesOptions>)
                        .await
                        .map(|r| serde_json::to_value(r).unwrap_or(json!({}))),
                    PruneTarget::Networks => docker
                        .prune_networks(None)
                        .await
                        .map(|r| serde_json::to_value(r).unwrap_or(json!({}))),
                    PruneTarget::Volumes => docker
                        .prune_volumes(None::<bollard::query_parameters::PruneVolumesOptions>)
                        .await
                        .map(|r| serde_json::to_value(r).unwrap_or(json!({}))),
                    PruneTarget::All => {
                        let mut report = serde_json::Map::new();
                        match docker.prune_containers(None).await {
                            Ok(value) => {
                                report.insert("containers".to_owned(), json!(value));
                            }
                            Err(error) => error_event(&events, &waker, "清理容器", error),
                        }
                        match docker
                            .prune_images(None::<bollard::query_parameters::PruneImagesOptions>)
                            .await
                        {
                            Ok(value) => {
                                report.insert("images".to_owned(), json!(value));
                            }
                            Err(error) => error_event(&events, &waker, "清理镜像", error),
                        }
                        match docker.prune_networks(None).await {
                            Ok(value) => {
                                report.insert("networks".to_owned(), json!(value));
                            }
                            Err(error) => error_event(&events, &waker, "清理网络", error),
                        }
                        match docker
                            .prune_volumes(None::<bollard::query_parameters::PruneVolumesOptions>)
                            .await
                        {
                            Ok(value) => {
                                report.insert("volumes".to_owned(), json!(value));
                            }
                            Err(error) => error_event(&events, &waker, "清理数据卷", error),
                        }
                        Ok(Value::Object(report))
                    }
                };
                match result {
                    Ok(value) => {
                        let reclaimed = value
                            .get("SpaceReclaimed")
                            .and_then(Value::as_i64)
                            .unwrap_or(0);
                        emit(
                            &events,
                            &waker,
                            EngineEvent::Status(format!(
                                "清理完成，释放 {}",
                                human_bytes(reclaimed.max(0) as u64)
                            )),
                        );
                    }
                    Err(error) => error_event(&events, &waker, "清理失败", error),
                }
                refresh_all(&docker, true, &events, &waker).await;
            }
            EngineCommand::StartLogs(id) => {
                let key = format!("logs:{id}");
                if streams.contains_key(&key) {
                    continue;
                }
                let docker = docker.clone();
                let events = events.clone();
                let waker = waker.clone();
                let stream_id = id.clone();
                let options = LogsOptionsBuilder::default()
                    .follow(true)
                    .stdout(true)
                    .stderr(true)
                    .timestamps(false)
                    .tail("300")
                    .build();
                let handle = tokio::spawn(async move {
                    let mut stream = docker.logs(&stream_id, Some(options));
                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(output) => {
                                let (stream, text) = match output {
                                    LogOutput::StdErr { message } => (
                                        LogStream::StdErr,
                                        String::from_utf8_lossy(&message).into_owned(),
                                    ),
                                    LogOutput::StdOut { message }
                                    | LogOutput::Console { message } => (
                                        LogStream::StdOut,
                                        String::from_utf8_lossy(&message).into_owned(),
                                    ),
                                    LogOutput::StdIn { message } => (
                                        LogStream::System,
                                        String::from_utf8_lossy(&message).into_owned(),
                                    ),
                                };
                                emit(
                                    &events,
                                    &waker,
                                    EngineEvent::Logs {
                                        id: stream_id.clone(),
                                        chunk: LogChunk { stream, text },
                                    },
                                );
                            }
                            Err(error) => {
                                error_event(&events, &waker, "日志流", error);
                                break;
                            }
                        }
                    }
                    emit(
                        &events,
                        &waker,
                        EngineEvent::StreamClosed(format!("logs:{stream_id}")),
                    );
                });
                streams.insert(key, handle);
            }
            EngineCommand::StopLogs(id) => {
                if let Some(handle) = streams.remove(&format!("logs:{id}")) {
                    handle.abort();
                }
            }
            EngineCommand::StartStats(id) => {
                let key = format!("stats:{id}");
                if streams.contains_key(&key) {
                    continue;
                }
                let docker = docker.clone();
                let events = events.clone();
                let waker = waker.clone();
                let stream_id = id.clone();
                let options = StatsOptionsBuilder::default().stream(true).build();
                let handle = tokio::spawn(async move {
                    let mut stream = docker.stats(&stream_id, Some(options));
                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(stats) => {
                                emit(
                                    &events,
                                    &waker,
                                    EngineEvent::Stats {
                                        id: stream_id.clone(),
                                        sample: stats_sample(&stats),
                                    },
                                );
                            }
                            Err(error) => {
                                error_event(&events, &waker, "统计流", error);
                                break;
                            }
                        }
                    }
                    emit(
                        &events,
                        &waker,
                        EngineEvent::StreamClosed(format!("stats:{stream_id}")),
                    );
                });
                streams.insert(key, handle);
            }
            EngineCommand::StopStats(id) => {
                if let Some(handle) = streams.remove(&format!("stats:{id}")) {
                    handle.abort();
                }
            }
            EngineCommand::StartExec { container, command } => {
                let key = format!("exec:{container}");
                if streams.contains_key(&key) {
                    if let Some(input) = executors.get_mut(&container) {
                        let _ = input.write_all(&[3u8]).await;
                    }
                    continue;
                }
                let config = CreateExecOptions {
                    attach_stdin: Some(true),
                    attach_stdout: Some(true),
                    attach_stderr: Some(true),
                    tty: Some(false),
                    cmd: Some(split_args(&command)),
                    ..Default::default()
                };
                match docker.create_exec(&container, config).await {
                    Ok(result) => {
                        emit(
                            &events,
                            &waker,
                            EngineEvent::ExecReady {
                                container: container.clone(),
                                exec_id: result.id.clone(),
                            },
                        );
                        match docker
                            .start_exec(&result.id, Some(StartExecOptions::default()))
                            .await
                        {
                            Ok(StartExecResults::Attached { mut output, input }) => {
                                executors.insert(container.clone(), input);
                                let events = events.clone();
                                let waker = waker.clone();
                                let exec_container = container.clone();
                                let handle = tokio::spawn(async move {
                                    while let Some(item) = output.next().await {
                                        let text = match item {
                                            Ok(log) => match log {
                                                LogOutput::StdErr { message }
                                                | LogOutput::StdOut { message }
                                                | LogOutput::Console { message }
                                                | LogOutput::StdIn { message } => {
                                                    String::from_utf8_lossy(&message).into_owned()
                                                }
                                            },
                                            Err(error) => {
                                                error_event(&events, &waker, "exec 输出", error);
                                                break;
                                            }
                                        };
                                        emit(
                                            &events,
                                            &waker,
                                            EngineEvent::ExecOutput {
                                                container: exec_container.clone(),
                                                text,
                                            },
                                        );
                                    }
                                    emit(
                                        &events,
                                        &waker,
                                        EngineEvent::StreamClosed(format!("exec:{exec_container}")),
                                    );
                                });
                                streams.insert(key, handle);
                            }
                            Ok(StartExecResults::Detached) => {
                                emit(
                                    &events,
                                    &waker,
                                    EngineEvent::Status("exec 已分离运行".to_owned()),
                                );
                            }
                            Err(error) => error_event(&events, &waker, "启动 exec 失败", error),
                        }
                    }
                    Err(error) => error_event(&events, &waker, "创建 exec 失败", error),
                }
            }
            EngineCommand::SendExec { container, line } => {
                if let Some(input) = executors.get_mut(&container) {
                    let mut payload = line.into_bytes();
                    payload.push(b'\n');
                    if let Err(error) = input.write_all(&payload).await {
                        error_event(&events, &waker, "写入终端", error);
                    }
                }
            }
            EngineCommand::StopExec(container) => {
                if let Some(handle) = streams.remove(&format!("exec:{container}")) {
                    handle.abort();
                }
                executors.remove(&container);
            }
        }
    }
}

async fn refresh_all(docker: &Docker, all_containers: bool, events: &EventSender, waker: &Waker) {
    refresh_overview(docker, events, waker).await;
    refresh_containers(docker, all_containers, events, waker).await;
    refresh_images(docker, events, waker).await;
    refresh_networks(docker, events, waker).await;
    refresh_volumes(docker, events, waker).await;
}

async fn refresh_overview(docker: &Docker, events: &EventSender, waker: &Waker) {
    let info = match docker.info().await {
        Ok(info) => info,
        Err(error) => {
            error_event(events, waker, "读取 Docker 信息", error);
            return;
        }
    };
    let version = docker.version().await.ok();
    emit(
        events,
        waker,
        EngineEvent::Overview(Overview {
            version: version
                .as_ref()
                .and_then(|v| v.version.clone())
                .unwrap_or_default(),
            api_version: version
                .as_ref()
                .and_then(|v| v.api_version.clone())
                .unwrap_or_default(),
            os: version
                .as_ref()
                .and_then(|v| v.os.clone())
                .unwrap_or_else(|| info.operating_system.unwrap_or_default()),
            kernel: info.kernel_version.unwrap_or_default(),
            storage_driver: info.driver.unwrap_or_default(),
            containers: info.containers.unwrap_or(0),
            running: info.containers_running.unwrap_or(0),
            paused: info.containers_paused.unwrap_or(0),
            stopped: info.containers_stopped.unwrap_or(0),
            images: info.images.unwrap_or(0),
            networks: 0,
            volumes: 0,
        }),
    );
}

async fn refresh_containers(docker: &Docker, all: bool, events: &EventSender, waker: &Waker) {
    let options = ListContainersOptionsBuilder::default().all(all).build();
    match docker.list_containers(Some(options)).await {
        Ok(list) => {
            let items = list.iter().map(map_container).collect();
            emit(events, waker, EngineEvent::Containers(items));
        }
        Err(error) => error_event(events, waker, "读取容器列表", error),
    }
}

async fn refresh_images(docker: &Docker, events: &EventSender, waker: &Waker) {
    let options = ListImagesOptionsBuilder::default().all(true).build();
    match docker.list_images(Some(options)).await {
        Ok(list) => {
            let items = list
                .iter()
                .map(|image| ImageInfo {
                    id: short_id(&image.id),
                    tags: if image.repo_tags.is_empty() {
                        "<none>".to_owned()
                    } else {
                        image.repo_tags.join(", ")
                    },
                    created: image.created,
                    size: image.size.max(0) as u64,
                    containers: image.containers,
                })
                .collect();
            emit(events, waker, EngineEvent::Images(items));
        }
        Err(error) => error_event(events, waker, "读取镜像列表", error),
    }
}

async fn refresh_networks(docker: &Docker, events: &EventSender, waker: &Waker) {
    match docker.list_networks(None).await {
        Ok(list) => {
            let items: Vec<NetworkInfo> = list.into_iter().map(map_network).collect();
            emit(events, waker, EngineEvent::Networks(items));
        }
        Err(error) => error_event(events, waker, "读取网络列表", error),
    }
}

async fn refresh_volumes(docker: &Docker, events: &EventSender, waker: &Waker) {
    match docker
        .list_volumes(None::<bollard::query_parameters::ListVolumesOptions>)
        .await
    {
        Ok(response) => {
            let volumes: &[DockerVolume] = response.volumes.as_deref().unwrap_or(&[]);
            let items = volumes
                .iter()
                .map(|volume| VolumeInfo {
                    name: volume.name.clone(),
                    driver: volume.driver.clone(),
                    mountpoint: volume.mountpoint.clone(),
                    created: volume.created_at.clone().unwrap_or_default(),
                    scope: volume
                        .scope
                        .map(|scope| scope.to_string())
                        .unwrap_or_default(),
                })
                .collect();
            emit(events, waker, EngineEvent::Volumes(items));
        }
        Err(error) => error_event(events, waker, "读取数据卷列表", error),
    }
}

fn map_container(container: &ContainerSummary) -> ContainerInfo {
    let name = container
        .names
        .as_ref()
        .and_then(|names| names.first())
        .map(|name| name.trim_start_matches('/').to_owned())
        .unwrap_or_else(|| short_id(container.id.as_deref().unwrap_or("-")));
    let ports = container
        .ports
        .as_ref()
        .map(|ports| {
            ports
                .iter()
                .map(|port| match port.public_port {
                    Some(public) => format!("{}→{}", public, port.private_port),
                    None => format!("{}", port.private_port),
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let size = container
        .size_rw
        .map(|size| human_bytes(size.max(0) as u64))
        .unwrap_or_default();
    ContainerInfo {
        id: container.id.clone().unwrap_or_default(),
        name,
        image: container.image.clone().unwrap_or_default(),
        state: container
            .state
            .map(|state| state.to_string())
            .unwrap_or_default(),
        status: container.status.clone().unwrap_or_default(),
        created: container.created.unwrap_or(0),
        ports,
        size,
    }
}

fn map_network(network: DockerNetwork) -> NetworkInfo {
    let subnet = network
        .ipam
        .as_ref()
        .and_then(|ipam| ipam.config.as_ref())
        .and_then(|config| config.first())
        .and_then(|item| item.subnet.clone())
        .unwrap_or_default();
    NetworkInfo {
        id: network.id.unwrap_or_default(),
        name: network.name.unwrap_or_default(),
        driver: network.driver.unwrap_or_default(),
        scope: network.scope.unwrap_or_default(),
        subnet,
        // The list endpoint of recent Engine APIs omits attached containers; the
        // detail panel loads the full inspect payload on demand.
        containers: 0,
    }
}

fn stats_sample(stats: &bollard::models::ContainerStatsResponse) -> StatsSample {
    let cpu = stats.cpu_stats.as_ref();
    let previous = stats.precpu_stats.as_ref();
    let mut cpu_percent = 0.0;
    if let (Some(cpu), Some(previous)) = (cpu, previous) {
        let current = cpu
            .cpu_usage
            .as_ref()
            .and_then(|u| u.total_usage)
            .unwrap_or(0);
        let before = previous
            .cpu_usage
            .as_ref()
            .and_then(|u| u.total_usage)
            .unwrap_or(0);
        let system_current = cpu.system_cpu_usage.unwrap_or(0);
        let system_before = previous.system_cpu_usage.unwrap_or(0);
        let cpus = cpu.online_cpus.unwrap_or(1).max(1) as f64;
        if system_current > system_before && current >= before {
            cpu_percent =
                (current - before) as f64 / (system_current - system_before) as f64 * cpus * 100.0;
        }
    }
    let memory = stats.memory_stats.as_ref();
    let mem_used = memory.and_then(|m| m.usage).unwrap_or(0);
    let mem_limit = memory.and_then(|m| m.limit).unwrap_or(0);
    let (mut rx, mut tx) = (0, 0);
    if let Some(networks) = stats.networks.as_ref() {
        for network in networks.values() {
            rx += network.rx_bytes.unwrap_or(0);
            tx += network.tx_bytes.unwrap_or(0);
        }
    }
    StatsSample {
        cpu_percent,
        mem_used,
        mem_limit,
        rx_bytes: rx,
        tx_bytes: tx,
        pids: stats
            .pids_stats
            .as_ref()
            .and_then(|p| p.current)
            .unwrap_or(0),
    }
}

async fn create_container(
    docker: &Docker,
    params: ContainerCreateParams,
) -> Result<String, bollard::errors::Error> {
    let mut port_bindings = HashMap::new();
    for line in parse_key_values(&params.ports) {
        let parts: Vec<&str> = line.split(':').collect();
        let (host_port, container_port) = match parts.len() {
            2 => (parts[0], parts[1]),
            3 => (parts[1], parts[2]),
            _ => continue,
        };
        let (container_port, protocol) = match container_port.rsplit_once('/') {
            Some((port, proto)) if proto == "tcp" || proto == "udp" => (port, proto),
            _ => (container_port, "tcp"),
        };
        port_bindings.insert(
            format!("{container_port}/{protocol}"),
            Some(vec![bollard::models::PortBinding {
                host_ip: None,
                host_port: Some(host_port.to_owned()),
            }]),
        );
    }
    let mut exposed_ports = Vec::new();
    for key in port_bindings.keys() {
        exposed_ports.push(key.clone());
    }
    let restart_policy = if params.restart_policy.trim().is_empty() {
        None
    } else {
        let name = params
            .restart_policy
            .trim()
            .parse::<RestartPolicyNameEnum>()
            .unwrap_or(RestartPolicyNameEnum::NO);
        Some(RestartPolicy {
            name: Some(name),
            maximum_retry_count: None,
        })
    };
    let labels: HashMap<String, String> = parse_key_values(&params.labels)
        .iter()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect();
    let host_config = HostConfig {
        port_bindings: if port_bindings.is_empty() {
            None
        } else {
            Some(port_bindings)
        },
        binds: Some(parse_key_values(&params.volumes)),
        network_mode: if params.network_mode.trim().is_empty() {
            None
        } else {
            Some(params.network_mode.trim().to_owned())
        },
        restart_policy,
        memory: if params.memory_mb > 0 {
            Some(params.memory_mb.saturating_mul(1024 * 1024))
        } else {
            None
        },
        nano_cpus: if params.nano_cpus > 0 {
            Some(params.nano_cpus)
        } else {
            None
        },
        privileged: if params.privileged { Some(true) } else { None },
        ..Default::default()
    };
    let config = ContainerCreateBody {
        image: Some(params.image),
        cmd: Some(split_args(&params.command)),
        entrypoint: Some(split_args(&params.entrypoint)),
        env: Some(parse_key_values(&params.env)),
        labels: if labels.is_empty() {
            None
        } else {
            Some(labels)
        },
        exposed_ports: Some(exposed_ports),
        working_dir: if params.working_dir.trim().is_empty() {
            None
        } else {
            Some(params.working_dir.trim().to_owned())
        },
        user: if params.user.trim().is_empty() {
            None
        } else {
            Some(params.user.trim().to_owned())
        },
        tty: Some(params.tty),
        open_stdin: Some(true),
        host_config: Some(host_config),
        ..Default::default()
    };
    let options = if params.name.trim().is_empty() {
        CreateContainerOptionsBuilder::default().build()
    } else {
        CreateContainerOptionsBuilder::default()
            .name(&params.name)
            .build()
    };
    let response = docker.create_container(Some(options), config).await?;
    Ok(response.id)
}

fn build_context_archive(params: &BuildImageParams) -> Result<Vec<u8>, String> {
    let root = PathBuf::from(&params.context);
    if !root.is_dir() {
        return Err(format!("构建上下文不是目录：{}", root.display()));
    }
    let ignore_file = root.join(".dockerignore");
    let patterns = if ignore_file.exists() {
        std::fs::read_to_string(&ignore_file)
            .map_err(|error| error.to_string())?
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let is_ignored = |path: &Path| -> bool {
        let Ok(relative) = path.strip_prefix(&root) else {
            return false;
        };
        let relative = relative.to_string_lossy().replace('\\', "/");
        if relative == ".dockerignore" {
            return true;
        }
        patterns.iter().any(|pattern| {
            let pattern = pattern.trim_start_matches('/');
            relative == pattern
                || relative.starts_with(&format!("{pattern}/"))
                || relative.ends_with(&format!("/{pattern}"))
        })
    };
    let mut builder = tar::Builder::new(Vec::new());
    for entry in walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_entry(|entry| entry.path() == root.as_path() || !is_ignored(entry.path()))
    {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.file_type().is_file() && !entry.file_type().is_symlink() {
            continue;
        }
        let relative = entry.path().strip_prefix(&root).unwrap_or(entry.path());
        builder
            .append_path_with_name(entry.path(), relative)
            .map_err(|error| error.to_string())?;
    }
    builder.into_inner().map_err(|error| error.to_string())
}

fn run_compose(args: &[&str], cwd: Option<&str>) -> Result<(bool, String), String> {
    let mut command = ProcessCommand::new("docker");
    command.args(args);
    if let Some(dir) = cwd.filter(|dir| !dir.trim().is_empty()) {
        command.current_dir(dir);
    }
    let output = command
        .output()
        .map_err(|error| format!("无法执行 docker compose：{error}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.is_empty() {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    Ok((output.status.success(), text))
}

fn parse_compose_projects(text: &str) -> Vec<ComposeProject> {
    let Some(start) = text.find('[') else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text[start..]) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let get = |item: &Value, key: &str| -> String {
        item.get(key)
            .or_else(|| item.get(key.to_lowercase()))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    items
        .iter()
        .map(|item| ComposeProject {
            name: get(item, "Name"),
            status: get(item, "Status"),
            config_files: get(item, "ConfigFiles"),
            working_dir: get(item, "WorkingDir"),
        })
        .collect()
}

fn compose_action_name(action: &ComposeAction) -> &'static str {
    match action {
        ComposeAction::Up { .. } => "up",
        ComposeAction::Down { .. } => "down",
        ComposeAction::Restart => "restart",
        ComposeAction::Logs { .. } => "logs",
        ComposeAction::Ps => "ps",
        ComposeAction::Pull => "pull",
        ComposeAction::Config => "config",
    }
}
