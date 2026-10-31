use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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
    pub java_path: String,
    #[serde(default = "default_memory")]
    pub memory_mb: u32,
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
    #[serde(default)]
    pub favorite_instances: Vec<String>,
    #[serde(default)]
    pub hidden_instances: Vec<String>,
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
            java_path: String::new(),
            memory_mb: default_memory(),
            window_width: default_width(),
            window_height: default_height(),
            close_to_tray: false,
            update_channel: default_channel(),
            check_updates_on_start: true,
            show_advanced: false,
            offline_username: default_username(),
            favorite_instances: Vec::new(),
            hidden_instances: Vec::new(),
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
fn default_settings_version() -> u32 {
    1
}

fn settings_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RipplesLauncher")
        .join("settings.json")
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
