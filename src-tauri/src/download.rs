use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

const VERSION_MANIFEST_URL: &str = "https://launchermeta.mojang.com/mc/game/version_manifest.json";
const USER_AGENT: &str = "RipplesLauncher/26.0.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionSummary {
    pub id: String,
    #[serde(rename(deserialize = "type", serialize = "kind"))]
    pub kind: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionCatalog {
    pub latest_release: String,
    pub latest_snapshot: String,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTaskInfo {
    pub task_id: String,
    pub version_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub task_id: String,
    pub version_id: String,
    pub label: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub done_files: u64,
    pub total_files: u64,
    pub status: String,
}

struct DownloadTaskEntry {
    flag: Arc<AtomicBool>,
    version_id: String,
}

#[derive(Default, Clone)]
pub struct DownloadRegistry {
    tasks: Arc<Mutex<HashMap<String, DownloadTaskEntry>>>,
}

impl DownloadRegistry {
    pub(crate) fn register(
        &self,
        task_id: &str,
        version_id: &str,
    ) -> Result<Arc<AtomicBool>, String> {
        let flag = Arc::new(AtomicBool::new(false));
        let mut tasks = self
            .tasks
            .lock()
            .map_err(|_| "下载队列被谁拿走了……人家暂时放不进去。".to_string())?;
        if tasks.values().any(|entry| entry.version_id == version_id) {
            return Err("这个版本已经在下载了……等它铺好，再点一次好吗？".to_string());
        }
        tasks.insert(
            task_id.to_string(),
            DownloadTaskEntry {
                flag: flag.clone(),
                version_id: version_id.to_string(),
            },
        );
        Ok(flag)
    }

    pub(crate) fn remove(&self, task_id: &str) {
        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.remove(task_id);
        }
    }

    pub fn cancel(&self, task_id: &str) -> Result<(), String> {
        let tasks = self
            .tasks
            .lock()
            .map_err(|_| "下载队列被谁拿走了……人家暂时看不见它。".to_string())?;
        let entry = tasks
            .get(task_id)
            .ok_or_else(|| "这次下载已经停了……".to_string())?;
        entry.flag.store(true, Ordering::Relaxed);
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct Manifest {
    latest: LatestVersions,
    versions: Vec<VersionSummary>,
}

#[derive(Debug, Deserialize)]
struct LatestVersions {
    release: String,
    snapshot: String,
}

#[derive(Debug, Clone)]
struct FileEntry {
    url: String,
    target: PathBuf,
    sha1: String,
    size: u64,
    label: String,
}

struct ProgressState {
    task_id: String,
    version_id: String,
    done_bytes: AtomicU64,
    total_bytes: u64,
    done_files: AtomicU64,
    total_files: u64,
    last_emit: Mutex<Instant>,
}

impl ProgressState {
    fn new(task_id: String, version_id: String, total_bytes: u64, total_files: u64) -> Self {
        Self {
            task_id,
            version_id,
            done_bytes: AtomicU64::new(0),
            total_bytes,
            done_files: AtomicU64::new(0),
            total_files,
            last_emit: Mutex::new(Instant::now() - Duration::from_secs(2)),
        }
    }
}

pub fn new_task_id() -> String {
    Uuid::new_v4().to_string()
}

pub async fn fetch_catalog() -> Result<VersionCatalog, String> {
    let client = http_client()?;
    let manifest: Manifest = client
        .get(VERSION_MANIFEST_URL)
        .send()
        .await
        .map_err(|error| format!("人家没能连上官方的版本列表……{error}"))?
        .error_for_status()
        .map_err(|error| format!("官方版本列表暂时没有回应……{error}"))?
        .json()
        .await
        .map_err(|error| format!("官方版本列表读不懂……{error}"))?;
    Ok(VersionCatalog {
        latest_release: manifest.latest.release,
        latest_snapshot: manifest.latest.snapshot,
        versions: manifest.versions,
    })
}

pub async fn install_vanilla(
    app: AppHandle,
    registry: DownloadRegistry,
    task_id: String,
    game_dir: String,
    version_id: String,
    threads: usize,
) -> Result<(), String> {
    let flag = match registry.register(&task_id, &version_id) {
        Ok(flag) => flag,
        Err(error) => {
            let _ = app.emit(
                "download-error",
                serde_json::json!({
                    "taskId": task_id,
                    "versionId": version_id,
                    "message": error.clone()
                }),
            );
            return Err(error);
        }
    };
    let result =
        install_vanilla_inner(&app, &flag, &task_id, &game_dir, &version_id, threads).await;
    registry.remove(&task_id);
    match result {
        Ok(()) => Ok(()),
        Err(error) if error == "CANCELED" => {
            emit_done(&app, &task_id, &version_id, "canceled");
            Ok(())
        }
        Err(error) => {
            let _ = app.emit(
                "download-error",
                serde_json::json!({
                    "taskId": task_id,
                    "versionId": version_id,
                    "message": error
                }),
            );
            Err(error)
        }
    }
}

async fn install_vanilla_inner(
    app: &AppHandle,
    flag: &Arc<AtomicBool>,
    task_id: &str,
    game_dir: &str,
    version_id: &str,
    threads: usize,
) -> Result<(), String> {
    validate_version_id(version_id)?;
    let game_dir = resolve_game_dir(game_dir)?;
    let version_dir = game_dir.join("versions").join(version_id);
    if version_dir.join(format!("{version_id}.json")).is_file() {
        return Err("这个版本已经在世界里了……换一个名字，或者先把它收好，好吗？".to_string());
    }

    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: version_id.to_string(),
            label: "正在读官方版本信息".to_string(),
            done_bytes: 0,
            total_bytes: 0,
            done_files: 0,
            total_files: 0,
            status: "preparing".to_string(),
        },
    );

    let client = http_client()?;
    let manifest: Manifest = client
        .get(VERSION_MANIFEST_URL)
        .send()
        .await
        .map_err(|error| format!("人家没能连上官方的版本列表……{error}"))?
        .error_for_status()
        .map_err(|error| format!("官方版本列表暂时没有回应……{error}"))?
        .json()
        .await
        .map_err(|error| format!("官方版本列表读不懂……{error}"))?;
    let version = manifest
        .versions
        .iter()
        .find(|item| item.id == version_id)
        .ok_or_else(|| "官方列表里没有找到这个版本……换一个试试，好吗？".to_string())?;

    let version_text = client
        .get(&version.url)
        .send()
        .await
        .map_err(|error| format!("人家没能读到这个版本的详情……{error}"))?
        .error_for_status()
        .map_err(|error| format!("这个版本的详情暂时没有回应……{error}"))?
        .text()
        .await
        .map_err(|error| format!("这个版本的详情没有读完……{error}"))?;
    let detail: Value =
        serde_json::from_str(&version_text).map_err(|error| format!("版本详情读不懂……{error}"))?;

    let files = build_file_list(&client, &game_dir, version_id, &detail).await?;
    let total_bytes = files.iter().map(|file| file.size).sum::<u64>();
    let total_files = files.len() as u64;
    let progress = Arc::new(ProgressState::new(
        task_id.to_string(),
        version_id.to_string(),
        total_bytes,
        total_files,
    ));
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: version_id.to_string(),
            label: "准备出发".to_string(),
            done_bytes: 0,
            total_bytes,
            done_files: 0,
            total_files,
            status: "downloading".to_string(),
        },
    );

    let mut results = Vec::new();
    let stream = futures::stream::iter(files.into_iter().map(|file| {
        let app = app.clone();
        let progress = progress.clone();
        let flag = flag.clone();
        async move { download_file(Some(&app), &progress, &flag, file).await }
    }));
    let mut stream = Box::pin(stream.buffer_unordered(threads.clamp(1, 64)));
    while let Some(result) = stream.next().await {
        if let Err(error) = result {
            results.push(error);
            break;
        }
    }
    drop(stream);

    if flag.load(Ordering::Relaxed) || results.iter().any(|error| error == "CANCELED") {
        return Err("CANCELED".to_string());
    }
    if let Some(error) = results.into_iter().next() {
        return Err(error);
    }

    fs::create_dir_all(&version_dir).map_err(|error| format!("版本文件夹没有建好……{error}"))?;
    fs::write(
        version_dir.join(format!("{version_id}.json")),
        version_text.as_bytes(),
    )
    .map_err(|error| format!("版本信息没有放稳……{error}"))?;

    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: version_id.to_string(),
            label: "已经准备好了".to_string(),
            done_bytes: total_bytes,
            total_bytes,
            done_files: total_files,
            total_files,
            status: "done".to_string(),
        },
    );
    emit_done(app, task_id, version_id, "done");
    Ok(())
}

