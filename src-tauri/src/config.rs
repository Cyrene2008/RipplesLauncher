use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameProfile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub skin_url: String,
    #[serde(default)]
    pub authlib_server_url: String,
    #[serde(default)]
    pub authlib_agent_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default = "default_material")]
    pub material: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub game_directory: String,
    #[serde(default)]
    pub game_folders: Vec<String>,
    #[serde(default)]
    pub java_path: String,
    #[serde(default = "default_memory")]
    pub memory_mb: u32,
    #[serde(default = "default_true")]
    pub memory_auto: bool,
    #[serde(default = "default_download_threads")]
    pub download_threads: u32,
    #[serde(default)]
    pub last_mod_directory: String,
    #[serde(default = "default_mod_file_name_style")]
    pub mod_file_name_style: String,
    #[serde(default = "default_width")]
    pub window_width: u32,
    #[serde(default = "default_height")]
    pub window_height: u32,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default = "default_channel")]
    pub update_channel: String,
    #[serde(default = "default_true")]
    pub check_updates_on_start: bool,
    #[serde(default)]
    pub show_advanced: bool,
    #[serde(default = "default_username")]
    pub offline_username: String,
    #[serde(default = "default_account_mode")]
    pub account_mode: String,
    #[serde(default)]
    pub authlib_server_url: String,
    #[serde(default)]
    pub authlib_agent_path: String,
    #[serde(default)]
    pub profiles: Vec<GameProfile>,
    #[serde(default)]
    pub active_profile_id: String,
    #[serde(default)]
    pub background_image: String,
    #[serde(default = "default_background_opacity")]
    pub background_opacity: u32,
    #[serde(default)]
    pub background_blur: u32,
    #[serde(default)]
    pub music_path: String,
    #[serde(default = "default_music_volume")]
    pub music_volume: u32,
    #[serde(default = "default_true")]
    pub music_enabled: bool,
    #[serde(default)]
    pub music_autoplay: bool,
    #[serde(default = "default_true")]
    pub music_loop: bool,
    #[serde(default)]
    pub favorite_instances: Vec<String>,
    #[serde(default)]
    pub hidden_instances: Vec<String>,
    #[serde(default)]
    pub instance_aliases: HashMap<String, String>,
    #[serde(default = "default_settings_version")]
    pub settings_version: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            accent_color: default_accent(),
            material: default_material(),
            language: default_language(),
            game_directory: String::new(),
            game_folders: Vec::new(),
            java_path: String::new(),
            memory_mb: default_memory(),
            memory_auto: true,
            download_threads: default_download_threads(),
            last_mod_directory: String::new(),
            mod_file_name_style: default_mod_file_name_style(),
            window_width: default_width(),
            window_height: default_height(),
            close_to_tray: false,
            update_channel: default_channel(),
            check_updates_on_start: true,
            show_advanced: false,
            offline_username: default_username(),
            account_mode: default_account_mode(),
            authlib_server_url: String::new(),
            authlib_agent_path: String::new(),
            profiles: Vec::new(),
            active_profile_id: String::new(),
            background_image: String::new(),
            background_opacity: default_background_opacity(),
            background_blur: 0,
            music_path: String::new(),
            music_volume: default_music_volume(),
            music_enabled: true,
            music_autoplay: true,
            music_loop: true,
            favorite_instances: Vec::new(),
            hidden_instances: Vec::new(),
            instance_aliases: HashMap::new(),
            settings_version: default_settings_version(),
        }
    }
}

fn default_theme() -> String {
    "light".to_string()
}
fn default_accent() -> String {
    "#e85d9e".to_string()
}
fn default_material() -> String {
    "mica".to_string()
}
fn default_language() -> String {
    "zh-CN".to_string()
}
fn default_memory() -> u32 {
    4096
}
fn default_mod_file_name_style() -> String {
    "name-version".to_string()
}
fn default_download_threads() -> u32 {
    8
}
fn default_width() -> u32 {
    1280
}
fn default_height() -> u32 {
    800
}
fn default_channel() -> String {
    "stable".to_string()
}
fn default_true() -> bool {
    true
}
fn default_username() -> String {
    "Ripple".to_string()
}
fn default_account_mode() -> String {
    "offline".to_string()
}

fn default_background_opacity() -> u32 {
    70
}
fn default_music_volume() -> u32 {
    10
}
fn default_settings_version() -> u32 {
    1
}

fn settings_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RipplesLauncher")
        .join("settings.json")
}

fn instances_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RipplesLauncher")
        .join("instances.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceSettings {
    #[serde(default = "default_java_mode")]
    pub java_mode: String,
    #[serde(default)]
    pub java_path: String,
    #[serde(default = "default_memory_mode")]
    pub memory_mode: String,
    #[serde(default)]
    pub memory_mb: Option<u32>,
    #[serde(default)]
    pub memory_optimize: bool,
    #[serde(default = "default_gc_mode")]
    pub gc_mode: String,
    #[serde(default)]
    pub jvm_args: String,
    #[serde(default)]
    pub game_args: String,
    #[serde(default)]
    pub pre_launch_command: String,
    #[serde(default = "default_server_login")]
    pub server_login: String,
    #[serde(default)]
    pub disable_lwjgl_unsafe: bool,
    #[serde(default)]
    pub use_high_performance_gpu: bool,
}

