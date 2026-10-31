use crate::model::{
    CrashReport, ExportResult, ImportResult, InstanceSummary, LogTail, ModIssue, ResourceEntry,
};
use serde::Serialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub fn scan_instances(root: Option<&str>) -> Result<Vec<InstanceSummary>, String> {
    let game_dirs = discover_game_dirs(root);
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for game_dir in game_dirs {
        for instance in scan_game_dir(&game_dir) {
            let key = instance.version_dir.to_lowercase();
            if seen.insert(key) {
                result.push(instance);
            }
        }
    }

    result.sort_by(|a, b| {
        b.last_launched
            .cmp(&a.last_launched)
            .then_with(|| b.last_modified.cmp(&a.last_modified))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(result)
}

fn discover_game_dirs(root: Option<&str>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(raw) = root {
        let raw = raw.trim();
        if !raw.is_empty() {
            add_game_dir_candidates(&PathBuf::from(raw), &mut dirs);
        }
    } else {
        if let Some(data) = dirs::data_dir() {
            add_game_dir_candidates(&data.join(".minecraft"), &mut dirs);
            add_game_dir_candidates(&data.join("PrismLauncher").join("instances"), &mut dirs);
            add_game_dir_candidates(&data.join("MultiMC").join("instances"), &mut dirs);
        }
        if let Some(home) = dirs::home_dir() {
            add_game_dir_candidates(&home.join(".minecraft"), &mut dirs);
        }
        if let Ok(current) = std::env::current_dir() {
            add_game_dir_candidates(&current.join(".minecraft"), &mut dirs);
            add_game_dir_candidates(&current.join("instances"), &mut dirs);
        }
    }

    let mut seen = HashSet::new();
    dirs.into_iter()
        .filter(|path| {
            let key = path.to_string_lossy().to_lowercase();
            seen.insert(key)
        })
        .collect()
}

fn add_game_dir_candidates(path: &Path, out: &mut Vec<PathBuf>) {
    if path.join("versions").is_dir() {
        out.push(path.to_path_buf());
        return;
    }
    if path.join(".minecraft").join("versions").is_dir() {
        out.push(path.join(".minecraft"));
        return;
    }
    if path.join("minecraft").join("versions").is_dir() {
        out.push(path.join("minecraft"));
        return;
    }
    if !path.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        if !child.is_dir() {
            continue;
        }
        if child.join("versions").is_dir() {
            out.push(child);
        } else if child.join(".minecraft").join("versions").is_dir() {
            out.push(child.join(".minecraft"));
        } else if child.join("minecraft").join("versions").is_dir() {
            out.push(child.join("minecraft"));
        }
    }
}

fn scan_game_dir(game_dir: &Path) -> Vec<InstanceSummary> {
    let versions_dir = game_dir.join("versions");
    let Ok(entries) = fs::read_dir(&versions_dir) else {
        return Vec::new();
    };

    let mut result = Vec::new();
    for entry in entries.flatten() {
        let version_dir = entry.path();
        if !version_dir.is_dir() {
            continue;
        }
        let Some(json_path) = find_version_json(&version_dir) else {
            continue;
        };
        let Ok(text) = fs::read_to_string(&json_path) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<Value>(&text) else {
            continue;
        };

        let folder_name = version_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown")
            .to_string();
        let version = json
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| folder_name.clone());

        let loader = detect_loader(&folder_name, &json);
        let content_dir = if is_version_isolated(&version_dir) {
            version_dir.clone()
        } else {
            game_dir.to_path_buf()
        };
        let isolated = content_dir != game_dir;
        let mod_count = count_entries(&content_dir.join("mods"), is_enabled_mod);
        let resource_pack_count =
            count_entries(&content_dir.join("resourcepacks"), is_enabled_resource_pack);
        let shader_pack_count =
            count_entries(&content_dir.join("shaderpacks"), is_enabled_resource_pack);
        let save_count = count_entries(&content_dir.join("saves"), |path| path.is_dir());

        let last_modified = fs::metadata(&json_path)
            .or_else(|_| fs::metadata(&version_dir))
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let last_launched = newest_log_time(&content_dir);

        let indexes = game_dir.join("assets").join("indexes");
        let has_assets = fs::read_dir(&indexes)
            .map(|mut entries| entries.any(|entry| entry.is_ok()))
            .unwrap_or(false);
        let java_version = json
            .pointer("/javaVersion/majorVersion")
            .and_then(Value::as_u64)
            .map(|value| value as u32)
            .unwrap_or_else(|| infer_java_major(&version));

        result.push(InstanceSummary {
            id: folder_name.clone(),
            name: folder_name,
            version,
            loader,
            game_dir: game_dir.to_string_lossy().to_string(),
            content_dir: content_dir.to_string_lossy().to_string(),
            version_dir: version_dir.to_string_lossy().to_string(),
            isolated,
            mod_count,
            resource_pack_count,
            shader_pack_count,
            save_count,
            last_modified,
            last_launched,
            has_assets,
            java_version,
        });
    }
    result
}

fn newest_log_time(content_dir: &Path) -> u64 {
    let logs = content_dir.join("logs");
    fs::read_dir(logs)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .filter_map(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .max()
        .unwrap_or(0)
}

const ISOLATION_DIRS: [&str; 5] = ["mods", "saves", "resourcepacks", "shaderpacks", "datapacks"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IsolationResult {
    pub isolated: bool,
    pub message: String,
}

pub fn set_version_isolation(
    game_dir: &str,
    instance_id: &str,
    enabled: bool,
) -> Result<IsolationResult, String> {
    if instance_id.is_empty()
        || instance_id.contains("..")
        || instance_id.contains('/')
        || instance_id.contains('\\')
    {
        return Err("这个名字里藏着不该有的小路……人家不敢往里走。".to_string());
    }
    let version_dir = PathBuf::from(game_dir).join("versions").join(instance_id);
    if !version_dir.is_dir() {
        return Err("这个世界的版本小房间没有找到……先刷新一下，好吗？".to_string());
    }

    if enabled {
        for folder in ISOLATION_DIRS {
            fs::create_dir_all(version_dir.join(folder))
                .map_err(|error| format!("{folder} 文件夹没有建好……{error}"))?;
        }
        return Ok(IsolationResult {
            isolated: true,
            message: "这个世界的行囊已经单独收好了。".to_string(),
        });
    }

    let mut occupied = Vec::new();
    for folder in ISOLATION_DIRS {
        let path = version_dir.join(folder);
        if !path.is_dir() {
            continue;
        }
        let has_content = fs::read_dir(&path)
            .map(|mut entries| entries.any(|entry| entry.is_ok()))
            .unwrap_or(false);
        if has_content {
            occupied.push(folder);
        }
    }
    if !occupied.is_empty() {
        return Ok(IsolationResult {
            isolated: true,
            message: format!(
                "{} 里还住着东西，人家没有动它们；先把它们收走，再关隔离，好吗？",
                occupied.join("、")
            ),
        });
    }
    for folder in ISOLATION_DIRS {
        let path = version_dir.join(folder);
        if path.is_dir() {
            fs::remove_dir(&path).map_err(|error| format!("{folder} 文件夹没有收好……{error}"))?;
        }
    }

    let isolated = is_version_isolated(&version_dir);
    let message = if !isolated {
        "已经重新和世界共用行囊了。".to_string()
    } else if version_dir.join("options.txt").is_file() {
        "这个版本还留着自己的 options.txt，所以仍然算隔离状态；人家没有删它。".to_string()
    } else {
        "这个版本还带着 PCL 的独立标记，所以仍然算隔离状态；人家没有动它。".to_string()
    };
    Ok(IsolationResult { isolated, message })
}

pub(crate) fn is_version_isolated(version_dir: &Path) -> bool {
    for marker in ["mods", "saves", "resourcepacks", "shaderpacks"] {
        if version_dir.join(marker).is_dir() {
            return true;
        }
    }
    if version_dir.join("options.txt").is_file() {
        return true;
    }

    let setup = version_dir.join("PCL").join("Setup.ini");
    if let Ok(text) = fs::read_to_string(setup) {
        for line in text.lines() {
            let lower = line.trim().to_lowercase();
            if lower.starts_with("versionargumentindie:") && lower.ends_with(":1") {
                return true;
            }
            if lower.starts_with("versionargumentindiev2:") && lower.ends_with(":true") {
                return true;
            }
        }
    }
    false
}

fn find_version_json(version_dir: &Path) -> Option<PathBuf> {
    let folder_name = version_dir.file_name()?.to_str()?;
    let direct = version_dir.join(format!("{folder_name}.json"));
    if direct.is_file() {
        return Some(direct);
    }

    let entries = fs::read_dir(version_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        if !name.ends_with(".json") {
            continue;
        }
        if let Ok(text) = fs::read_to_string(&path) {
            if text.contains("\"mainClass\"") {
                return Some(path);
            }
        }
    }
    None
}

fn infer_java_major(version: &str) -> u32 {
    let cleaned = version.trim().trim_start_matches('v');
    let numeric = cleaned.strip_prefix("1.").unwrap_or(cleaned);
    let mut parts =
        numeric.split(|character: char| !character.is_ascii_digit() && character != '.');
    let major = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);

    if major > 20 || (major == 20 && minor >= 5) {
        21
    } else if major >= 18 {
        17
    } else if major == 17 {
        16
    } else {
        8
    }
}

fn detect_loader(folder_name: &str, json: &Value) -> String {
    let mut haystack = folder_name.to_lowercase();
    if let Some(parent) = json.get("inheritsFrom").and_then(Value::as_str) {
        haystack.push(' ');
        haystack.push_str(&parent.to_lowercase());
    }
    if let Some(libraries) = json.get("libraries").and_then(Value::as_array) {
        for library in libraries {
            if let Some(name) = library.get("name").and_then(Value::as_str) {
                haystack.push(' ');
                haystack.push_str(&name.to_lowercase());
            }
        }
    }

    if haystack.contains("neoforge") {
        "NeoForge".to_string()
    } else if haystack.contains("quilt") {
        "Quilt".to_string()
    } else if haystack.contains("fabric") {
        "Fabric".to_string()
    } else if haystack.contains("forge") {
        "Forge".to_string()
    } else if haystack.contains("optifine") {
        "OptiFine".to_string()
    } else if haystack.contains("liteloader") {
        "LiteLoader".to_string()
    } else {
        "原版".to_string()
    }
}

fn count_entries(dir: &Path, predicate: impl Fn(&Path) -> bool) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| predicate(&entry.path()))
                .count()
        })
        .unwrap_or(0)
}