fn emit_done(app: &AppHandle, task_id: &str, version_id: &str, status: &str) {
    let _ = app.emit(
        "download-done",
        serde_json::json!({
            "taskId": task_id,
            "versionId": version_id,
            "status": status
        }),
    );
}

async fn build_file_list(
    client: &reqwest::Client,
    game_dir: &Path,
    version_id: &str,
    detail: &Value,
) -> Result<Vec<FileEntry>, String> {
    let mut files = Vec::new();

    let client_download = detail
        .pointer("/downloads/client")
        .ok_or_else(|| "这个版本没有给出客户端文件……人家不知道该下载什么。".to_string())?;
    let client_url = client_download
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| "客户端文件没有地址……".to_string())?;
    if !allowed_url(client_url) {
        return Err("客户端文件不是来自官方源……人家不敢下载。".to_string());
    }
    files.push(FileEntry {
        url: client_url.to_string(),
        target: game_dir
            .join("versions")
            .join(version_id)
            .join(format!("{version_id}.jar")),
        sha1: string_field(client_download, "sha1"),
        size: number_field(client_download, "size"),
        label: "客户端".to_string(),
    });

    if let Some(libraries) = detail.get("libraries").and_then(Value::as_array) {
        for library in libraries {
            if !rules_allow(library.get("rules")) {
                continue;
            }
            if let Some(artifact) = library.pointer("/downloads/artifact") {
                if let Some(entry) = file_from_download(game_dir, artifact, "库文件") {
                    files.push(entry);
                }
            }
            if let Some(natives) = library.get("natives").and_then(Value::as_object) {
                let os_key = current_os_key();
                if let Some(classifier_template) = natives.get(os_key).and_then(Value::as_str) {
                    let classifier = classifier_template.replace(
                        "${arch}",
                        if cfg!(target_pointer_width = "64") {
                            "64"
                        } else {
                            "32"
                        },
                    );
                    if let Some(artifact) =
                        library.pointer(&format!("/downloads/classifiers/{classifier}"))
                    {
                        if let Some(entry) = file_from_download(game_dir, artifact, "本地库") {
                            files.push(entry);
                        }
                    }
                }
            }
        }
    }

    if let Some(asset_index) = detail.get("assetIndex") {
        if let Some(index_url) = asset_index.get("url").and_then(Value::as_str) {
            if !allowed_url(index_url) {
                return Err("资源索引不是来自官方源……人家不敢下载。".to_string());
            }
            let index_id = asset_index
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or(version_id);
            files.push(FileEntry {
                url: index_url.to_string(),
                target: game_dir
                    .join("assets")
                    .join("indexes")
                    .join(format!("{index_id}.json")),
                sha1: string_field(asset_index, "sha1"),
                size: number_field(asset_index, "size"),
                label: "资源索引".to_string(),
            });

            let index_text = client
                .get(index_url)
                .send()
                .await
                .map_err(|error| format!("资源索引没有读下来……{error}"))?
                .error_for_status()
                .map_err(|error| format!("资源索引暂时没有回应……{error}"))?
                .text()
                .await
                .map_err(|error| format!("资源索引没有读完……{error}"))?;
            let index: Value = serde_json::from_str(&index_text)
                .map_err(|error| format!("资源索引读不懂……{error}"))?;
            if let Some(objects) = index.get("objects").and_then(Value::as_object) {
                for object in objects.values() {
                    let hash = object
                        .get("hash")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if !is_sha1(hash) {
                        continue;
                    }
                    let first = &hash[..2];
                    let size = object.get("size").and_then(Value::as_u64).unwrap_or(0);
                    files.push(FileEntry {
                        url: format!("https://resources.download.minecraft.net/{first}/{hash}"),
                        target: game_dir
                            .join("assets")
                            .join("objects")
                            .join(first)
                            .join(hash),
                        sha1: hash.to_string(),
                        size,
                        label: "资源".to_string(),
                    });
                }
            }
        }
    }

    if files.is_empty() {
        return Err("这个版本没有可以下载的文件……人家有点困惑。".to_string());
    }
    Ok(files)
}

