use crate::download::{self, DownloadProgress, DownloadTaskInfo};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter};

const API_BASE: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "RipplesLauncher/26.0.0 (github.com/Cyrene2008)";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthHit {
    #[serde(alias = "project_id")]
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default, alias = "client_side")]
    pub client_side: String,
    #[serde(default, alias = "server_side")]
    pub server_side: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    #[serde(default, alias = "icon_url")]
    pub icon_url: String,
    #[serde(default, alias = "date_modified")]
    pub date_modified: String,
    #[serde(default, alias = "latest_version")]
    pub latest_version: String,
    #[serde(default)]
    pub versions: Vec<String>,
    #[serde(default, alias = "game_versions")]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default, alias = "project_type")]
    pub project_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthSearch {
    pub hits: Vec<ModrinthHit>,
    pub offset: u64,
    pub limit: u64,
    #[serde(alias = "total_hits")]
    pub total_hits: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct ModrinthVersion {
    id: String,
    name: String,
    version_number: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    date_published: String,
    #[serde(default)]
    version_type: String,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    files: Vec<ModrinthFile>,
}

#[derive(Debug, Clone, Deserialize)]
struct ModrinthFile {
    url: String,
    filename: String,
    #[serde(default)]
    hashes: ModrinthHashes,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    primary: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ModrinthHashes {
    #[serde(default)]
    sha1: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthVersionInfo {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub date_published: String,
    pub version_type: String,
    pub downloads: u64,
    pub files: Vec<ModrinthFileInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthFileInfo {
    pub filename: String,
    pub url: String,
    pub size: u64,
    pub primary: bool,
    pub sha1: String,
}

pub async fn search(
    project_type: &str,
    query: &str,
    game_version: &str,
    loader: &str,
    category: &str,
    offset: u64,
    limit: u64,
) -> Result<ModrinthSearch, String> {
    let project_type = normalize_project_type(project_type)?;
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if !game_version.trim().is_empty() {
        facets.push(vec![format!("versions:{}", game_version.trim())]);
    }
    if !loader.trim().is_empty() && matches!(project_type, "mod" | "modpack") {
        facets.push(vec![format!("categories:{}", loader.trim().to_lowercase())]);
    }
    if !category.trim().is_empty() && project_type == "mod" {
        facets.push(vec![format!(
            "categories:{}",
            category.trim().to_lowercase()
        )]);
    }

    let facets_text = serde_json::to_string(&facets).map_err(|error| error.to_string())?;
    let mut params: Vec<(String, String)> = vec![
        ("limit".to_string(), limit.clamp(1, 50).to_string()),
        ("offset".to_string(), offset.to_string()),
        ("index".to_string(), "relevance".to_string()),
        ("facets".to_string(), facets_text),
    ];
    if !query.trim().is_empty() {
        params.push(("query".to_string(), query.trim().to_string()));
    }

    let client = http_client()?;
    let response = client
        .get(format!("{API_BASE}/search"))
        .query(&params)
        .send()
        .await
        .map_err(|error| format!("Modrinth 的搜索没有连上……{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Modrinth 暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    response
        .json::<ModrinthSearch>()
        .await
        .map_err(|error| format!("Modrinth 的搜索结果读不懂……{error}"))
}

pub async fn versions_public(project_id: &str) -> Result<Vec<ModrinthVersionInfo>, String> {
    let client = http_client()?;
    let versions = fetch_versions(&client, project_id).await?;
    Ok(versions
        .into_iter()
        .map(|version| ModrinthVersionInfo {
            id: version.id,
            name: version.name,
            version_number: version.version_number,
            game_versions: version.game_versions,
            loaders: version.loaders,
            date_published: version.date_published,
            version_type: version.version_type,
            downloads: version.downloads,
            files: version
                .files
                .into_iter()
                .map(|file| ModrinthFileInfo {
                    filename: file.filename,
                    url: file.url,
                    size: file.size,
                    primary: file.primary,
                    sha1: file.hashes.sha1,
                })
                .collect(),
        })
        .collect())
}

pub async fn start_install(
    app: AppHandle,
    registry: download::DownloadRegistry,
    project_id: String,
    game_dir: String,
    kind: String,
    game_version: String,
    loader: String,
    version_id: Option<String>,
    target_name: Option<String>,
    threads: usize,
) -> Result<DownloadTaskInfo, String> {
    let project_type = normalize_project_type(&kind)?;
    let task_id = download::new_task_id();
    let flag = registry.register(&task_id, &project_id)?;
    let info = DownloadTaskInfo {
        task_id: task_id.clone(),
        version_id: project_id.clone(),
    };
    let app_for_task = app.clone();
    let project_for_task = project_id.clone();
    tauri::async_runtime::spawn(async move {
        let outcome = install_inner(
            &app_for_task,
            &task_id,
            &project_for_task,
            &game_dir,
            project_type,
            &game_version,
            &loader,
            version_id.as_deref(),
            target_name.as_deref(),
            threads.clamp(1, 32),
            &flag,
        )
        .await;
        registry.remove(&task_id);
        if let Err(error) = outcome {
            let _ = app_for_task.emit(
                "download-error",
                serde_json::json!({
                    "taskId": task_id,
                    "versionId": project_for_task,
                    "message": error
                }),
            );
        }
    });
    Ok(info)
}

async fn install_inner(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    game_dir: &str,
    project_type: &str,
    game_version: &str,
    loader: &str,
    version_id: Option<&str>,
    target_name: Option<&str>,
    threads: usize,
    flag: &AtomicBool,
) -> Result<(), String> {
    let client = http_client()?;
    let versions = fetch_versions(&client, project_id).await?;
    let selected = match version_id {
        Some(id) => versions
            .iter()
            .find(|version| version.id == id)
            .ok_or_else(|| "没有找到刚才选中的那个版本……刷新一下再试试，好吗？".to_string())?,
        None => pick_version(&versions, project_type, game_version, loader)?,
    };
    let file = selected
        .files
        .iter()
        .find(|file| file.primary)
        .or_else(|| selected.files.first())
        .ok_or_else(|| "这个版本没有可下载的文件……".to_string())?;
    if !allowed_file_url(&file.url) {
        return Err("这个文件不是来自 Modrinth 的官方源……人家不敢下载。".to_string());
    }

    let label = if selected.name.trim().is_empty() {
        project_id.to_string()
    } else {
        selected.name.clone()
    };
    let total = file.size;
    emit_progress(
        app,
        task_id,
        project_id,
        "准备下载",
        0,
        total,
        "downloading",
    );

    if project_type == "modpack" {
        let temp = std::env::temp_dir().join(format!("ripples-modpack-{task_id}.mrpack"));
        let canceled = download_to_path(
            app,
            task_id,
            project_id,
            &label,
            &client,
            &file.url,
            &file.hashes.sha1,
            total,
            &temp,
            threads,
            flag,
        )
        .await?;
        if canceled {
            finish_canceled(app, task_id, project_id, 0, total);
            return Ok(());
        }

        emit_progress(
            app,
            task_id,
            project_id,
            "正在解开整合包",
            total,
            total,
            "downloading",
        );
        let import = crate::instance::import_modpack(game_dir, &temp.to_string_lossy(), None);
        let _ = fs::remove_file(&temp);
        let import = import?;
        finish(app, task_id, project_id, "已经放进世界");
        let _ = import;
        return Ok(());
    }

    let target_dir = if project_type == "datapack" {
        datapack_target(game_dir)?
    } else {
        PathBuf::from(game_dir).join(install_folder(project_type)?)
    };
    fs::create_dir_all(&target_dir).map_err(|error| format!("目标文件夹没有建好……{error}"))?;

    let filename = resolve_target_name(&file.filename, target_name)?;
    let target = target_dir.join(filename);
    let canceled = download_to_path(
        app,
        task_id,
        project_id,
        &label,
        &client,
        &file.url,
        &file.hashes.sha1,
        total,
        &target,
        threads,
        flag,
    )
    .await?;
    if canceled {
        finish_canceled(app, task_id, project_id, 0, total);
        return Ok(());
    }

    finish(app, task_id, project_id, "已经准备好了");
    Ok(())
}

async fn fetch_versions(
    client: &reqwest::Client,
    project_id: &str,
) -> Result<Vec<ModrinthVersion>, String> {
    let response = client
        .get(format!("{API_BASE}/project/{project_id}/version"))
        .query(&[("include_changelog", "false")])
        .send()
        .await
        .map_err(|error| format!("Modrinth 的版本列表没有连上……{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Modrinth 暂时没有给出这个项目的版本……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    response
        .json()
        .await
        .map_err(|error| format!("Modrinth 的版本列表读不懂……{error}"))
}

fn pick_version<'a>(
    versions: &'a [ModrinthVersion],
    project_type: &str,
    game_version: &str,
    loader: &str,
) -> Result<&'a ModrinthVersion, String> {
    let game_version = game_version.trim();
    let loader = loader.trim();
    if game_version.is_empty() && loader.is_empty() {
        return versions
            .first()
            .ok_or_else(|| "这个项目还没有发布任何文件……换一个试试，好吗？".to_string());
    }

    let check_loader = matches!(project_type, "mod" | "modpack") && !loader.is_empty();
    versions
        .iter()
        .find(|version| {
            (game_version.is_empty()
                || version
                    .game_versions
                    .iter()
                    .any(|value| value.eq_ignore_ascii_case(game_version)))
                && (!check_loader
                    || version
                        .loaders
                        .iter()
                        .any(|value| value.eq_ignore_ascii_case(loader)))
        })
        .ok_or_else(|| {
            "没有找到适合当前版本和加载器的文件……换一个版本或加载器试试，好吗？".to_string()
        })
}

#[derive(Debug, PartialEq)]
enum RangeOutcome {
    Done,
    Canceled,
    Unsupported,
}

async fn supports_ranges(client: &reqwest::Client, url: &str) -> bool {
    let Ok(response) = client.head(url).send().await else {
        return false;
    };
    if !response.status().is_success() {
        return false;
    }
    response
        .headers()
        .get(reqwest::header::ACCEPT_RANGES)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().contains("bytes"))
        .unwrap_or(false)
}

async fn download_ranged(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    label: &str,
    client: &reqwest::Client,
    url: &str,
    expected_sha1: &str,
    size: u64,
    target: &Path,
    threads: usize,
    flag: &AtomicBool,
) -> Result<RangeOutcome, String> {
    let chunk_count = threads
        .clamp(2, 16)
        .min(((size / (1024 * 1024)).max(1)) as usize);
    let chunk_size = size.div_ceil(chunk_count as u64);
    let ranges: Vec<(usize, u64, u64)> = (0..chunk_count)
        .map(|index| {
            let start = index as u64 * chunk_size;
            let end = ((start + chunk_size).min(size)).saturating_sub(1);
            (index, start, end)
        })
        .filter(|(_, start, end)| start <= end)
        .collect();
    if ranges.len() < 2 {
        return Ok(RangeOutcome::Unsupported);
    }

    let parts_dir = target
        .parent()
        .map(|parent| parent.join(format!(".rl-{task_id}-parts")))
        .ok_or_else(|| "文件没有落脚的地方……".to_string())?;
    let _ = fs::remove_dir_all(&parts_dir);
    fs::create_dir_all(&parts_dir).map_err(|error| format!("分块目录没有建好……{error}"))?;

    let done = Arc::new(AtomicU64::new(0));
    let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(2)));
    let stream = futures::stream::iter(ranges.into_iter().map(|(index, start, end)| {
        let client = client.clone();
        let url = url.to_string();
        let parts_dir = parts_dir.clone();
        let done = done.clone();
        let last_emit = last_emit.clone();
        let app = app.clone();
        let task_id = task_id.to_string();
        let project_id = project_id.to_string();
        let label = label.to_string();
        async move {
            if flag.load(Ordering::Relaxed) {
                return Err("CANCELED".to_string());
            }
            let response = client
                .get(&url)
                .header(reqwest::header::RANGE, format!("bytes={start}-{end}"))
                .send()
                .await
                .map_err(|error| format!("{label}的分块没有连上……{error}"))?;
            if response.status().as_u16() != 206 {
                return Ok::<RangeOutcome, String>(RangeOutcome::Unsupported);
            }
            let bytes = response
                .bytes()
                .await
                .map_err(|error| format!("{label}的分块没有读完……{error}"))?;
            if bytes.len() as u64 != end - start + 1 {
                return Err(format!("{label}的分块大小不对……"));
            }
            if flag.load(Ordering::Relaxed) {
                return Err("CANCELED".to_string());
            }
            fs::write(parts_dir.join(format!("{index}.part")), &bytes)
                .map_err(|error| format!("{label}的分块没有写成……{error}"))?;
            done.fetch_add(bytes.len() as u64, Ordering::Relaxed);
            if let Ok(mut last) = last_emit.lock() {
                if last.elapsed() >= Duration::from_millis(220) {
                    *last = Instant::now();
                    emit_progress(
                        &app,
                        &task_id,
                        &project_id,
                        &label,
                        done.load(Ordering::Relaxed),
                        size,
                        "downloading",
                    );
                }
            }
            Ok(RangeOutcome::Done)
        }
    }));
    let mut stream = Box::pin(stream.buffer_unordered(threads.clamp(2, 16)));
    let mut outcome = RangeOutcome::Done;
    let mut error = None;
    while let Some(result) = stream.next().await {
        match result {
            Ok(RangeOutcome::Unsupported) => {
                outcome = RangeOutcome::Unsupported;
                break;
            }
            Ok(_) => {}
            Err(message) if message == "CANCELED" => {
                outcome = RangeOutcome::Canceled;
                break;
            }
            Err(message) => {
                error = Some(message);
                break;
            }
        }
    }
    drop(stream);

    if let Some(error) = error {
        let _ = fs::remove_dir_all(&parts_dir);
        return Err(error);
    }
    if outcome != RangeOutcome::Done {
        let _ = fs::remove_dir_all(&parts_dir);
        return Ok(outcome);
    }

    let part = target.with_extension("part");
    let _ = fs::remove_file(&part);
    let mut output = File::create(&part).map_err(|error| format!("文件没有打开……{error}"))?;
    let mut hasher = Sha1::new();
    for index in 0..chunk_count {
        let chunk_path = parts_dir.join(format!("{index}.part"));
        let mut chunk =
            File::open(&chunk_path).map_err(|error| format!("分块没有找回来……{error}"))?;
        let mut buffer = Vec::new();
        std::io::Read::read_to_end(&mut chunk, &mut buffer)
            .map_err(|error| format!("分块没有读完……{error}"))?;
        hasher.update(&buffer);
        output
            .write_all(&buffer)
            .map_err(|error| format!("文件没有写成……{error}"))?;
    }
    output
        .flush()
        .map_err(|error| format!("文件没有收尾……{error}"))?;
    drop(output);
    let _ = fs::remove_dir_all(&parts_dir);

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
    Ok(RangeOutcome::Done)
}

async fn download_to_path(
    app: &AppHandle,
    task_id: &str,
    project_id: &str,
    label: &str,
    client: &reqwest::Client,
    url: &str,
    expected_sha1: &str,
    size: u64,
    target: &Path,
    threads: usize,
    flag: &AtomicBool,
) -> Result<bool, String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("目标文件夹没有建好……{error}"))?;
    }

    if size >= 2 * 1024 * 1024 && threads > 1 && supports_ranges(client, url).await {
        match download_ranged(
            app,
            task_id,
            project_id,
            label,
            client,
            url,
            expected_sha1,
            size,
            target,
            threads,
            flag,
        )
        .await?
        {
            RangeOutcome::Done => return Ok(false),
            RangeOutcome::Canceled => return Ok(true),
            RangeOutcome::Unsupported => {}
        }
    }

    let part = target.with_extension("part");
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

    let done = Arc::new(AtomicU64::new(0));
    let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(2)));
    let mut output = File::create(&part).map_err(|error| format!("文件没有打开……{error}"))?;
    let mut hasher = Sha1::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&part);
            return Ok(true);
        }
        let chunk = chunk.map_err(|error| format!("下载中断了……{error}"))?;
        hasher.update(&chunk);
        output
            .write_all(&chunk)
            .map_err(|error| format!("文件没有写成……{error}"))?;
        done.fetch_add(chunk.len() as u64, Ordering::Relaxed);
        if let Ok(mut last) = last_emit.lock() {
            if last.elapsed() >= Duration::from_millis(220) {
                *last = Instant::now();
                emit_progress(
                    app,
                    task_id,
                    project_id,
                    label,
                    done.load(Ordering::Relaxed),
                    size,
                    "downloading",
                );
            }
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
    Ok(false)
}