fn is_enabled_mod(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = name.to_lowercase();
    path.is_file() && lower.ends_with(".jar")
}

fn is_enabled_resource_pack(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = name.to_lowercase();
    if lower.ends_with(".disabled") {
        return false;
    }
    path.is_dir() || lower.ends_with(".zip")
}

pub fn scan_resources(game_dir: &str, kind: &str) -> Result<Vec<ResourceEntry>, String> {
    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }

    let (subdir, allow_dirs, extensions): (&str, bool, &[&str]) = match kind {
        "mod" => ("mods", false, &[".jar"]),
        "resourcepack" => ("resourcepacks", true, &[".zip"]),
        "shaderpack" => ("shaderpacks", true, &[".zip"]),
        "datapack" => ("datapacks", true, &[".zip"]),
        "save" => ("saves", true, &[]),
        _ => return Err("人家不认识这种小抽屉……".to_string()),
    };

    let dir = game_dir.join(subdir);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut result = Vec::new();
    for entry in fs::read_dir(&dir)
        .map_err(|error| error.to_string())?
        .flatten()
    {
        let path = entry.path();
        let Some(raw_name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if raw_name.starts_with('.') {
            continue;
        }

        let lower = raw_name.to_lowercase();
        if path.is_file() {
            let matches_extension = extensions.iter().any(|extension| {
                lower.ends_with(extension)
                    || lower.ends_with(&format!("{extension}.disabled"))
                    || lower.ends_with(&format!("{extension}.old"))
            });
            if !matches_extension {
                continue;
            }
        } else if !allow_dirs || !path.is_dir() {
            continue;
        }

        let (name, enabled) = resource_name(raw_name, &path);
        if name.is_empty() {
            continue;
        }
        let size = if path.is_file() {
            fs::metadata(&path)
                .map(|metadata| metadata.len())
                .unwrap_or(0)
        } else if kind == "save" {
            directory_size(&path)
        } else {
            0
        };
        let metadata = if kind == "mod" {
            read_mod_metadata(&path)
        } else {
            ModMetadata::default()
        };
        let description = if kind == "mod" {
            metadata
                .description
                .clone()
                .unwrap_or_else(|| "本地模组".to_string())
        } else {
            describe_resource(&path, kind)
        };
        let icon = if kind == "mod" {
            metadata.icon.clone()
        } else if kind == "resourcepack" || kind == "shaderpack" {
            read_mod_icon(&path, Some("pack.png"), None)
        } else if kind == "save" {
            let icon = path.join("icon.png");
            icon.is_file().then(|| icon.to_string_lossy().to_string())
        } else {
            None
        };

        result.push(ResourceEntry {
            name,
            path: path.to_string_lossy().to_string(),
            enabled,
            size,
            kind: kind.to_string(),
            description,
            icon,
            mod_id: metadata.id,
            version: metadata.version,
            dependencies: metadata.dependencies,
            provides: metadata.provides,
            breaks: metadata.breaks,
            game_versions: metadata.game_versions,
            loader: metadata.loader,
        });
    }

    result.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(result)
}

pub fn set_resource_enabled(
    game_dir: &str,
    path: &str,
    enabled: bool,
) -> Result<ResourceEntry, String> {
    let canonical_game = PathBuf::from(game_dir)
        .canonicalize()
        .map_err(|error| format!("人家找不到这个世界的位置……{error}"))?;
    let path = PathBuf::from(path)
        .canonicalize()
        .map_err(|_| "这件小东西好像不在原位了……人家找不到它。".to_string())?;
    if !path.starts_with(&canonical_game) {
        return Err("这条路不在这个世界里……人家不敢动它。".to_string());
    }

    let parent_name = path
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let kind = match parent_name {
        "mods" => "mod",
        "resourcepacks" => "resourcepack",
        "shaderpacks" => "shaderpack",
        "datapacks" => "datapack",
        "saves" => return Err("存档不能这样收起来……它还连着一段故事呢。".to_string()),
        _ => return Err("人家不认识这种小抽屉……".to_string()),
    };

    let raw_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "这件小东西没有名字，人家不知道怎么称呼它。".to_string())?
        .to_string();
    let lower = raw_name.to_lowercase();
    let currently_enabled = !(lower.ends_with(".disabled") || lower.ends_with(".old"));

    if currently_enabled == enabled {
        let (name, state) = resource_name(&raw_name, &path);
        return Ok(build_resource_entry(name, &path, state, kind));
    }

    let target = if enabled {
        let stripped = strip_disabled_suffix(&raw_name)
            .ok_or_else(|| "人家没有找到收起时留下的后缀……".to_string())?;
        path.with_file_name(stripped)
    } else {
        path.with_file_name(format!("{raw_name}.disabled"))
    };

    if target.exists() {
        return Err("另一位同名的小家伙已经在那里了……人家不想把它们弄混。".to_string());
    }

    fs::rename(&path, &target)
        .map_err(|error| format!("人家想替它换个位置，可是没有成功……{error}"))?;

    let target_raw = target
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| raw_name.clone());
    let (name, state) = resource_name(&target_raw, &target);
    Ok(build_resource_entry(name, &target, state, kind))
}

fn build_resource_entry(name: String, path: &Path, enabled: bool, kind: &str) -> ResourceEntry {
    let metadata = if kind == "mod" {
        read_mod_metadata(path)
    } else {
        ModMetadata::default()
    };
    let description = if kind == "mod" {
        metadata
            .description
            .clone()
            .unwrap_or_else(|| "本地模组".to_string())
    } else {
        describe_resource(path, kind)
    };
    let icon = if kind == "mod" {
        metadata.icon.clone()
    } else if kind == "resourcepack" || kind == "shaderpack" {
        read_mod_icon(path, Some("pack.png"), None)
    } else {
        None
    };
    ResourceEntry {
        name,
        path: path.to_string_lossy().to_string(),
        enabled,
        size: resource_size(path),
        kind: kind.to_string(),
        description,
        icon,
        mod_id: metadata.id,
        version: metadata.version,
        dependencies: metadata.dependencies,
        provides: metadata.provides,
        breaks: metadata.breaks,
        game_versions: metadata.game_versions,
        loader: metadata.loader,
    }
}