fn file_from_download(game_dir: &Path, download: &Value, label: &str) -> Option<FileEntry> {
    let url = download.get("url").and_then(Value::as_str)?;
    if !allowed_url(url) {
        return None;
    }
    let path = download.get("path").and_then(Value::as_str)?;
    let target = safe_join(&game_dir.join("libraries"), path).ok()?;
    Some(FileEntry {
        url: url.to_string(),
        target,
        sha1: string_field(download, "sha1"),
        size: number_field(download, "size"),
        label: label.to_string(),
    })
}

async fn download_file(
    app: Option<&AppHandle>,
    progress: &ProgressState,
    flag: &AtomicBool,
    file: FileEntry,
) -> Result<(), String> {
    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }
    if file_matches(&file.target, &file.sha1, file.size) {
        progress.done_bytes.fetch_add(file.size, Ordering::Relaxed);
        progress.done_files.fetch_add(1, Ordering::Relaxed);
        emit_progress(app, progress, &file.label, "downloading");
        return Ok(());
    }

    if let Some(parent) = file.target.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("文件没有地方放……{error}"))?;
    }
    let part = file.target.with_extension("part");
    let response = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?
        .get(&file.url)
        .send()
        .await
        .map_err(|error| format!("{}没有下载下来……{error}", file.label))?;
    if !response.status().is_success() {
        return Err(format!(
            "{}暂时没有回应……（HTTP {}）",
            file.label,
            response.status().as_u16()
        ));
    }

    let mut output = File::create(&part).map_err(|error| format!("文件没有打开……{error}"))?;
    let mut hasher = Sha1::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&part);
            return Err("CANCELED".to_string());
        }
        let chunk = chunk.map_err(|error| format!("{}下载中断了……{error}", file.label))?;
        hasher.update(&chunk);
        output
            .write_all(&chunk)
            .map_err(|error| format!("文件没有写成……{error}"))?;
        progress
            .done_bytes
            .fetch_add(chunk.len() as u64, Ordering::Relaxed);
        emit_progress(app, progress, &file.label, "downloading");
    }
    output
        .flush()
        .map_err(|error| format!("文件没有收尾……{error}"))?;
    drop(output);

    let actual = hex_digest(hasher.finalize());
    if !file.sha1.is_empty() && !actual.eq_ignore_ascii_case(&file.sha1) {
        let _ = fs::remove_file(&part);
        return Err(format!("{}的指纹不对……人家不敢把它放进世界。", file.label));
    }
    if file.size > 0 {
        let actual_size = fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0);
        if actual_size != file.size {
            let _ = fs::remove_file(&part);
            return Err(format!("{}的大小不对……人家不敢把它放进世界。", file.label));
        }
    }
    if file.target.exists() {
        let _ = fs::remove_file(&file.target);
    }
    fs::rename(&part, &file.target).map_err(|error| format!("文件没有放稳……{error}"))?;
    progress.done_files.fetch_add(1, Ordering::Relaxed);
    emit_progress(app, progress, &file.label, "downloading");
    Ok(())
}

