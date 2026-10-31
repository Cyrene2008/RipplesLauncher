use crate::instance;
use crate::java;
use crate::launch;
use crate::model::{
    AppInfo, InstanceSummary, JavaInfo, LaunchOptions, LaunchResult, LogTail, ResourceEntry,
};
use std::path::{Path, PathBuf};
use std::process::Command;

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
pub fn detect_java() -> Result<Vec<JavaInfo>, String> {
    java::detect_java()
}

#[tauri::command(rename_all = "camelCase")]
pub fn scan_instances(root: Option<String>) -> Result<Vec<InstanceSummary>, String> {
    instance::scan_instances(root.as_deref())
}

#[tauri::command(rename_all = "camelCase")]
pub fn scan_instance_resources(
    game_dir: String,
    kind: String,
) -> Result<Vec<ResourceEntry>, String> {
    instance::scan_resources(&game_dir, &kind)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_resource_enabled(path: String, enabled: bool) -> Result<ResourceEntry, String> {
    instance::set_resource_enabled(&path, enabled)
}

#[tauri::command(rename_all = "camelCase")]
pub fn read_log_tail(game_dir: String, max_lines: Option<usize>) -> Result<LogTail, String> {
    instance::read_log_tail(&game_dir, max_lines.unwrap_or(240))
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
    game_dir: String,
    instance_id: String,
    options: LaunchOptions,
) -> Result<LaunchResult, String> {
    launch::launch(&game_dir, &instance_id, &options)
}