fn strip_disabled_suffix(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    for suffix in [".disabled", ".old"] {
        if lower.ends_with(suffix) {
            return Some(name[..name.len() - suffix.len()].to_string());
        }
    }
    None
}

fn resource_size(path: &Path) -> u64 {
    if path.is_file() {
        fs::metadata(path)
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    } else if path.is_dir() {
        directory_size(path)
    } else {
        0
    }
}

fn resource_name(raw_name: &str, path: &Path) -> (String, bool) {
    let mut name = raw_name.to_string();
    let mut enabled = true;
    for suffix in [".disabled", ".old"] {
        if name.to_lowercase().ends_with(suffix) {
            name.truncate(name.len() - suffix.len());
            enabled = false;
            break;
        }
    }
    if path.is_file() {
        if let Some(stem) = Path::new(&name).file_stem() {
            name = stem.to_string_lossy().to_string();
        }
    }
    (name, enabled)
}

fn describe_resource(path: &Path, kind: &str) -> String {
    match kind {
        "mod" => read_mod_metadata(path)
            .description
            .unwrap_or_else(|| "本地模组".to_string()),
        "resourcepack" => read_pack_description(path).unwrap_or_else(|| "本地资源包".to_string()),
        "shaderpack" => "本地光影".to_string(),
        "datapack" => "本地数据包".to_string(),
        "save" => "本地存档".to_string(),
        _ => String::new(),
    }
}

fn read_pack_description(path: &Path) -> Option<String> {
    let text = if path.is_file() {
        read_zip_text(path, "pack.mcmeta", 64 * 1024)?
    } else {
        fs::read_to_string(path.join("pack.mcmeta")).ok()?
    };
    let json = serde_json::from_str::<Value>(&text).ok()?;
    let description = json.get("pack")?.get("description")?;
    match description {
        Value::String(value) => non_empty(value),
        Value::Object(object) => object
            .get("text")
            .and_then(Value::as_str)
            .and_then(non_empty)
            .or_else(|| {
                object
                    .get("translate")
                    .and_then(Value::as_str)
                    .and_then(non_empty)
            }),
        _ => None,
    }
}

#[derive(Debug, Default, Clone)]
struct ModMetadata {
    id: Option<String>,
    version: Option<String>,
    description: Option<String>,
    dependencies: Vec<String>,
    provides: Vec<String>,
    breaks: Vec<String>,
    game_versions: Vec<String>,
    loader: Option<String>,
    icon_path: Option<String>,
    icon: Option<String>,
}

fn read_mod_metadata(path: &Path) -> ModMetadata {
    let mut metadata = read_mod_metadata_raw(path);
    metadata.provides.extend(read_nested_mod_ids(path));
    metadata.provides.sort();
    metadata.provides.dedup();
    metadata.icon = read_mod_icon(path, metadata.icon_path.as_deref(), metadata.id.as_deref());
    metadata
}

fn read_mod_metadata_raw(path: &Path) -> ModMetadata {
    if !path.is_file() {
        return ModMetadata::default();
    }

    if let Some(text) = read_zip_text(path, "fabric.mod.json", 256 * 1024) {
        if let Some(metadata) = parse_fabric_metadata(&text) {
            return metadata;
        }
    }
    if let Some(text) = read_zip_text(path, "quilt.mod.json", 256 * 1024) {
        if let Some(metadata) = parse_quilt_metadata(&text) {
            return metadata;
        }
    }
    if let Some(text) = read_zip_text(path, "META-INF/mods.toml", 256 * 1024) {
        if let Some(metadata) = parse_forge_metadata(&text) {
            return metadata;
        }
    }
    if let Some(text) = read_zip_text(path, "mcmod.info", 256 * 1024) {
        if let Some(metadata) = parse_mcmod_info(&text) {
            return metadata;
        }
    }
    if let Some(text) = read_zip_text(path, "litemod.json", 256 * 1024) {
        if let Some(metadata) = parse_litemod_metadata(&text) {
            return metadata;
        }
    }

    ModMetadata::default()
}

fn parse_fabric_metadata(text: &str) -> Option<ModMetadata> {
    let json: Value = serde_json::from_str(text).ok()?;
    let id = json.get("id")?.as_str()?.to_string();
    let mut metadata = ModMetadata {
        id: Some(id),
        version: json
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        description: json.get("description").and_then(json_text),
        loader: Some("fabric".to_string()),
        icon_path: json.get("icon").and_then(Value::as_str).map(str::to_string),
        ..ModMetadata::default()
    };

    if let Some(depends) = json.get("depends").and_then(Value::as_object) {
        collect_fabric_dependencies(depends, &mut metadata);
    }
    if let Some(breaks) = json.get("breaks").and_then(Value::as_object) {
        metadata.breaks = breaks.keys().cloned().collect();
    }
    if let Some(provides) = json.get("provides").and_then(Value::as_array) {
        for value in provides.iter().filter_map(Value::as_str) {
            if !value.is_empty() {
                metadata.provides.push(value.to_string());
            }
        }
    }

    Some(metadata)
}

fn parse_quilt_metadata(text: &str) -> Option<ModMetadata> {
    let json: Value = serde_json::from_str(text).ok()?;
    let loader = json.get("quilt_loader")?;
    let id = loader.get("id")?.as_str()?.to_string();
    let metadata_value = loader.get("metadata");
    let mut metadata = ModMetadata {
        id: Some(id),
        version: loader
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        description: metadata_value
            .and_then(|value| value.get("description"))
            .and_then(json_text),
        loader: Some("quilt".to_string()),
        icon_path: metadata_value
            .and_then(|value| value.get("icon"))
            .and_then(Value::as_str)
            .map(str::to_string),
        ..ModMetadata::default()
    };

    if let Some(depends) = loader.get("depends") {
        match depends {
            Value::Array(items) => {
                for item in items {
                    let Some(dep_id) = item.get("id").and_then(Value::as_str) else {
                        continue;
                    };
                    if dep_id == "minecraft" {
                        if let Some(versions) = item.get("versions") {
                            push_json_strings(versions, &mut metadata.game_versions);
                        }
                    } else if !is_builtin_dependency(dep_id) {
                        metadata.dependencies.push(dep_id.to_string());
                    }
                }
            }
            Value::Object(map) => collect_fabric_dependencies(map, &mut metadata),
            _ => {}
        }
    }
    if let Some(breaks) = loader.get("breaks") {
        match breaks {
            Value::Array(items) => {
                for item in items {
                    if let Some(id) = item.get("id").and_then(Value::as_str) {
                        metadata.breaks.push(id.to_string());
                    }
                }
            }
            Value::Object(map) => metadata.breaks.extend(map.keys().cloned()),
            _ => {}
        }
    }
    if let Some(provides) = loader.get("provides") {
        match provides {
            Value::Array(items) => {
                for item in items {
                    if let Some(value) = item.as_str() {
                        if !value.is_empty() {
                            metadata.provides.push(value.to_string());
                        }
                    }
                }
            }
            Value::Object(map) => metadata.provides.extend(map.keys().cloned()),
            _ => {}
        }
    }

    Some(metadata)
}