impl Default for InstanceSettings {
    fn default() -> Self {
        Self {
            java_mode: default_java_mode(),
            java_path: String::new(),
            memory_mode: default_memory_mode(),
            memory_mb: None,
            memory_optimize: false,
            gc_mode: default_gc_mode(),
            jvm_args: String::new(),
            game_args: String::new(),
            pre_launch_command: String::new(),
            server_login: default_server_login(),
            disable_lwjgl_unsafe: false,
            use_high_performance_gpu: false,
        }
    }
}

fn default_java_mode() -> String {
    "auto".to_string()
}

fn default_memory_mode() -> String {
    "global".to_string()
}

fn default_gc_mode() -> String {
    "auto".to_string()
}

fn default_server_login() -> String {
    "inherit".to_string()
}

fn instance_key(game_dir: &str, instance_id: &str) -> String {
    let resolved = fs::canonicalize(game_dir)
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|_| game_dir.to_string());
    let trimmed = resolved.trim_end_matches(|character| character == '\\' || character == '/');
    format!("{}::{}", trimmed.to_lowercase(), instance_id)
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "这个文件没有家……人家不知道该放在哪里。".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("人家想给它安个家，可是没有成功……{error}"))?;

    let temporary = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("这份记录没有写成文字……{error}"))?;
    fs::write(&temporary, text)
        .map_err(|error| format!("人家想把它写下来，可是没有成功……{error}"))?;

    if path.exists() {
        let _ = fs::remove_file(&backup);
        fs::rename(path, &backup).map_err(|error| format!("旧记录没有收好……{error}"))?;
    }

    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::rename(&backup, path);
        return Err(format!("新记录没有放稳……{error}"));
    }

    let _ = fs::remove_file(&backup);
    Ok(())
}

fn load_instance_settings_map() -> HashMap<String, InstanceSettings> {
    let path = instances_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return HashMap::new();
    };
    serde_json::from_str::<HashMap<String, InstanceSettings>>(&text).unwrap_or_default()
}

pub fn load_instance_settings(
    game_dir: &str,
    instance_id: &str,
) -> Result<InstanceSettings, String> {
    let map = load_instance_settings_map();
    Ok(map
        .get(&instance_key(game_dir, instance_id))
        .cloned()
        .unwrap_or_default())
}

pub fn save_instance_settings(
    game_dir: &str,
    instance_id: &str,
    settings: &InstanceSettings,
) -> Result<(), String> {
    let mut map = load_instance_settings_map();
    map.insert(instance_key(game_dir, instance_id), settings.clone());
    write_json_atomic(&instances_path(), &map)
}

pub fn load_settings() -> Result<Option<AppSettings>, String> {
    let path = settings_path();
    if !path.is_file() {
        let backup = path.with_extension("json.bak");
        if backup.is_file() {
            let text = fs::read_to_string(&backup)
                .map_err(|error| format!("人家想读备份设置，可是没有读出来……{error}"))?;
            if let Ok(settings) = serde_json::from_str::<AppSettings>(&text) {
                let _ = fs::copy(&backup, &path);
                return Ok(Some(settings));
            }
        }
        return Ok(None);
    }
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("人家想读设置，可是没有读出来……{error}"))?;
    match serde_json::from_str::<AppSettings>(&text) {
        Ok(settings) => Ok(Some(settings)),
        Err(_) => {
            let backup = path.with_extension("json.bak");
            if backup.is_file() {
                let backup_text = fs::read_to_string(&backup).unwrap_or_default();
                if let Ok(settings) = serde_json::from_str::<AppSettings>(&backup_text) {
                    let _ = fs::copy(&backup, &path);
                    return Ok(Some(settings));
                }
            }
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0);
            let corrupt = path.with_file_name(format!("settings.corrupt-{timestamp}.json"));
            let _ = fs::rename(&path, &corrupt);
            Ok(None)
        }
    }
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    let parent = path
        .parent()
        .ok_or_else(|| "设置文件没有家……人家不知道该放在哪里。".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("人家想给设置安个家，可是没有成功……{error}"))?;

    let temporary = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    let text = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("设置没有写成文字……{error}"))?;

    fs::write(&temporary, text)
        .map_err(|error| format!("人家想把设置写下来，可是没有成功……{error}"))?;

    if path.exists() {
        let _ = fs::remove_file(&backup);
        fs::rename(&path, &backup).map_err(|error| format!("旧设置没有收好……{error}"))?;
    }

    if let Err(error) = fs::rename(&temporary, &path) {
        let _ = fs::rename(&backup, &path);
        return Err(format!("新设置没有放稳……{error}"));
    }

    let _ = fs::remove_file(&backup);
    Ok(())
}
