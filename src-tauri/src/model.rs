use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub tauri_version: String,
    pub os: String,
    pub arch: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInfo {
    pub path: String,
    pub version: String,
    pub vendor: String,
    pub major: u32,
    pub architecture: String,
    pub is64_bit: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceSummary {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: String,
    pub game_dir: String,
    pub content_dir: String,
    pub version_dir: String,
    pub isolated: bool,
    pub mod_count: usize,
    pub resource_pack_count: usize,
    pub shader_pack_count: usize,
    pub save_count: usize,
    pub last_modified: u64,
    pub last_launched: u64,
    pub has_assets: bool,
    pub java_version: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceEntry {
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub size: u64,
    pub kind: String,
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub mod_id: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub provides: Vec<String>,
    #[serde(default)]
    pub breaks: Vec<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loader: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModIssue {
    pub kind: String,
    pub mod_name: String,
    pub mod_id: Option<String>,
    pub message: String,
    pub dependency: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogTail {
    pub path: String,
    pub lines: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashReport {
    pub path: String,
    pub kind: String,
    pub lines: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    pub files: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub name: String,
    pub target_dir: String,
    pub files: usize,
    pub missing: Vec<String>,
    pub report_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchOptions {
    pub java_path: String,
    pub memory_mb: u32,
    pub username: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub extra_jvm_args: String,
    #[serde(default)]
    pub extra_game_args: String,
    #[serde(default)]
    pub java_major: u32,
    #[serde(default)]
    pub account_mode: String,
    #[serde(default)]
    pub auth_uuid: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub user_type: String,
    #[serde(default)]
    pub xuid: String,
    #[serde(default)]
    pub authlib_agent_path: String,
    #[serde(default)]
    pub authlib_server_url: String,
    #[serde(default)]
    pub gc_mode: String,
    #[serde(default)]
    pub memory_optimize: bool,
    #[serde(default)]
    pub pre_launch_command: String,
    #[serde(default)]
    pub server_login: String,
    #[serde(default)]
    pub disable_lwjgl_unsafe: bool,
    #[serde(default)]
    pub use_high_performance_gpu: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub pid: u32,
    pub command: String,
    pub log_path: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchExit {
    pub pid: u32,
    pub code: Option<i32>,
    pub success: bool,
    pub canceled: bool,
    pub log_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchStage {
    pub pid: u32,
    pub stage: String,
    pub progress: u8,
}
