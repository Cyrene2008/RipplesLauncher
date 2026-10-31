use crate::download::{self, DownloadProgress, DownloadTaskInfo};
use crate::modrinth::{ModrinthFileInfo, ModrinthVersionInfo};
use futures::StreamExt;
use serde::Serialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const API_BASE: &str = "https://api.curseforge.com/v1";
const USER_AGENT: &str = "RipplesLauncher/26.0.0 (github.com/Cyrene2008)";
const MINECRAFT_GAME_ID: u32 = 432;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub icon_url: String,
    pub downloads: u64,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub project_type: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeSearch {
    pub hits: Vec<CurseForgeHit>,
    pub total_hits: u64,
}

pub async fn search(
    project_type: &str,
    query: &str,
    game_version: &str,
    loader: &str,
    offset: u64,
    limit: u64,
) -> Result<CurseForgeSearch, String> {
    let class_id = class_id(project_type)?;
    let mut params: Vec<(&str, String)> = vec![
        ("gameId", MINECRAFT_GAME_ID.to_string()),
        ("classId", class_id.to_string()),
        ("index", offset.to_string()),
        ("pageSize", limit.clamp(1, 50).to_string()),
        ("sortField", "2".to_string()),
        ("sortOrder", "desc".to_string()),
    ];
    if !query.trim().is_empty() {
        params.push(("searchFilter", query.trim().to_string()));
    }
    if !game_version.trim().is_empty() {
        params.push(("gameVersion", game_version.trim().to_string()));
    }
    if !loader.trim().is_empty() {
        if let Some(value) = loader_type(loader) {
            params.push(("modLoaderType", value.to_string()));
        }
    }

    let value = request_json("/mods/search", &params).await?;
    let hits = value
        .get("data")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| map_hit(item, project_type))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let total_hits = value
        .pointer("/pagination/totalCount")
        .and_then(Value::as_u64)
        .unwrap_or(hits.len() as u64);

    Ok(CurseForgeSearch { hits, total_hits })
}

pub async fn files(
    project_id: &str,
    game_version: &str,
    loader: &str,
) -> Result<Vec<ModrinthVersionInfo>, String> {
    let mut params: Vec<(&str, String)> = vec![("pageSize", "50".to_string())];
    if !game_version.trim().is_empty() {
        params.push(("gameVersion", game_version.trim().to_string()));
    }
    if !loader.trim().is_empty() {
        if let Some(value) = loader_type(loader) {
            params.push(("modLoaderType", value.to_string()));
        }
    }
    let value = request_json(&format!("/mods/{project_id}/files"), &params).await?;
    let mut rows = value
        .get("data")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(map_version).collect::<Vec<_>>())
        .unwrap_or_default();
    rows.sort_by(|left, right| right.date_published.cmp(&left.date_published));
    Ok(rows)
}

pub async fn start_install(
    app: AppHandle,
    registry: download::DownloadRegistry,
    project_id: String,
    file_id: String,
    game_dir: String,
    kind: String,
    target_name: Option<String>,
) -> Result<DownloadTaskInfo, String> {
    let task_id = download::new_task_id();
    let version_id = format!("cf-{project_id}-{file_id}");
    let flag = registry.register(&task_id, &version_id)?;
    let info = DownloadTaskInfo {
        task_id: task_id.clone(),
        version_id: version_id.clone(),
    };
    let app_for_task = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = install_inner(
            &app_for_task,
            &flag,
            &task_id,
            &project_id,
            &file_id,
            &game_dir,
            &kind,
            target_name.as_deref(),
        )
        .await;
        registry.remove(&task_id);
        match result {
            Ok(()) => {
                let _ = app_for_task.emit(
                    "download-done",
                    serde_json::json!({
                        "taskId": task_id,
                        "versionId": version_id,
                        "status": "done"
                    }),
                );
            }
            Err(error) if error == "CANCELED" => {
                let _ = app_for_task.emit(
                    "download-done",
                    serde_json::json!({
                        "taskId": task_id,
                        "versionId": version_id,
                        "status": "canceled"
                    }),
                );
            }
            Err(error) => {
                let _ = app_for_task.emit(
                    "download-error",
                    serde_json::json!({
                        "taskId": task_id,
                        "versionId": version_id,
                        "message": error
                    }),
                );
            }
        }
    });
    Ok(info)
}