fn emit_progress(app: Option<&AppHandle>, progress: &ProgressState, label: &str, status: &str) {
    let Some(app) = app else {
        return;
    };
    let should_emit = progress
        .last_emit
        .lock()
        .map(|mut last| {
            if last.elapsed() >= Duration::from_millis(220) {
                *last = Instant::now();
                true
            } else {
                false
            }
        })
        .unwrap_or(true);
    if !should_emit {
        return;
    }
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: progress.task_id.clone(),
            version_id: progress.version_id.clone(),
            label: label.to_string(),
            done_bytes: progress.done_bytes.load(Ordering::Relaxed),
            total_bytes: progress.total_bytes,
            done_files: progress.done_files.load(Ordering::Relaxed),
            total_files: progress.total_files,
            status: status.to_string(),
        },
    );
}

fn file_matches(path: &Path, sha1: &str, size: u64) -> bool {
    if !path.is_file() {
        return false;
    }
    if size > 0 {
        let actual_size = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        if actual_size != size {
            return false;
        }
    }
    if sha1.is_empty() {
        return true;
    }
    file_sha1(path)
        .map(|actual| actual.eq_ignore_ascii_case(sha1))
        .unwrap_or(false)
}

fn file_sha1(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_digest(hasher.finalize()))
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    let mut text = String::new();
    for byte in bytes.as_ref() {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))
}