fn finish_canceled(app: &AppHandle, task_id: &str, project_id: &str, done: u64, total: u64) {
    emit_progress(
        app,
        task_id,
        project_id,
        "已经轻轻停下",
        done,
        total,
        "canceled",
    );
    let _ = app.emit(
        "download-done",
        serde_json::json!({
            "taskId": task_id,
            "versionId": project_id,
            "status": "canceled"
        }),
    );
}

fn finish(app: &AppHandle, task_id: &str, project_id: &str, label: &str) {
    emit_progress(app, task_id, project_id, label, 1, 1, "done");
    let _ = app.emit(
        "download-done",
        serde_json::json!({
            "taskId": task_id,
            "versionId": project_id,
            "status": "done"
        }),
    );
}

fn emit_progress(
    app: &AppHandle,
    task_id: &str,
    version_id: &str,
    label: &str,
    done: u64,
    total: u64,
    status: &str,
) {
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: version_id.to_string(),
            label: label.to_string(),
            done_bytes: done,
            total_bytes: total,
            done_files: if status == "done" { 1 } else { 0 },
            total_files: 1,
            status: status.to_string(),
        },
    );
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))
}

fn normalize_project_type(value: &str) -> Result<&'static str, String> {
    match value {
        "mod" => Ok("mod"),
        "modpack" => Ok("modpack"),
        "resourcepack" => Ok("resourcepack"),
        "shader" => Ok("shader"),
        "datapack" => Ok("datapack"),
        _ => Err("这个下载分类还不认识……".to_string()),
    }
}

