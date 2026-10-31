use crate::model::{CrashReport, InstanceSummary, LogTail, ModIssue, ResourceEntry};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use zip::ZipArchive;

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
        b.last_modified
            .cmp(&a.last_modified)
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
        let mod_count = count_entries(&game_dir.join("mods"), is_enabled_mod);
        let resource_pack_count =
            count_entries(&game_dir.join("resourcepacks"), is_enabled_resource_pack);
        let shader_pack_count =
            count_entries(&game_dir.join("shaderpacks"), is_enabled_resource_pack);
        let save_count = count_entries(&game_dir.join("saves"), |path| path.is_dir());

        let last_modified = fs::metadata(&json_path)
            .or_else(|_| fs::metadata(&version_dir))
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);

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
            version_dir: version_dir.to_string_lossy().to_string(),
            mod_count,
            resource_pack_count,
            shader_pack_count,
            save_count,
            last_modified,
            has_assets,
            java_version,
        });
    }
    result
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

        result.push(ResourceEntry {
            name,
            path: path.to_string_lossy().to_string(),
            enabled,
            size,
            kind: kind.to_string(),
            description,
            mod_id: metadata.id,
            version: metadata.version,
            dependencies: metadata.dependencies,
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
    ResourceEntry {
        name,
        path: path.to_string_lossy().to_string(),
        enabled,
        size: resource_size(path),
        kind: kind.to_string(),
        description,
        mod_id: metadata.id,
        version: metadata.version,
        dependencies: metadata.dependencies,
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
    breaks: Vec<String>,
    game_versions: Vec<String>,
    loader: Option<String>,
}

fn read_mod_metadata(path: &Path) -> ModMetadata {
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
        ..ModMetadata::default()
    };

    if let Some(depends) = json.get("depends").and_then(Value::as_object) {
        collect_fabric_dependencies(depends, &mut metadata);
    }
    if let Some(breaks) = json.get("breaks").and_then(Value::as_object) {
        metadata.breaks = breaks.keys().cloned().collect();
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
            | "fabric-api"
            | "fabric_api"
            | "java"
            | "forge"
            | "neoforge"
            | "quilt_loader"
            | "quilted_fabric_api"
    )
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

    for entry in &entries {
        for dependency in &entry.dependencies {
            let dependency_key = dependency.to_lowercase();
            match by_id.get(&dependency_key) {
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

        for broken in &entry.breaks {
            if by_id.contains_key(&broken.to_lowercase()) {
                issues.push(ModIssue {
                    kind: "conflict".to_string(),
                    mod_name: entry.name.clone(),
                    mod_id: entry.mod_id.clone(),
                    message: format!("它声明与 {broken} 不兼容。"),
                    dependency: Some(broken.clone()),
                });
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
}