fn resolve_game_dir(value: &str) -> Result<PathBuf, String> {
    let path = if value.trim().is_empty() {
        dirs::config_dir()
            .ok_or_else(|| "人家找不到默认的游戏目录……".to_string())?
            .join(".minecraft")
    } else {
        PathBuf::from(value)
    };
    fs::create_dir_all(&path).map_err(|error| format!("游戏目录没有建好……{error}"))?;
    Ok(path)
}

fn validate_version_id(version_id: &str) -> Result<(), String> {
    if version_id.is_empty()
        || version_id.contains("..")
        || version_id.contains('/')
        || version_id.contains('\\')
    {
        return Err("这个版本名字里藏着不该有的小路……人家不敢下载。".to_string());
    }
    Ok(())
}

fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative = Path::new(relative);
    for component in relative.components() {
        match component {
            Component::Normal(_) => {}
            _ => return Err("这个文件想跑到别的地方去……人家不答应。".to_string()),
        }
    }
    Ok(root.join(relative))
}

fn allowed_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    if scheme != "https" {
        return false;
    }
    let host = rest.split('/').next().unwrap_or_default();
    matches!(
        host,
        "launchermeta.mojang.com"
            | "piston-meta.mojang.com"
            | "piston-data.mojang.com"
            | "resources.download.minecraft.net"
            | "libraries.minecraft.net"
    )
}

fn current_os_key() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn rules_allow(rules: Option<&Value>) -> bool {
    let Some(rules) = rules.and_then(Value::as_array) else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if !rule_matches(rule) {
            continue;
        }
        allowed = rule
            .get("action")
            .and_then(Value::as_str)
            .map(|action| action == "allow")
            .unwrap_or(false);
    }
    allowed
}

fn rule_matches(rule: &Value) -> bool {
    if let Some(os) = rule.get("os") {
        if let Some(name) = os.get("name").and_then(Value::as_str) {
            if name != current_os_key() {
                return false;
            }
        }
        if let Some(arch) = os.get("arch").and_then(Value::as_str) {
            let current = if cfg!(target_arch = "x86_64") {
                "x86_64"
            } else if cfg!(target_arch = "x86") {
                "x86"
            } else if cfg!(target_arch = "aarch64") {
                "arm64"
            } else {
                "unknown"
            };
            if arch != current {
                return false;
            }
        }
    }
    true
}