fn install_folder(project_type: &str) -> Result<&'static str, String> {
    match project_type {
        "mod" => Ok("mods"),
        "resourcepack" => Ok("resourcepacks"),
        "shader" => Ok("shaderpacks"),
        _ => Err("这个分类还不知道该放进哪里……".to_string()),
    }
}

pub(crate) fn datapack_target(game_dir: &str) -> Result<PathBuf, String> {
    let saves = Path::new(game_dir).join("saves");
    if !saves.is_dir() {
        return Err(
            "还没有找到存档……先在游戏里进入一次世界，人家才知道数据包该放在哪里。".to_string(),
        );
    }

    let mut worlds: Vec<(PathBuf, SystemTime)> = fs::read_dir(&saves)
        .map_err(|error| format!("存档目录没有读出来……{error}"))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| {
            let modified = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (entry.path(), modified)
        })
        .collect();

    if worlds.is_empty() {
        return Err(
            "还没有找到存档……先在游戏里进入一次世界，人家才知道数据包该放在哪里。".to_string(),
        );
    }

    worlds.sort_by(|left, right| right.1.cmp(&left.1));
    Ok(worlds[0].0.join("datapacks"))
}

fn allowed_file_url(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    if scheme != "https" {
        return false;
    }
    let host = rest.split('/').next().unwrap_or_default();
    host == "cdn.modrinth.com"
}