fn parse_forge_metadata(text: &str) -> Option<ModMetadata> {
    let value: toml::Value = toml::from_str(text).ok()?;
    let mods = value.get("mods")?.as_array()?;
    let first = mods.first()?;
    let id = first.get("modId")?.as_str()?.to_string();
    let version = first
        .get("version")
        .and_then(|value| value.as_str())
        .filter(|value| !value.contains("${"))
        .map(str::to_string);
    let description = first
        .get("description")
        .and_then(|value| value.as_str())
        .map(str::to_string);
    let loader = if text.to_lowercase().contains("neoforge") {
        "neoforge"
    } else {
        "forge"
    };
    let mut metadata = ModMetadata {
        id: Some(id),
        version,
        description,
        loader: Some(loader.to_string()),
        icon_path: first
            .get("logoFile")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        ..ModMetadata::default()
    };

    if let Some(dependencies) = value.get("dependencies").and_then(|value| value.as_table()) {
        for (_, entries) in dependencies {
            let Some(entries) = entries.as_array() else {
                continue;
            };
            for entry in entries {
                let Some(dep_id) = entry.get("modId").and_then(|value| value.as_str()) else {
                    continue;
                };
                if dep_id == "minecraft" {
                    if let Some(range) = entry.get("versionRange").and_then(|value| value.as_str())
                    {
                        metadata.game_versions.push(range.to_string());
                    }
                    continue;
                }
                if dep_id.is_empty() || is_builtin_dependency(dep_id) {
                    continue;
                }
                let mandatory = entry
                    .get("mandatory")
                    .and_then(|value| value.as_bool())
                    .unwrap_or(true);
                if mandatory {
                    metadata.dependencies.push(dep_id.to_string());
                }
            }
        }
    }

    Some(metadata)
}

fn parse_mcmod_info(text: &str) -> Option<ModMetadata> {
    let json: Value = serde_json::from_str(text).ok()?;
    let first = json.as_array()?.first()?;
    let id = first.get("modid")?.as_str()?.to_string();
    let mut metadata = ModMetadata {
        id: Some(id),
        version: first
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        description: first
            .get("description")
            .and_then(Value::as_str)
            .and_then(non_empty),
        loader: Some("forge".to_string()),
        icon_path: first
            .get("logoFile")
            .and_then(Value::as_str)
            .map(str::to_string),
        ..ModMetadata::default()
    };
    if let Some(required) = first.get("requiredMods").and_then(Value::as_array) {
        for item in required {
            if let Some(value) = item.as_str() {
                let dep_id = value.split(':').next().unwrap_or(value);
                if !is_builtin_dependency(dep_id) {
                    metadata.dependencies.push(dep_id.to_string());
                }
            }
        }
    }
    if let Some(mc_version) = first.get("mcversion").and_then(Value::as_str) {
        metadata.game_versions.push(mc_version.to_string());
    }
    Some(metadata)
}

fn parse_litemod_metadata(text: &str) -> Option<ModMetadata> {
    let json: Value = serde_json::from_str(text).ok()?;
    let name = json.get("name")?.as_str()?.to_string();
    let mut metadata = ModMetadata {
        id: Some(name),
        version: json
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        description: json
            .get("description")
            .and_then(Value::as_str)
            .and_then(non_empty),
        loader: Some("liteloader".to_string()),
        icon_path: json
            .get("logoFile")
            .and_then(Value::as_str)
            .map(str::to_string),
        ..ModMetadata::default()
    };
    if let Some(mc_version) = json.get("mcversion").and_then(Value::as_str) {
        metadata.game_versions.push(mc_version.to_string());
    }
    Some(metadata)
}

fn collect_fabric_dependencies(
    depends: &serde_json::Map<String, Value>,
    metadata: &mut ModMetadata,
) {
    for (key, value) in depends {
        if key == "minecraft" {
            push_json_strings(value, &mut metadata.game_versions);
        } else if !is_builtin_dependency(key) {
            metadata.dependencies.push(key.clone());
        }
    }
}

fn push_json_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => {
            if !text.is_empty() {
                out.push(text.to_string());
            }
        }
        Value::Array(items) => {
            for item in items {
                if let Some(text) = item.as_str() {
                    if !text.is_empty() {
                        out.push(text.to_string());
                    }
                }
            }
        }
        _ => {}
    }
}

fn json_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => non_empty(text),
        Value::Object(object) => object
            .get("text")
            .and_then(Value::as_str)
            .and_then(non_empty),
        _ => None,
    }
}

fn is_builtin_dependency(id: &str) -> bool {
    matches!(
        id,
        "minecraft"
            | "fabricloader"
            | "fabric-loader"
            | "fabric-api"
            | "fabric_api"
            | "java"
            | "forge"
            | "neoforge"
            | "quilt_loader"
            | "quilted_fabric_api"
            | "mixinextras"
    )
}