fn string_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn number_field(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_summary_shape() {
        let value = serde_json::json!({
            "id": "1.21.4",
            "type": "release",
            "url": "https://piston-meta.mojang.com/example.json",
            "time": "2024-12-03T10:12:57+00:00",
            "releaseTime": "2024-12-03T10:12:57+00:00"
        });
        let summary: VersionSummary = serde_json::from_value(value).expect("summary");
        assert_eq!(summary.id, "1.21.4");
        assert_eq!(summary.kind, "release");
    }

    #[test]
    fn only_accepts_official_https_hosts() {
        assert!(allowed_url(
            "https://piston-data.mojang.com/v1/objects/example/client.jar"
        ));
        assert!(allowed_url(
            "https://resources.download.minecraft.net/ab/abcdef"
        ));
        assert!(!allowed_url(
            "https://bmclapi2.bangbang93.com/mc/game/version_manifest.json"
        ));
        assert!(!allowed_url("http://piston-data.mojang.com/file"));
    }

    #[test]
    fn rejects_path_traversal() {
        let root = Path::new("C:/game");
        assert!(safe_join(root, "../escape").is_err());
        assert!(safe_join(root, "libraries/ok.jar").is_ok());
    }

    #[test]
    fn validates_sha1_shape() {
        assert!(is_sha1("0123456789abcdef0123456789abcdef01234567"));
        assert!(!is_sha1("../../escape"));
    }

    #[test]
    #[ignore = "hits the official Mojang version manifest"]
    fn fetches_official_catalog() {
        let catalog = tauri::async_runtime::block_on(fetch_catalog()).expect("official catalog");
        assert!(!catalog.versions.is_empty());
        assert!(catalog
            .versions
            .iter()
            .any(|version| version.id == catalog.latest_release));
    }

    #[test]
    #[ignore = "hits the official Mojang manifest and downloads one small asset"]
    fn downloads_one_official_asset() {
        let entry = tauri::async_runtime::block_on(async {
            let catalog = fetch_catalog().await?;
            let version = catalog
                .versions
                .iter()
                .find(|item| item.id == catalog.latest_release)
                .ok_or_else(|| "latest release".to_string())?;
            let client = http_client()?;
            let text = client
                .get(&version.url)
                .send()
                .await
                .map_err(|error| error.to_string())?
                .text()
                .await
                .map_err(|error| error.to_string())?;
            let detail: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
            let index_url = detail
                .pointer("/assetIndex/url")
                .and_then(Value::as_str)
                .ok_or_else(|| "asset index".to_string())?;
            let index_text = client
                .get(index_url)
                .send()
                .await
                .map_err(|error| error.to_string())?
                .text()
                .await
                .map_err(|error| error.to_string())?;
            let index: Value =
                serde_json::from_str(&index_text).map_err(|error| error.to_string())?;
            let mut smallest: Option<(String, u64)> = None;
            if let Some(objects) = index.get("objects").and_then(Value::as_object) {
                for object in objects.values() {
                    let hash = object
                        .get("hash")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let size = object.get("size").and_then(Value::as_u64).unwrap_or(0);
                    if !is_sha1(hash) || size == 0 || size > 200_000 {
                        continue;
                    }
                    if smallest
                        .as_ref()
                        .map(|(_, current)| size < *current)
                        .unwrap_or(true)
                    {
                        smallest = Some((hash.to_string(), size));
                    }
                }
            }
            let (hash, size) = smallest.ok_or_else(|| "small asset".to_string())?;
            let first = &hash[..2];
            let target = std::env::temp_dir().join(format!("ripples-asset-{hash}.bin"));
            Ok::<FileEntry, String>(FileEntry {
                url: format!("https://resources.download.minecraft.net/{first}/{hash}"),
                target,
                sha1: hash,
                size,
                label: "测试资源".to_string(),
            })
        })
        .expect("official asset metadata");

        let progress = ProgressState::new("test".to_string(), "test".to_string(), entry.size, 1);
        let flag = AtomicBool::new(false);
        tauri::async_runtime::block_on(download_file(None, &progress, &flag, entry.clone()))
            .expect("download official asset");
        assert!(entry.target.is_file());
        assert_eq!(
            fs::metadata(&entry.target)
                .map(|meta| meta.len())
                .unwrap_or(0),
            entry.size
        );
        let _ = fs::remove_file(&entry.target);
    }

    #[test]
    #[ignore = "hits the official Mojang manifest and asset index"]
    fn builds_real_file_list() {
        let files = tauri::async_runtime::block_on(async {
            let catalog = fetch_catalog().await.expect("catalog");
            let version = catalog
                .versions
                .iter()
                .find(|item| item.id == catalog.latest_release)
                .expect("latest release");
            let client = http_client().expect("client");
            let text = client
                .get(&version.url)
                .send()
                .await
                .expect("version response")
                .text()
                .await
                .expect("version text");
            let detail: Value = serde_json::from_str(&text).expect("version json");
            let game_dir = std::env::temp_dir().join("ripples-download-list-test");
            build_file_list(&client, &game_dir, &version.id, &detail)
                .await
                .expect("file list")
        });
        assert!(files.len() > 100);
        assert!(files.iter().all(|file| allowed_url(&file.url)));
        assert!(files.iter().any(|file| file.label == "客户端"));
    }
}