async fn install_inner(
    app: &AppHandle,
    flag: &AtomicBool,
    task_id: &str,
    project_id: &str,
    file_id: &str,
    game_dir: &str,
    kind: &str,
    target_name: Option<&str>,
) -> Result<(), String> {
    let value = request_json(&format!("/mods/{project_id}/files/{file_id}"), &[]).await?;
    let file = value
        .get("data")
        .ok_or_else(|| "CurseForge 没有给出这个文件……".to_string())?;
    let filename = file
        .get("fileName")
        .and_then(Value::as_str)
        .ok_or_else(|| "这个文件没有名字……".to_string())?;
    let url = file
        .get("downloadUrl")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| cdn_url(file_id, filename));
    if !allowed_file_url(&url) {
        return Err("这个文件不是来自 CurseForge 官方 CDN……人家不敢下载。".to_string());
    }
    let size = file.get("fileLength").and_then(Value::as_u64).unwrap_or(0);
    let sha1 = file
        .get("hashes")
        .and_then(Value::as_array)
        .and_then(|hashes| {
            hashes
                .iter()
                .find(|hash| hash.get("algo").and_then(Value::as_u64) == Some(1))
        })
        .and_then(|hash| hash.get("value"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let label = file
        .get("displayName")
        .and_then(Value::as_str)
        .unwrap_or(filename)
        .to_string();

    let root = PathBuf::from(game_dir);
    if !root.is_dir() {
        return Err("游戏目录没有找到……先让 RL 找到世界，再安装，好吗？".to_string());
    }

    if kind == "modpack" {
        let temp = std::env::temp_dir().join(format!("ripples-cf-{task_id}.zip"));
        download_file(
            app, task_id, project_id, &label, &url, &sha1, size, &temp, flag,
        )
        .await?;
        emit_progress(
            app,
            task_id,
            project_id,
            "正在解开整合包",
            size,
            size,
            "downloading",
        );
        let import = crate::instance::import_modpack(game_dir, &temp.to_string_lossy(), None);
        let _ = fs::remove_file(&temp);
        let _ = import?;
        emit_progress(app, task_id, project_id, "已经放进世界", 1, 1, "done");
        return Ok(());
    }

    let directory = if kind == "datapack" {
        crate::modrinth::datapack_target(game_dir)?
    } else {
        let folder = match kind {
            "resourcepack" => "resourcepacks",
            "shader" => "shaderpacks",
            _ => "mods",
        };
        root.join(folder)
    };
    fs::create_dir_all(&directory).map_err(|error| format!("目标文件夹没有建好……{error}"))?;
    let name = target_name
        .map(|value| safe_filename(value))
        .transpose()?
        .unwrap_or_else(|| {
            safe_filename(filename).unwrap_or_else(|_| "curseforge-file.jar".to_string())
        });
    let target = directory.join(name);
    download_file(
        app, task_id, project_id, &label, &url, &sha1, size, &target, flag,
    )
    .await?;
    emit_progress(app, task_id, project_id, "已经准备好了", 1, 1, "done");
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn download_file(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    label: &str,
    url: &str,
    expected_sha1: &str,
    size: u64,
    target: &Path,
    flag: &AtomicBool,
) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("目标文件夹没有建好……{error}"))?;
    }
    let part = target.with_extension("part");
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("{label}没有下载下来……{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "{label}暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    let total = response.content_length().unwrap_or(size);
    let mut output = File::create(&part).map_err(|error| format!("文件没有打开……{error}"))?;
    let mut hasher = Sha1::new();
    let done = Arc::new(AtomicU64::new(0));
    let mut last = Instant::now() - Duration::from_secs(2);
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&part);
            return Err("CANCELED".to_string());
        }
        let chunk = chunk.map_err(|error| format!("下载中断了……{error}"))?;
        hasher.update(&chunk);
        output
            .write_all(&chunk)
            .map_err(|error| format!("文件没有写成……{error}"))?;
        let done_now = done.fetch_add(chunk.len() as u64, Ordering::Relaxed) + chunk.len() as u64;
        if last.elapsed() >= Duration::from_millis(220) {
            last = Instant::now();
            emit_bytes(app, task_id, project_id, label, done_now, total);
        }
    }
    output
        .flush()
        .map_err(|error| format!("文件没有收尾……{error}"))?;
    drop(output);
    let actual = hex_digest(hasher.finalize());
    if !expected_sha1.is_empty() && !actual.eq_ignore_ascii_case(expected_sha1) {
        let _ = fs::remove_file(&part);
        return Err("文件的指纹不对……人家不敢把它放进世界。".to_string());
    }
    if size > 0 && fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0) != size {
        let _ = fs::remove_file(&part);
        return Err("文件的大小不对……人家不敢把它放进世界。".to_string());
    }
    if target.exists() {
        let _ = fs::remove_file(target);
    }
    fs::rename(&part, target).map_err(|error| format!("文件没有放稳……{error}"))?;
    Ok(())
}