fn normalized_token(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

pub fn analyze_mods(game_dir: &str) -> Result<Vec<ModIssue>, String> {
    let entries = scan_resources(game_dir, "mod")?;
    let mut by_id: HashMap<String, Vec<&ResourceEntry>> = HashMap::new();
    for entry in &entries {
        if let Some(id) = entry.mod_id.as_deref() {
            by_id.entry(id.to_lowercase()).or_default().push(entry);
        }
    }

    let mut issues = Vec::new();
    for (id, group) in &by_id {
        if group.len() > 1 {
            issues.push(ModIssue {
                kind: "duplicate".to_string(),
                mod_name: group[0].name.clone(),
                mod_id: Some(id.clone()),
                message: format!(
                    "同名模组出现了 {} 次：{}。它们可能会打架。",
                    group.len(),
                    group
                        .iter()
                        .map(|entry| entry.name.clone())
                        .collect::<Vec<_>>()
                        .join("、")
                ),
                dependency: None,
            });
        }
    }

    let mut by_provided: HashMap<String, Vec<&ResourceEntry>> = HashMap::new();
    for entry in &entries {
        for provided in &entry.provides {
            by_provided
                .entry(provided.to_lowercase())
                .or_default()
                .push(entry);
        }
    }

    for entry in &entries {
        for dependency in &entry.dependencies {
            let dependency_key = dependency.to_lowercase();
            let by_meta = by_id
                .get(&dependency_key)
                .or_else(|| by_provided.get(&dependency_key));
            let dependency_token = normalized_token(dependency);
            let by_file: Vec<&ResourceEntry> = if by_meta.is_none() && !dependency_token.is_empty()
            {
                entries
                    .iter()
                    .filter(|candidate| {
                        normalized_token(&candidate.name).contains(&dependency_token)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let found = by_meta.or_else(|| (!by_file.is_empty()).then_some(&by_file));
            match found {
                None => issues.push(ModIssue {
                    kind: "missing-dependency".to_string(),
                    mod_name: entry.name.clone(),
                    mod_id: entry.mod_id.clone(),
                    message: format!("缺少前置：{dependency}。"),
                    dependency: Some(dependency.clone()),
                }),
                Some(group) if group.iter().all(|candidate| !candidate.enabled) => {
                    issues.push(ModIssue {
                        kind: "disabled-dependency".to_string(),
                        mod_name: entry.name.clone(),
                        mod_id: entry.mod_id.clone(),
                        message: format!("前置 {dependency} 已安装，但被停用了。"),
                        dependency: Some(dependency.clone()),
                    });
                }
                _ => {}
            }
        }
    }

    issues.truncate(80);
    Ok(issues)
}

fn read_zip_text(path: &Path, member: &str, limit: u64) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut entry = archive.by_name(member).ok()?;
    let mut bytes = Vec::new();
    entry.by_ref().take(limit).read_to_end(&mut bytes).ok()?;
    String::from_utf8(bytes).ok()
}

fn zip_text_bytes(bytes: &[u8], member: &str) -> Option<String> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).ok()?;
    let mut entry = archive.by_name(member).ok()?;
    let mut text = Vec::new();
    entry
        .by_ref()
        .take(256 * 1024)
        .read_to_end(&mut text)
        .ok()?;
    String::from_utf8(text).ok()
}

fn read_nested_mod_ids(path: &Path) -> Vec<String> {
    let mut result = Vec::new();
    let Ok(file) = File::open(path) else {
        return result;
    };
    let Ok(mut archive) = ZipArchive::new(file) else {
        return result;
    };
    let names: Vec<String> = archive
        .file_names()
        .filter(|name| {
            (name.starts_with("META-INF/jars/") || name.starts_with("META-INF/jarjar/"))
                && name.to_lowercase().ends_with(".jar")
        })
        .map(str::to_string)
        .collect();

    for name in names {
        let Ok(mut entry) = archive.by_name(&name) else {
            continue;
        };
        let mut bytes = Vec::new();
        if entry
            .by_ref()
            .take(4 * 1024 * 1024)
            .read_to_end(&mut bytes)
            .is_err()
        {
            continue;
        }
        let mut metadata = None;
        if let Some(text) = zip_text_bytes(&bytes, "fabric.mod.json") {
            metadata = parse_fabric_metadata(&text);
        }
        if metadata.is_none() {
            if let Some(text) = zip_text_bytes(&bytes, "quilt.mod.json") {
                metadata = parse_quilt_metadata(&text);
            }
        }
        if metadata.is_none() {
            if let Some(text) = zip_text_bytes(&bytes, "META-INF/mods.toml") {
                metadata = parse_forge_metadata(&text);
            }
        }
        if metadata.is_none() {
            if let Some(text) = zip_text_bytes(&bytes, "mcmod.info") {
                metadata = parse_mcmod_info(&text);
            }
        }
        if let Some(metadata) = metadata {
            if let Some(id) = metadata.id {
                result.push(id);
            }
            result.extend(metadata.provides);
        }
    }

    result
}

fn read_mod_icon(path: &Path, icon_path: Option<&str>, mod_id: Option<&str>) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    let mut hasher = Sha1::new();
    hasher.update(path.to_string_lossy().as_bytes());
    hasher.update(modified.to_string().as_bytes());
    hasher.update(icon_path.unwrap_or_default().as_bytes());
    let hash = hex_bytes(hasher.finalize());

    let cache_dir = dirs::cache_dir()?.join("RipplesLauncher").join("icons");
    fs::create_dir_all(&cache_dir).ok()?;

    let mut candidates = Vec::new();
    if let Some(value) = icon_path {
        let value = value.trim_start_matches('/');
        if !value.is_empty() {
            candidates.push(value.to_string());
        }
    }
    for candidate in ["icon.png", "logo.png", "pack.png"] {
        candidates.push(candidate.to_string());
    }
    if let Some(id) = mod_id {
        candidates.push(format!("assets/{id}/icon.png"));
        candidates.push(format!("assets/{id}/logo.png"));
    }

    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut seen = HashSet::new();
    for candidate in candidates {
        if !seen.insert(candidate.clone()) {
            continue;
        }
        let extension = Path::new(&candidate)
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_lowercase)
            .filter(|value| matches!(value.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif"))
            .unwrap_or_else(|| "png".to_string());
        let cached = cache_dir.join(format!("{hash}.{extension}"));
        if cached.is_file() {
            return Some(cached.to_string_lossy().to_string());
        }
        let Ok(mut entry) = archive.by_name(&candidate) else {
            continue;
        };
        let mut bytes = Vec::new();
        if entry
            .by_ref()
            .take(512 * 1024)
            .read_to_end(&mut bytes)
            .is_err()
        {
            continue;
        }
        if bytes.is_empty() {
            continue;
        }
        fs::write(&cached, &bytes).ok()?;
        return Some(cached.to_string_lossy().to_string());
    }
    None
}

fn hex_bytes(bytes: impl AsRef<[u8]>) -> String {
    let mut text = String::new();
    for byte in bytes.as_ref() {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

fn directory_size(path: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(metadata) = entry.metadata() {
                total += metadata.len();
            }
        }
    }
    total
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn delete_instance(game_dir: &str, instance_id: &str) -> Result<(), String> {
    if instance_id.is_empty()
        || instance_id.contains("..")
        || instance_id.contains('/')
        || instance_id.contains('\\')
    {
        return Err("这个名字里藏着不该有的小路……人家不敢动。".to_string());
    }

    let versions = PathBuf::from(game_dir).join("versions");
    let target = versions.join(instance_id);
    if !target.is_dir() {
        return Err("人家没有找到这个世界的小房间……".to_string());
    }

    let canonical_versions = versions
        .canonicalize()
        .map_err(|error| format!("人家找不到 versions 的位置……{error}"))?;
    let canonical_target = target
        .canonicalize()
        .map_err(|error| format!("人家找不到这个世界的位置……{error}"))?;
    if !canonical_target.starts_with(&canonical_versions) {
        return Err("这条路不属于 versions……人家不敢动它。".to_string());
    }

    trash::delete(&canonical_target)
        .map_err(|error| format!("人家想把它轻轻放进回收站，可是没有成功……{error}"))?;
    Ok(())
}

pub fn delete_resources(game_dir: &str, paths: Vec<String>) -> Result<usize, String> {
    let canonical_game = PathBuf::from(game_dir)
        .canonicalize()
        .map_err(|error| format!("人家找不到这个世界的位置……{error}"))?;
    let mut deleted = 0;
    for raw in paths {
        let Ok(path) = PathBuf::from(&raw).canonicalize() else {
            continue;
        };
        if !path.starts_with(&canonical_game) {
            return Err("这条路不在这个世界里……人家不敢动它。".to_string());
        }
        let parent_name = path
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if !matches!(
            parent_name,
            "mods" | "resourcepacks" | "shaderpacks" | "datapacks"
        ) {
            return Err("这个位置不在人家认识的小抽屉里……".to_string());
        }
        trash::delete(&path).map_err(|error| format!("{raw} 没有放进回收站……{error}"))?;
        deleted += 1;
    }
    Ok(deleted)
}

pub fn read_log_tail(game_dir: &str, max_lines: usize) -> Result<LogTail, String> {
    let game_dir = PathBuf::from(game_dir);
    let logs_dir = game_dir.join("logs");
    let latest = logs_dir.join("latest.log");
    let path = if latest.is_file() {
        latest
    } else {
        newest_log(&logs_dir)
            .ok_or_else(|| "这一页还是空的……人家还没有找到 latest.log。".to_string())?
    };

    let (lines, truncated) = read_text_tail(&path, max_lines)?;
    Ok(LogTail {
        path: path.to_string_lossy().to_string(),
        lines,
        truncated,
    })
}

pub fn read_latest_crash_report(game_dir: &str) -> Result<Option<CrashReport>, String> {
    let game_dir = PathBuf::from(game_dir);
    let crash_dir = game_dir.join("crash-reports");
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&crash_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_lowercase();
            if extension == "txt" || extension == "log" {
                candidates.push(path);
            }
        }
    }

    let latest_log = game_dir.join("logs").join("latest.log");
    let (path, kind) = if let Some(path) = candidates.into_iter().max_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    }) {
        (path, "crash-report".to_string())
    } else if latest_log.is_file() {
        (latest_log, "log".to_string())
    } else {
        return Ok(None);
    };

    let (lines, truncated) = read_text_tail(&path, 800)?;
    Ok(Some(CrashReport {
        path: path.to_string_lossy().to_string(),
        kind,
        lines,
        truncated,
    }))
}

fn read_text_tail(path: &Path, max_lines: usize) -> Result<(Vec<String>, bool), String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let length = file.metadata().map_err(|error| error.to_string())?.len();
    let read_limit = 512 * 1024;
    let start = length.saturating_sub(read_limit);
    file.seek(SeekFrom::Start(start))
        .map_err(|error| error.to_string())?;

    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<String> = text
        .lines()
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();

    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }

    let max_lines = max_lines.clamp(40, 4000);
    let mut truncated = start > 0;
    if lines.len() > max_lines {
        lines = lines.split_off(lines.len() - max_lines);
        truncated = true;
    }

    Ok((lines, truncated))
}

fn newest_log(logs_dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(logs_dir).ok()?;
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .map(|extension| extension.eq_ignore_ascii_case("log"))
                    .unwrap_or(false)
        })
        .max_by_key(|path| {
            fs::metadata(path)
                .and_then(|metadata| metadata.modified())
                .ok()
        })
}