fn resolve_target_name(original: &str, requested: Option<&str>) -> Result<String, String> {
    let original = safe_filename(original)?;
    let Some(requested) = requested else {
        return Ok(original);
    };
    let requested = requested.trim();
    if requested.is_empty() {
        return Ok(original);
    }
    let mut name = safe_filename(requested)?;
    if Path::new(&name).extension().is_none() {
        if let Some(extension) = Path::new(&original)
            .extension()
            .and_then(|value| value.to_str())
        {
            name.push('.');
            name.push_str(extension);
        }
    }
    Ok(name)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_project_types() {
        assert_eq!(normalize_project_type("mod").unwrap(), "mod");
        assert!(normalize_project_type("unknown").is_err());
    }

    #[test]
    fn only_accepts_modrinth_cdn() {
        assert!(allowed_file_url(
            "https://cdn.modrinth.com/data/a/versions/b/file.jar"
        ));
        assert!(!allowed_file_url("https://example.com/file.jar"));
        assert!(!allowed_file_url("http://cdn.modrinth.com/file.jar"));
    }

    #[test]
    fn rejects_traversal_names() {
        assert!(safe_filename("../escape.jar").is_err());
        assert!(safe_filename("ok.jar").is_ok());
    }

    #[test]
    #[ignore]
    fn live_search_works() {
        let result =
            tauri::async_runtime::block_on(search("mod", "sodium", "", "fabric", "", 0, 3));
        assert!(result.is_ok(), "{:?}", result.err());
        let page = result.unwrap();
        assert!(!page.hits.is_empty());
        assert!(!page.hits[0].project_id.is_empty());
        assert!(!page.hits[0].title.is_empty());
    }

    #[test]
    #[ignore]
    fn live_version_pick_works() {
        let client = http_client().expect("client");
        let versions =
            tauri::async_runtime::block_on(fetch_versions(&client, "sodium")).expect("versions");
        let selected = pick_version(&versions, "mod", "1.21.1", "fabric").expect("fabric build");
        assert!(selected
            .loaders
            .iter()
            .any(|loader| loader.eq_ignore_ascii_case("fabric")));
        let file = selected
            .files
            .iter()
            .find(|file| file.primary)
            .or_else(|| selected.files.first())
            .expect("jar file");
        assert!(file.filename.ends_with(".jar"));
        assert!(allowed_file_url(&file.url));
        assert!(!file.hashes.sha1.is_empty());
    }

    #[test]
    #[ignore]
    fn live_cdn_supports_ranges() {
        let client = http_client().expect("client");
        let versions = tauri::async_runtime::block_on(fetch_versions(&client, "fabric-api"))
            .expect("versions");
        let url = versions
            .iter()
            .flat_map(|version| version.files.iter())
            .find(|file| file.primary)
            .map(|file| file.url.clone())
            .expect("primary file");
        assert!(tauri::async_runtime::block_on(supports_ranges(
            &client, &url
        )));
    }
}