fn map_hit(item: &Value, project_type: &str) -> Option<CurseForgeHit> {
    let id = item.get("id").and_then(Value::as_u64)?;
    let title = item.get("name").and_then(Value::as_str)?.to_string();
    let mut game_versions = Vec::new();
    let mut loaders = Vec::new();
    if let Some(indexes) = item.get("latestFilesIndexes").and_then(Value::as_array) {
        for index in indexes {
            if let Some(game) = index.get("gameVersion").and_then(Value::as_str) {
                if !game_versions.iter().any(|value| value == game) {
                    game_versions.push(game.to_string());
                }
            }
            if let Some(loader) = index.get("modLoader").and_then(Value::as_u64) {
                if let Some(name) = loader_name(loader) {
                    if !loaders.iter().any(|value| value == name) {
                        loaders.push(name.to_string());
                    }
                }
            }
        }
    }
    Some(CurseForgeHit {
        project_id: id.to_string(),
        slug: item
            .get("slug")
            .and_then(Value::as_str)
            .unwrap_or(&title)
            .to_string(),
        title,
        description: item
            .get("summary")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        icon_url: item
            .pointer("/logo/thumbnailUrl")
            .or_else(|| item.pointer("/logo/url"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        downloads: item
            .get("downloadCount")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as u64,
        game_versions,
        loaders,
        project_type: project_type.to_string(),
    })
}

fn map_version(item: &Value) -> Option<ModrinthVersionInfo> {
    let id = item.get("id").and_then(Value::as_u64)?;
    let file_name = item.get("fileName").and_then(Value::as_str)?.to_string();
    let display = item
        .get("displayName")
        .and_then(Value::as_str)
        .unwrap_or(&file_name)
        .to_string();
    let url = item
        .get("downloadUrl")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| cdn_url(&id.to_string(), &file_name));
    let sha1 = item
        .get("hashes")
        .and_then(Value::as_array)
        .and_then(|hashes| {
            hashes
                .iter()
                .find(|hash| hash.get("algo").and_then(Value::as_u64) == Some(1))
        })
        .and_then(|hash| hash.get("value"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let loaders = item
        .get("modLoaderType")
        .and_then(Value::as_u64)
        .and_then(loader_name)
        .map(|value| vec![value.to_string()])
        .unwrap_or_default();
    let release_type = match item.get("releaseType").and_then(Value::as_u64) {
        Some(2) => "beta",
        Some(3) => "alpha",
        _ => "release",
    };
    Some(ModrinthVersionInfo {
        id: id.to_string(),
        name: display.clone(),
        version_number: display,
        game_versions: item
            .get("gameVersions")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        loaders,
        date_published: item
            .get("fileDate")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        version_type: release_type.to_string(),
        downloads: 0,
        files: vec![ModrinthFileInfo {
            filename: file_name,
            url,
            size: item.get("fileLength").and_then(Value::as_u64).unwrap_or(0),
            primary: true,
            sha1,
        }],
    })
}

async fn request_json(path: &str, params: &[(&str, String)]) -> Result<Value, String> {
    let key = api_key()?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("CurseForge 网络没有准备好……{error}"))?;
    let mut request = client
        .get(format!("{API_BASE}{path}"))
        .header("x-api-key", key)
        .header("Accept", "application/json");
    if !params.is_empty() {
        request = request.query(params);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("CurseForge 没有连上……{error}"))?;
    if !response.status().is_success() {
        if matches!(response.status().as_u16(), 403 | 429) {
            return Err(
                "CurseForge 暂时把搜索拦下了……多半是短时间内请求太多触发限流；稍等一会儿再试，分类和项目详情仍然可用。".to_string(),
            );
        }
        return Err(format!(
            "CurseForge 暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    response
        .json()
        .await
        .map_err(|error| format!("CurseForge 的回信读不懂……{error}"))
}

fn api_key() -> Result<String, String> {
    if let Ok(value) = std::env::var("CURSEFORGE_API_KEY") {
        if !value.trim().is_empty() {
            return Ok(value);
        }
    }
    if let Some(value) = option_env!("CURSEFORGE_API_KEY") {
        if !value.trim().is_empty() {
            return Ok(value.to_string());
        }
    }
    Err(
        "还没有配置 CurseForge API Key……在 .env 里放一份，或者在 GitHub Secrets 里配置。"
            .to_string(),
    )
}

fn class_id(project_type: &str) -> Result<u32, String> {
    match project_type {
        "mod" => Ok(6),
        "modpack" => Ok(4471),
        "resourcepack" => Ok(12),
        "shader" => Ok(6552),
        "datapack" => Ok(6945),
        _ => Err("这个 CurseForge 分类还不认识……".to_string()),
    }
}

fn loader_type(value: &str) -> Option<u32> {
    match value.to_lowercase().as_str() {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        _ => None,
    }
}

fn loader_name(value: u64) -> Option<&'static str> {
    match value {
        1 => Some("forge"),
        4 => Some("fabric"),
        5 => Some("quilt"),
        6 => Some("neoforge"),
        _ => None,
    }
}

fn allowed_file_url(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    if scheme != "https" {
        return false;
    }
    let host = rest.split('/').next().unwrap_or_default();
    matches!(
        host,
        "edge.forgecdn.net" | "mediafilez.forgecdn.net" | "cdn.curseforge.com"
    )
}

fn cdn_url(file_id: &str, file_name: &str) -> String {
    let id = file_id.parse::<u64>().unwrap_or(0);
    format!(
        "https://edge.forgecdn.net/files/{}/{}/{}",
        id / 1000,
        id % 1000,
        file_name.replace(' ', "%20")
    )
}

fn safe_filename(value: &str) -> Result<String, String> {
    if value.contains('/') || value.contains('\\') || value.contains("..") {
        return Err("这个文件名字里藏着不该有的小路……".to_string());
    }
    let name = Path::new(value)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "这个文件没有名字……".to_string())?;
    if name.is_empty() {
        return Err("这个文件没有名字……".to_string());
    }
    Ok(name.to_string())
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    let mut text = String::new();
    for byte in bytes.as_ref() {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

fn emit_progress(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    label: &str,
    done: u64,
    total: u64,
    status: &str,
) {
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: project_id.to_string(),
            label: label.to_string(),
            done_bytes: done,
            total_bytes: total,
            done_files: if status == "done" { 1 } else { 0 },
            total_files: 1,
            status: status.to_string(),
        },
    );
}

fn emit_bytes(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    label: &str,
    done: u64,
    total: u64,
) {
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: project_id.to_string(),
            label: label.to_string(),
            done_bytes: done,
            total_bytes: total,
            done_files: 0,
            total_files: 1,
            status: "downloading".to_string(),
        },
    );
}