pub fn install_mod(game_dir: &str, source_path: &str) -> Result<String, String> {
    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }
    let source = PathBuf::from(source_path);
    if !source.is_file() {
        return Err("人家没有找到这个文件……它是不是已经不在原位了？".to_string());
    }
    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if extension != "jar" && extension != "litemod" {
        return Err("现在只把 .jar / .litemod 放进 mods ……".to_string());
    }
    let Some(file_name) = source.file_name() else {
        return Err("这个文件没有名字，人家不知道怎么称呼它。".to_string());
    };
    let mods_dir = game_dir.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|error| error.to_string())?;
    let target = mods_dir.join(file_name);
    if target.exists() {
        return Err("mods 里已经有一个同名的小家伙了……人家不想把它们弄混。".to_string());
    }
    fs::copy(&source, &target).map_err(|error| error.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

#[derive(Default)]
struct ExportStats {
    files: usize,
    bytes: u64,
}

const MAX_EXPORT_FILES: usize = 50_000;
const MAX_EXPORT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

pub fn export_instance(game_dir: &str, instance_id: &str) -> Result<ExportResult, String> {
    if instance_id.is_empty()
        || instance_id.contains("..")
        || instance_id.contains('/')
        || instance_id.contains('\\')
    {
        return Err("这个名字里藏着不该有的小路……人家不敢打包。".to_string());
    }

    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }
    let version_dir = game_dir.join("versions").join(instance_id);
    if !version_dir.is_dir() {
        return Err("人家没有找到这个世界的版本小房间。".to_string());
    }
    let version_json = find_version_json(&version_dir)
        .ok_or_else(|| "这个世界的版本 JSON 不在……人家不知道该把哪一页放进去。".to_string())?;

    let export_root = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RipplesLauncher")
        .join("exports");
    fs::create_dir_all(&export_root).map_err(|error| error.to_string())?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let safe_name = sanitize_file_name(instance_id);
    let output_path = export_root.join(format!("{safe_name}-{timestamp}.zip"));
    let file = File::create(&output_path).map_err(|error| error.to_string())?;
    let mut archive = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut stats = ExportStats::default();

    let manifest = serde_json::json!({
        "format": "ripples-local-v1",
        "name": instance_id,
        "createdAt": timestamp,
        "note": "Local export. RipplesLauncher does not download or distribute game content."
    });
    archive
        .start_file("ripples-manifest.json", options)
        .map_err(|error| error.to_string())?;
    archive
        .write_all(manifest.to_string().as_bytes())
        .map_err(|error| error.to_string())?;

    let version_json_name = version_json
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(instance_id);
    add_zip_file(
        &mut archive,
        &version_json,
        &format!("versions/{instance_id}/{version_json_name}"),
        options,
        &mut stats,
    )?;
    let version_jar = version_dir.join(format!("{instance_id}.jar"));
    add_zip_file(
        &mut archive,
        &version_jar,
        &format!("versions/{instance_id}/{instance_id}.jar"),
        options,
        &mut stats,
    )?;

    for folder in [
        "mods",
        "config",
        "resourcepacks",
        "shaderpacks",
        "datapacks",
    ] {
        add_zip_dir(
            &mut archive,
            &game_dir.join(folder),
            folder,
            options,
            &mut stats,
        )?;
    }
    for file_name in ["options.txt", "servers.dat"] {
        add_zip_file(
            &mut archive,
            &game_dir.join(file_name),
            file_name,
            options,
            &mut stats,
        )?;
    }

    let file = archive.finish().map_err(|error| error.to_string())?;
    let bytes = file.metadata().map(|metadata| metadata.len()).unwrap_or(0);
    Ok(ExportResult {
        path: output_path.to_string_lossy().to_string(),
        files: stats.files,
        bytes,
    })
}

pub fn export_mrpack(game_dir: &str, instance_id: &str) -> Result<ExportResult, String> {
    if instance_id.is_empty()
        || instance_id.contains("..")
        || instance_id.contains('/')
        || instance_id.contains('\\')
    {
        return Err("这个名字里藏着不该有的小路……人家不敢打包。".to_string());
    }

    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }
    let version_dir = game_dir.join("versions").join(instance_id);
    if !version_dir.is_dir() {
        return Err("人家没有找到这个世界的版本小房间。".to_string());
    }
    let version_json = find_version_json(&version_dir)
        .ok_or_else(|| "这个世界的版本 JSON 不在……人家不知道该写哪个游戏版本。".to_string())?;
    let version_value: Value = fs::read_to_string(&version_json)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null);
    let minecraft_version = version_value
        .get("inheritsFrom")
        .and_then(Value::as_str)
        .or_else(|| version_value.get("id").and_then(Value::as_str))
        .unwrap_or_default()
        .to_string();

    let export_root = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RipplesLauncher")
        .join("exports");
    fs::create_dir_all(&export_root).map_err(|error| error.to_string())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let safe_name = sanitize_file_name(instance_id);
    let output_path = export_root.join(format!("{safe_name}-{timestamp}.mrpack"));
    let file = File::create(&output_path).map_err(|error| error.to_string())?;
    let mut archive = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut stats = ExportStats::default();

    let mut dependencies = serde_json::Map::new();
    if !minecraft_version.is_empty() {
        dependencies.insert("minecraft".to_string(), Value::String(minecraft_version));
    }
    let index = serde_json::json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": instance_id,
        "summary": "Local export from RipplesLauncher",
        "files": [],
        "dependencies": Value::Object(dependencies),
    });
    archive
        .start_file("modrinth.index.json", options)
        .map_err(|error| error.to_string())?;
    archive
        .write_all(index.to_string().as_bytes())
        .map_err(|error| error.to_string())?;

    for folder in [
        "mods",
        "config",
        "resourcepacks",
        "shaderpacks",
        "datapacks",
    ] {
        add_zip_dir(
            &mut archive,
            &game_dir.join(folder),
            &format!("overrides/{folder}"),
            options,
            &mut stats,
        )?;
    }
    for file_name in ["options.txt", "servers.dat"] {
        add_zip_file(
            &mut archive,
            &game_dir.join(file_name),
            &format!("overrides/{file_name}"),
            options,
            &mut stats,
        )?;
    }

    let file = archive.finish().map_err(|error| error.to_string())?;
    let bytes = file.metadata().map(|metadata| metadata.len()).unwrap_or(0);
    Ok(ExportResult {
        path: output_path.to_string_lossy().to_string(),
        files: stats.files,
        bytes,
    })
}

fn add_zip_file(
    archive: &mut ZipWriter<File>,
    source: &Path,
    archive_name: &str,
    options: SimpleFileOptions,
    stats: &mut ExportStats,
) -> Result<(), String> {
    if !source.is_file() {
        return Ok(());
    }
    if stats.files >= MAX_EXPORT_FILES || stats.bytes >= MAX_EXPORT_BYTES {
        return Err("这个包太大了……人家怕装不下，先少放一点吧。".to_string());
    }
    archive
        .start_file(archive_name, options)
        .map_err(|error| error.to_string())?;
    let mut file = File::open(source).map_err(|error| error.to_string())?;
    let copied = std::io::copy(&mut file, archive).map_err(|error| error.to_string())?;
    stats.files += 1;
    stats.bytes += copied;
    Ok(())
}

fn add_zip_dir(
    archive: &mut ZipWriter<File>,
    root: &Path,
    prefix: &str,
    options: SimpleFileOptions,
    stats: &mut ExportStats,
) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(root) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let archive_name = format!("{prefix}/{name}");
        if file_type.is_dir() {
            if matches!(
                name.as_str(),
                "natives-rl" | "logs" | "crash-reports" | "screenshots"
            ) {
                continue;
            }
            add_zip_dir(archive, &path, &archive_name, options, stats)?;
        } else if file_type.is_file() {
            add_zip_file(archive, &path, &archive_name, options, stats)?;
        }
    }
    Ok(())
}

