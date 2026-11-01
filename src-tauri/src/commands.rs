use crate::auth;
use crate::config::{self, AppSettings, InstanceSettings};
use crate::curseforge;
use crate::download;
use crate::instance;
use crate::java;
use crate::launch;
use crate::loader;
use crate::memory;
use crate::model::{
    AppInfo, CrashReport, ExportResult, ImportResult, InstanceSummary, JavaInfo, LaunchExit,
    LaunchOptions, LaunchResult, LaunchStage, LogTail, ModIssue, ResourceEntry,
};
use crate::modrinth;
use crate::translate;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default, Clone)]
pub struct LaunchRegistry {
    processes: Arc<Mutex<HashMap<u32, Arc<AtomicBool>>>>,
}

#[derive(Clone)]
pub struct WebviewHealth {
    last: Arc<Mutex<Instant>>,
}

impl Default for WebviewHealth {
    fn default() -> Self {
        Self {
            last: Arc::new(Mutex::new(Instant::now())),
        }
    }
}

impl WebviewHealth {
    pub fn touch(&self) {
        if let Ok(mut last) = self.last.lock() {
            *last = Instant::now();
        }
    }

    pub fn stale_for(&self) -> Duration {
        self.last
            .lock()
            .map(|last| last.elapsed())
            .unwrap_or_default()
    }
}

#[tauri::command]
pub fn webview_heartbeat(state: State<'_, WebviewHealth>) {
    state.touch();
}

#[tauri::command(rename_all = "camelCase")]
pub fn load_settings() -> Result<Option<AppSettings>, String> {
    config::load_settings()
}

#[tauri::command(rename_all = "camelCase")]
pub fn save_settings(settings: AppSettings) -> Result<(), String> {
    config::save_settings(&settings)
}

#[tauri::command(rename_all = "camelCase")]
pub fn load_instance_settings(
    game_dir: String,
    instance_id: String,
) -> Result<InstanceSettings, String> {
    config::load_instance_settings(&game_dir, &instance_id)
}

#[tauri::command(rename_all = "camelCase")]
pub fn save_instance_settings(
    game_dir: String,
    instance_id: String,
    settings: InstanceSettings,
) -> Result<(), String> {
    config::save_instance_settings(&game_dir, &instance_id, &settings)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_instance_isolation(
    game_dir: String,
    instance_id: String,
    enabled: bool,
) -> Result<crate::instance::IsolationResult, String> {
    crate::instance::set_version_isolation(&game_dir, &instance_id, enabled)
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "RipplesLauncher".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        identifier: "com.cyrene.rippleslauncher".to_string(),
        tauri_version: "2.x".to_string(),
        os: match std::env::consts::OS {
            "windows" => "Windows".to_string(),
            "macos" => "macOS".to_string(),
            "linux" => "Linux".to_string(),
            other => other.to_string(),
        },
        arch: std::env::consts::ARCH.to_string(),
    }
}