fn sanitize_file_name(name: &str) -> String {
    let mut output = String::new();
    for character in name.chars() {
        if character.is_alphanumeric() || matches!(character, '-' | '_' | '.') {
            output.push(character);
        } else {
            output.push('_');
        }
    }
    let trimmed = output.trim_matches('.').trim_matches('_');
    if trimmed.is_empty() {
        "instance".to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

pub fn import_modpack(
    game_dir: &str,
    archive_path: &str,
    name: Option<&str>,
) -> Result<ImportResult, String> {
    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }
    let archive_path = PathBuf::from(archive_path);
    if !archive_path.is_file() {
        return Err("人家没有找到那个整合包……路径对吗？".to_string());
    }
    let extension = archive_path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if extension != "zip" && extension != "mrpack" {
        return Err("现在只认识 .zip 和 .mrpack 这两种行囊……".to_string());
    }

    let pack_name = if let Some(raw) = name {
        sanitize_pack_name(raw)
            .ok_or_else(|| "这个整合包名字里藏着不该有的小路……换一个名字吧。".to_string())?
    } else if let Some(manifest_name) = read_manifest_name(&archive_path) {
        sanitize_pack_name(&manifest_name).unwrap_or_else(|| "整合包".to_string())
    } else {
        archive_path
            .file_stem()
            .and_then(|value| value.to_str())
            .and_then(sanitize_pack_name)
            .unwrap_or_else(|| "整合包".to_string())
    };

    let target = game_dir.join("versions").join(&pack_name);
    if target.exists() {
        return Err(format!(
            "已经有一个叫「{pack_name}」的世界了……人家不想把它弄混。"
        ));
    }
    fs::create_dir_all(&target).map_err(|error| error.to_string())?;

    let result = import_modpack_inner(&archive_path, &target, &pack_name);
    if result.is_err() {
        let _ = fs::remove_dir_all(&target);
    }
    result
}

fn import_modpack_inner(
    archive_path: &Path,
    target: &Path,
    pack_name: &str,
) -> Result<ImportResult, String> {
    let file = File::open(archive_path).map_err(|error| error.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|error| error.to_string())?;
    let prefix = find_override_prefix(&mut archive);
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut missing = Vec::new();
    let mut seen_missing = HashSet::new();

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let entry_name = enclosed.to_string_lossy().replace('\\', "/");
        let relative = if prefix.is_empty() {
            if is_manifest_file(&entry_name)
                || entry_name.starts_with("overrides/")
                || entry_name.starts_with("client-overrides/")
                || entry_name.starts_with("minecraft/")
                || entry_name.starts_with(".minecraft/")
            {
                continue;
            }
            entry_name
        } else {
            let Some(stripped) = entry_name.strip_prefix(prefix.as_str()) else {
                continue;
            };
            stripped.to_string()
        };
        let relative = relative.trim_start_matches('/');
        if relative.is_empty() || relative.contains("..") {
            continue;
        }
        if files >= 50_000 || bytes >= 2 * 1024 * 1024 * 1024 {
            return Err("这个整合包太大了……人家怕装不下，先少放一点吧。".to_string());
        }

        let destination = target.join(relative);
        if !destination.starts_with(target) {
            continue;
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut output = File::create(&destination).map_err(|error| error.to_string())?;
        let copied = std::io::copy(&mut entry, &mut output).map_err(|error| error.to_string())?;
        files += 1;
        bytes += copied;
    }

    if let Some(text) = read_zip_text(archive_path, "modrinth.index.json", 512 * 1024) {
        if let Ok(json) = serde_json::from_str::<Value>(&text) {
            if let Some(entries) = json.get("files").and_then(Value::as_array) {
                for entry in entries {
                    if let Some(path) = entry.get("path").and_then(Value::as_str) {
                        if !target.join(path).is_file() && seen_missing.insert(path.to_string()) {
                            missing.push(path.to_string());
                        }
                    }
                }
            }
        }
    }
    if let Some(text) = read_zip_text(archive_path, "manifest.json", 512 * 1024) {
        if let Ok(json) = serde_json::from_str::<Value>(&text) {
            if let Some(entries) = json.get("files").and_then(Value::as_array) {
                for entry in entries {
                    let project = entry.get("projectID").and_then(Value::as_u64);
                    let file = entry.get("fileID").and_then(Value::as_u64);
                    if let (Some(project), Some(file)) = (project, file) {
                        let label =
                            format!("CurseForge projectID {project} / fileID {file}（需要手动补）");
                        if seen_missing.insert(label.clone()) {
                            missing.push(label);
                        }
                    }
                }
            }
        }
    }
    if !has_version_json(&target.join("versions")) {
        let label = format!("versions/{pack_name}/{pack_name}.json（压缩包内没有版本 JSON）");
        if seen_missing.insert(label.clone()) {
            missing.push(label);
        }
    }

    let report_path = target.join("ripples-import-report.txt");
    let mut report = String::new();
    report.push_str("RipplesLauncher local import report\n");
    report.push_str(&format!("pack: {pack_name}\n"));
    report.push_str(&format!("format: {}\n", detect_pack_format(archive_path)));
    report.push_str(&format!("files: {files}\n"));
    report.push_str(&format!("bytes: {bytes}\n"));
    report.push_str("missing:\n");
    for item in &missing {
        report.push_str("- ");
        report.push_str(item);
        report.push('\n');
    }
    fs::write(&report_path, report).map_err(|error| error.to_string())?;

    Ok(ImportResult {
        name: pack_name.to_string(),
        target_dir: target.to_string_lossy().to_string(),
        files,
        missing,
        report_path: report_path.to_string_lossy().to_string(),
    })
}

fn find_override_prefix(archive: &mut ZipArchive<File>) -> String {
    for index in 0..archive.len() {
        let Ok(entry) = archive.by_index(index) else {
            continue;
        };
        let name = entry.name().replace('\\', "/");
        for prefix in [
            "overrides/",
            "client-overrides/",
            "minecraft/",
            ".minecraft/",
        ] {
            if name.starts_with(prefix) {
                return prefix.to_string();
            }
        }
    }
    String::new()
}

fn read_manifest_name(path: &Path) -> Option<String> {
    for member in ["modrinth.index.json", "manifest.json", "modpack.json"] {
        if let Some(text) = read_zip_text(path, member, 256 * 1024) {
            if let Ok(json) = serde_json::from_str::<Value>(&text) {
                if let Some(name) = json.get("name").and_then(Value::as_str).and_then(non_empty) {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn detect_pack_format(path: &Path) -> &'static str {
    if read_zip_text(path, "modrinth.index.json", 64).is_some() {
        "modrinth"
    } else if read_zip_text(path, "manifest.json", 64).is_some() {
        "curseforge"
    } else if read_zip_text(path, "mmc-pack.json", 64).is_some() {
        "multimc"
    } else if read_zip_text(path, "modpack.json", 64).is_some() {
        "hmcl"
    } else {
        "archive"
    }
}

fn sanitize_pack_name(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return None;
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        return None;
    }
    if trimmed.chars().any(|character| {
        character.is_control() || matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*')
    }) {
        return None;
    }
    let cleaned = trimmed
        .trim_matches(|character| character == '.' || character == ' ')
        .to_string();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.chars().take(80).collect())
    }
}

fn is_manifest_file(name: &str) -> bool {
    matches!(
        name,
        "modrinth.index.json"
            | "manifest.json"
            | "mmc-pack.json"
            | "modpack.json"
            | "ripples-manifest.json"
            | "modpack.zip"
            | "modpack.mrpack"
    )
}

fn has_version_json(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            fs::read_dir(&path)
                .map(|children| {
                    children.flatten().any(|child| {
                        child
                            .path()
                            .extension()
                            .map(|extension| extension.eq_ignore_ascii_case("json"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
        } else {
            path.extension()
                .map(|extension| extension.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fabric_metadata() {
        let metadata = parse_fabric_metadata(
            r#"{"id":"sodium","version":"0.5.11","description":"Fast renderer","depends":{"minecraft":">=1.21","fabricloader":">=0.15","fabric-api":"*"}}"#,
        )
        .expect("fabric metadata");
        assert_eq!(metadata.id.as_deref(), Some("sodium"));
        assert_eq!(metadata.loader.as_deref(), Some("fabric"));
        assert!(metadata.dependencies.is_empty());
        assert_eq!(metadata.game_versions, vec![">=1.21"]);
    }

    #[test]
    fn parses_forge_metadata() {
        let text = r#"
modLoader="javafml"
loaderVersion="[47,)"
[[mods]]
modId="examplemod"
version="1.0.0"
displayName="Example"
description="Example mod"
[[dependencies.examplemod]]
modId="minecraft"
mandatory=true
versionRange="[1.20.1,1.21)"
ordering="NONE"
side="BOTH"
[[dependencies.examplemod]]
modId="othermod"
mandatory=true
versionRange="[1.0,)"
ordering="NONE"
side="BOTH"
"#;
        let metadata = parse_forge_metadata(text).expect("forge metadata");
        assert_eq!(metadata.id.as_deref(), Some("examplemod"));
        assert_eq!(metadata.dependencies, vec!["othermod"]);
        assert_eq!(metadata.game_versions, vec!["[1.20.1,1.21)"]);
    }

    #[test]
    fn imports_local_modpack_overrides() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        assert!(sanitize_pack_name("../evil").is_none());
        assert_eq!(sanitize_pack_name("My Pack"), Some("My Pack".to_string()));

        let root = std::env::temp_dir().join(format!("ripples-import-{}", std::process::id()));
        let game = root.join("game");
        fs::create_dir_all(&game).expect("game dir");
        let archive_path = root.join("pack.zip");
        let file = File::create(&archive_path).expect("archive");
        let mut archive = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        archive
            .start_file("overrides/mods/example.jar", options)
            .unwrap();
        archive.write_all(b"fake mod").unwrap();
        archive
            .start_file("overrides/options.txt", options)
            .unwrap();
        archive.write_all(b"lang:zh_cn").unwrap();
        archive.finish().unwrap();

        let result = import_modpack(
            game.to_str().unwrap(),
            archive_path.to_str().unwrap(),
            Some("TestPack"),
        )
        .expect("import");
        assert_eq!(result.name, "TestPack");
        assert!(Path::new(&result.target_dir)
            .join("mods/example.jar")
            .is_file());
        assert!(!result.missing.is_empty());
        assert!(Path::new(&result.report_path).is_file());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore]
    fn analyze_local_mods() {
        let Ok(path) = std::env::var("RL_TEST_MODS") else {
            return;
        };
        let issues = analyze_mods(&path).expect("analyze");
        for issue in issues {
            println!(
                "{} | {} | {} | {:?}",
                issue.kind, issue.mod_name, issue.message, issue.dependency
            );
        }
    }

    #[test]
    fn reads_save_size_and_icon() {
        let root = std::env::temp_dir().join(format!(
            "ripples-save-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        let world = root.join("saves").join("world");
        fs::create_dir_all(&world).unwrap();
        fs::write(world.join("level.dat"), vec![0u8; 256]).unwrap();
        fs::write(world.join("icon.png"), b"\x89PNG\r\n\x1a\nfake").unwrap();

        let entries = scan_resources(root.to_str().unwrap(), "save").unwrap();
        assert_eq!(entries.len(), 1);
        assert!(entries[0].size >= 256);
        let icon = entries[0].icon.as_deref().expect("save icon");
        assert!(Path::new(icon).is_file());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn recognizes_bundled_mod_dependencies() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = std::env::temp_dir().join(format!(
            "ripples-jarjar-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();

        let mut nested = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default();
        nested.start_file("META-INF/mods.toml", options).unwrap();
        nested
            .write_all(
                b"modLoader=\"javafml\"\n[[mods]]\nmodId=\"expandability\"\nversion=\"9.0.4\"\n",
            )
            .unwrap();
        let nested_bytes = nested.finish().unwrap().into_inner();

        let file = File::create(mods.join("artifacts.jar")).unwrap();
        let mut parent = ZipWriter::new(file);
        parent.start_file("META-INF/mods.toml", options).unwrap();
        parent
            .write_all(
                b"modLoader=\"javafml\"\n[[mods]]\nmodId=\"artifacts\"\nversion=\"9.5.16\"\n[[dependencies.artifacts]]\nmodId=\"expandability\"\nmandatory=true\n",
            )
            .unwrap();
        parent
            .start_file("META-INF/jars/expandability.jar", options)
            .unwrap();
        parent.write_all(&nested_bytes).unwrap();
        parent.finish().unwrap();

        let issues = analyze_mods(root.to_str().unwrap()).expect("analyze");
        assert!(
            !issues
                .iter()
                .any(|issue| issue.dependency.as_deref() == Some("expandability")),
            "{issues:?}"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_mod_icon() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = std::env::temp_dir().join(format!(
            "ripples-icon-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&root).unwrap();
        let jar = root.join("demo.jar");
        let file = File::create(&jar).unwrap();
        let mut archive = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        archive.start_file("fabric.mod.json", options).unwrap();
        archive
            .write_all(br#"{"id":"demo","version":"1.0.0","icon":"assets/demo/icon.png"}"#)
            .unwrap();
        archive.start_file("assets/demo/icon.png", options).unwrap();
        archive.write_all(b"\x89PNG\r\n\x1a\nfake").unwrap();
        archive.finish().unwrap();

        let metadata = read_mod_metadata(&jar);
        let icon = metadata.icon.expect("cached icon");
        assert!(Path::new(&icon).is_file());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_isolated_instance_content() {
        let root = std::env::temp_dir().join(format!(
            "ripples-isolated-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        let versions = root.join("versions");
        let isolated = versions.join("CREATE");
        let shared = versions.join("1.20.1");
        fs::create_dir_all(isolated.join("mods")).unwrap();
        fs::create_dir_all(isolated.join("saves").join("world")).unwrap();
        fs::create_dir_all(isolated.join("resourcepacks")).unwrap();
        fs::create_dir_all(isolated.join("shaderpacks")).unwrap();
        fs::write(isolated.join("resourcepacks").join("pack.zip"), b"zip").unwrap();
        fs::write(isolated.join("shaderpacks").join("shader.zip"), b"zip").unwrap();
        fs::create_dir_all(&shared).unwrap();
        fs::write(isolated.join("mods").join("example.jar"), b"mod").unwrap();
        fs::write(
            isolated.join("CREATE.json"),
            r#"{"id":"CREATE","mainClass":"net.minecraft.client.main.Main","inheritsFrom":"1.20.1"}"#,
        )
        .unwrap();
        fs::write(
            shared.join("1.20.1.json"),
            r#"{"id":"1.20.1","mainClass":"net.minecraft.client.main.Main"}"#,
        )
        .unwrap();

        let result = scan_instances(Some(root.to_str().unwrap())).expect("scan");
        let create = result
            .iter()
            .find(|item| item.id == "CREATE")
            .expect("CREATE instance");
        assert!(create.isolated);
        assert_eq!(Path::new(&create.content_dir), isolated.as_path());
        assert_eq!(create.mod_count, 1);
        assert_eq!(create.save_count, 1);
        assert_eq!(create.resource_pack_count, 1);
        assert_eq!(create.shader_pack_count, 1);

        let vanilla = result
            .iter()
            .find(|item| item.id == "1.20.1")
            .expect("vanilla instance");
        assert!(!vanilla.isolated);
        assert_eq!(Path::new(&vanilla.content_dir), root.as_path());
        assert_eq!(vanilla.mod_count, 0);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn toggles_version_isolation_without_deleting_content() {
        let root = std::env::temp_dir().join(format!(
            "ripples-isolation-toggle-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        let version = root.join("versions").join("TEST");
        fs::create_dir_all(&version).unwrap();
        let root_text = root.to_string_lossy().to_string();

        let on = set_version_isolation(&root_text, "TEST", true).expect("enable");
        assert!(on.isolated);
        assert!(version.join("mods").is_dir());
        assert!(version.join("saves").is_dir());

        fs::write(version.join("mods").join("example.jar"), b"mod").unwrap();
        let kept = set_version_isolation(&root_text, "TEST", false).expect("keep");
        assert!(kept.isolated);
        assert!(version.join("mods").join("example.jar").is_file());

        fs::remove_file(version.join("mods").join("example.jar")).unwrap();
        let off = set_version_isolation(&root_text, "TEST", false).expect("disable");
        assert!(!off.isolated);
        assert!(!version.join("mods").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore]
    fn scan_local_minecraft() {
        let Ok(appdata) = std::env::var("APPDATA") else {
            return;
        };
        let root = Path::new(&appdata).join(".minecraft");
        if !root.is_dir() {
            return;
        }
        let list = scan_instances(Some(root.to_str().unwrap())).expect("scan");
        for item in list {
            println!(
                "{} isolated={} content={} mods={} saves={} rp={} sp={}",
                item.id,
                item.isolated,
                item.content_dir,
                item.mod_count,
                item.save_count,
                item.resource_pack_count,
                item.shader_pack_count
            );
        }
    }
}