#[tauri::command(rename_all = "camelCase")]
pub async fn detect_java() -> Result<Vec<JavaInfo>, String> {
    tauri::async_runtime::spawn_blocking(java::detect_java)
        .await
        .map_err(|error| format!("Java 扫描没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn prepare_memory() -> Result<memory::MemoryStatus, String> {
    tauri::async_runtime::spawn_blocking(memory::prepare_memory)
        .await
        .map_err(|error| format!("内存整理没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn scan_instances(root: Option<String>) -> Result<Vec<InstanceSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || instance::scan_instances(root.as_deref()))
        .await
        .map_err(|error| format!("世界扫描没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn scan_instance_resources(
    game_dir: String,
    kind: String,
) -> Result<Vec<ResourceEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || instance::scan_resources(&game_dir, &kind))
        .await
        .map_err(|error| format!("资源扫描没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn set_resource_enabled(
    game_dir: String,
    path: String,
    enabled: bool,
) -> Result<ResourceEntry, String> {
    tauri::async_runtime::spawn_blocking(move || {
        instance::set_resource_enabled(&game_dir, &path, enabled)
    })
    .await
    .map_err(|error| format!("文件开关没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn delete_resources(game_dir: String, paths: Vec<String>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || instance::delete_resources(&game_dir, paths))
        .await
        .map_err(|error| format!("批量删除没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn delete_instance(game_dir: String, instance_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || instance::delete_instance(&game_dir, &instance_id))
        .await
        .map_err(|error| format!("世界删除没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn analyze_mods(game_dir: String) -> Result<Vec<ModIssue>, String> {
    tauri::async_runtime::spawn_blocking(move || instance::analyze_mods(&game_dir))
        .await
        .map_err(|error| format!("Mod 分析没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn export_instance(
    game_dir: String,
    instance_id: String,
) -> Result<ExportResult, String> {
    tauri::async_runtime::spawn_blocking(move || instance::export_instance(&game_dir, &instance_id))
        .await
        .map_err(|error| format!("世界打包没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn export_mrpack(game_dir: String, instance_id: String) -> Result<ExportResult, String> {
    tauri::async_runtime::spawn_blocking(move || instance::export_mrpack(&game_dir, &instance_id))
        .await
        .map_err(|error| format!("整合包打包没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn import_modpack(
    game_dir: String,
    archive_path: String,
    name: Option<String>,
) -> Result<ImportResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        instance::import_modpack(&game_dir, &archive_path, name.as_deref())
    })
    .await
    .map_err(|error| format!("整合包导入没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn install_mod(game_dir: String, source_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || instance::install_mod(&game_dir, &source_path))
        .await
        .map_err(|error| format!("Mod 安装没有收好……{error}"))?
}

#[tauri::command(rename_all = "camelCase")]
pub fn read_log_tail(game_dir: String, max_lines: Option<usize>) -> Result<LogTail, String> {
    instance::read_log_tail(&game_dir, max_lines.unwrap_or(240))
}

#[tauri::command(rename_all = "camelCase")]
pub fn read_latest_crash_report(game_dir: String) -> Result<Option<CrashReport>, String> {
    instance::read_latest_crash_report(&game_dir)
}

#[tauri::command(rename_all = "camelCase")]
pub fn reveal_path(path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err("这条路好像不在了……人家找不到它。".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        let mut command = Command::new("explorer");
        if path.is_file() {
            command.arg(format!("/select,{}", path.display()));
        } else {
            command.arg(&path);
        }
        command
            .spawn()
            .map_err(|error| format!("人家想带你过去，可是 Explorer 没有应答……{error}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|error| format!("人家想带你过去，可是 Finder 没有应答……{error}"))?;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|error| format!("人家想带你过去，可是文件管理器没有应答……{error}"))?;
    }

    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("这条链接看起来不太安全，人家不敢带你过去……".to_string());
    }
    open::that(Path::new(&url))
        .map_err(|error| format!("人家想带你去看，可是浏览器没有应答……{error}"))
}

#[tauri::command(rename_all = "camelCase")]
pub fn launch_instance(
    app: AppHandle,
    registry: State<'_, LaunchRegistry>,
    auth_registry: State<'_, auth::AuthRegistry>,
    game_dir: String,
    instance_id: String,
    options: String,
) -> Result<LaunchResult, String> {
    let mut options: LaunchOptions =
        serde_json::from_str(&options).map_err(|error| format!("启动参数没有读懂……{error}"))?;
    if options.account_mode == "microsoft" {
        let credentials = auth::launch_credentials(auth_registry.inner())?;
        options.username = credentials.name;
        options.auth_uuid = credentials.uuid;
        options.access_token = credentials.access_token;
        options.user_type = "msa".to_string();
        options.xuid = credentials.xuid;
    }
    match options.server_login.trim().to_ascii_lowercase().as_str() {
        "online" => {
            if options.user_type.trim().is_empty() || options.user_type == "legacy" {
                options.user_type = if options.account_mode == "microsoft" {
                    "msa".to_string()
                } else {
                    "mojang".to_string()
                };
            }
        }
        "offline" => options.user_type = "legacy".to_string(),
        _ => {}
    }
    let (result, mut child) = launch::spawn(&game_dir, &instance_id, &options)?;
    let pid = result.pid;
    let flag = Arc::new(AtomicBool::new(false));
    registry
        .processes
        .lock()
        .map_err(|_| "进程表被谁拿走了……人家暂时放不进去。".to_string())?
        .insert(pid, flag.clone());

    let log_path = result.log_path.clone();
    let app_handle = app.clone();
    thread::spawn(move || {
        let _ = app_handle.emit(
            "launch-stage",
            LaunchStage {
                pid,
                stage: "世界正在醒来".to_string(),
                progress: 15,
            },
        );
        let mut log_offset = 0u64;
        let mut last_stage = 15u8;
        let mut canceled = false;
        loop {
            emit_launch_stage(
                &app_handle,
                pid,
                &log_path,
                &mut log_offset,
                &mut last_stage,
            );
            if flag.load(Ordering::Relaxed) {
                canceled = true;
            }
            if canceled {
                let _ = child.kill();
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    let payload = LaunchExit {
                        pid,
                        code: status.code(),
                        success: status.success() && !canceled,
                        canceled,
                        log_path,
                    };
                    let _ = app_handle.emit("launch-exit", payload);
                    break;
                }
                Ok(None) => thread::sleep(Duration::from_millis(200)),
                Err(_) => {
                    let payload = LaunchExit {
                        pid,
                        code: None,
                        success: false,
                        canceled,
                        log_path,
                    };
                    let _ = app_handle.emit("launch-exit", payload);
                    break;
                }
            }
        }

        if let Some(state) = app_handle.try_state::<LaunchRegistry>() {
            if let Ok(mut processes) = state.processes.lock() {
                processes.remove(&pid);
            }
        }
    });

    Ok(result)
}

fn emit_launch_stage(
    app: &AppHandle,
    pid: u32,
    log_path: &str,
    offset: &mut u64,
    last_stage: &mut u8,
) {
    let Ok(mut file) = File::open(log_path) else {
        return;
    };
    let Ok(metadata) = file.metadata() else {
        return;
    };
    let length = metadata.len();
    if length <= *offset {
        return;
    }
    if file.seek(SeekFrom::Start(*offset)).is_err() {
        return;
    }
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return;
    }
    *offset = length;

    let text = String::from_utf8_lossy(&bytes);
    for line in text.lines() {
        let lower = line.to_lowercase();
        let (stage, progress) = if lower.contains("setting user:") {
            ("登录已经交给你", 35)
        } else if lower.contains("lwjgl") {
            ("图形窗口正在准备", 58)
        } else if lower.contains("openal") || lower.contains("soundsystem") {
            ("声音正在接上", 74)
        } else if (lower.contains("created") && lower.contains("textures"))
            || lower.contains("found animation info")
        {
            ("世界已经打开", 90)
        } else {
            continue;
        };
        if progress > *last_stage {
            *last_stage = progress;
            let _ = app.emit(
                "launch-stage",
                LaunchStage {
                    pid,
                    stage: stage.to_string(),
                    progress,
                },
            );
        }
    }
}

#[tauri::command(rename_all = "camelCase")]
pub fn cancel_launch(registry: State<'_, LaunchRegistry>, pid: u32) -> Result<(), String> {
    let processes = registry
        .processes
        .lock()
        .map_err(|_| "进程表被谁拿走了……人家暂时看不到它。".to_string())?;
    let flag = processes
        .get(&pid)
        .ok_or_else(|| "这一圈涟漪已经停了……".to_string())?;
    flag.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn begin_microsoft_login(
    registry: State<'_, auth::AuthRegistry>,
) -> Result<auth::DeviceCodePublic, String> {
    auth::begin_login(registry.inner()).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn poll_microsoft_login(
    registry: State<'_, auth::AuthRegistry>,
    session_id: String,
) -> Result<auth::LoginPoll, String> {
    auth::poll_login(registry.inner(), &session_id).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn restore_microsoft_login(
    registry: State<'_, auth::AuthRegistry>,
) -> Result<auth::AccountState, String> {
    auth::restore_session(registry.inner()).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_vanilla_catalog() -> Result<download::VersionCatalog, String> {
    download::fetch_catalog().await
}

#[tauri::command(rename_all = "camelCase")]
pub fn start_vanilla_install(
    app: AppHandle,
    registry: State<'_, download::DownloadRegistry>,
    game_dir: String,
    version_id: String,
    threads: Option<u32>,
) -> Result<download::DownloadTaskInfo, String> {
    let task_id = download::new_task_id();
    let info = download::DownloadTaskInfo {
        task_id: task_id.clone(),
        version_id: version_id.clone(),
    };
    let registry = registry.inner().clone();
    let threads = threads.unwrap_or(8).clamp(1, 64) as usize;
    tauri::async_runtime::spawn(async move {
        if let Err(error) =
            download::install_vanilla(app, registry, task_id, game_dir, version_id, threads).await
        {
            eprintln!("vanilla install failed: {error}");
        }
    });
    Ok(info)
}

#[tauri::command(rename_all = "camelCase")]
pub async fn search_modrinth(
    project_type: String,
    query: String,
    game_version: String,
    loader: String,
    category: String,
    offset: Option<u64>,
    limit: Option<u64>,
) -> Result<modrinth::ModrinthSearch, String> {
    modrinth::search(
        &project_type,
        &query,
        &game_version,
        &loader,
        &category,
        offset.unwrap_or(0),
        limit.unwrap_or(20),
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_loader_install(
    app: AppHandle,
    registry: State<'_, download::DownloadRegistry>,
    game_dir: String,
    game_version: String,
    kind: String,
    java_path: Option<String>,
    threads: Option<u32>,
    loader_version: Option<String>,
) -> Result<download::DownloadTaskInfo, String> {
    let task_id = download::new_task_id();
    let registry = registry.inner().clone();
    let threads = threads.unwrap_or(8).clamp(1, 64) as usize;
    loader::install(
        app,
        registry,
        task_id,
        game_dir,
        game_version,
        kind,
        java_path.unwrap_or_default(),
        threads,
        loader_version,
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_loader_versions(
    game_version: String,
    kind: String,
) -> Result<Vec<loader::LoaderVersionInfo>, String> {
    loader::list_versions(&game_version, &kind).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_optifine_install(
    app: AppHandle,
    registry: State<'_, download::DownloadRegistry>,
    game_dir: String,
    game_version: String,
    installer_path: String,
    java_path: Option<String>,
) -> Result<download::DownloadTaskInfo, String> {
    let task_id = download::new_task_id();
    let registry = registry.inner().clone();
    loader::install_optifine(
        app,
        registry,
        task_id,
        game_dir,
        game_version,
        installer_path,
        java_path.unwrap_or_default(),
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_modrinth_versions(
    project_id: String,
) -> Result<Vec<modrinth::ModrinthVersionInfo>, String> {
    modrinth::versions_public(&project_id).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn translate_modrinth(
    project_ids: Vec<String>,
) -> Result<Vec<translate::ModrinthTranslation>, String> {
    translate::translate_modrinth(project_ids).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_modrinth_install(
    app: AppHandle,
    registry: State<'_, download::DownloadRegistry>,
    project_id: String,
    game_dir: String,
    kind: String,
    game_version: String,
    loader: String,
    version_id: Option<String>,
    target_name: Option<String>,
    threads: Option<u32>,
) -> Result<download::DownloadTaskInfo, String> {
    let registry = registry.inner().clone();
    modrinth::start_install(
        app,
        registry,
        project_id,
        game_dir,
        kind,
        game_version,
        loader,
        version_id,
        target_name,
        threads.unwrap_or(8).clamp(1, 32) as usize,
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_curseforge_install(
    app: AppHandle,
    registry: State<'_, download::DownloadRegistry>,
    project_id: String,
    file_id: String,
    game_dir: String,
    kind: String,
    target_name: Option<String>,
) -> Result<download::DownloadTaskInfo, String> {
    let registry = registry.inner().clone();
    curseforge::start_install(
        app,
        registry,
        project_id,
        file_id,
        game_dir,
        kind,
        target_name,
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn search_curseforge(
    project_type: String,
    query: String,
    game_version: String,
    loader: String,
    offset: Option<u64>,
    limit: Option<u64>,
) -> Result<curseforge::CurseForgeSearch, String> {
    curseforge::search(
        &project_type,
        &query,
        &game_version,
        &loader,
        offset.unwrap_or(0),
        limit.unwrap_or(20),
    )
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_curseforge_files(
    project_id: String,
    game_version: String,
    loader: String,
) -> Result<Vec<modrinth::ModrinthVersionInfo>, String> {
    curseforge::files(&project_id, &game_version, &loader).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn cancel_download(
    registry: State<'_, download::DownloadRegistry>,
    task_id: String,
) -> Result<(), String> {
    registry.cancel(&task_id)
}

#[tauri::command(rename_all = "camelCase")]
pub fn account_state(registry: State<'_, auth::AuthRegistry>) -> auth::AccountState {
    auth::account_state(registry.inner())
}

#[tauri::command(rename_all = "camelCase")]
pub fn logout_account(registry: State<'_, auth::AuthRegistry>) -> Result<(), String> {
    auth::logout(registry.inner())
}
