use crate::download::{self, DownloadProgress, DownloadTaskInfo};
use futures::StreamExt;
use serde::Serialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const USER_AGENT: &str = "RipplesLauncher/26.0.0 (github.com/Cyrene2008)";

pub async fn install(
    app: AppHandle,
    registry: download::DownloadRegistry,
    task_id: String,
    game_dir: String,
    game_version: String,
    kind: String,
    java_path: String,
    threads: usize,
    loader_version: Option<String>,
) -> Result<DownloadTaskInfo, String> {
    let kind = match kind.as_str() {
        "fabric" => "fabric",
        "quilt" => "quilt",
        "forge" => "forge",
        "neoforge" => "neoforge",
        _ => return Err("这个加载器还没有接上……".to_string()),
    };
    let version_id = format!("{game_version}-{kind}");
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
            &game_dir,
            &game_version,
            kind,
            &java_path,
            threads.clamp(1, 16),
            loader_version.as_deref(),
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
    game_dir: &str,
    game_version: &str,
    kind: &str,
    java_path: &str,
    threads: usize,
    loader_version: Option<&str>,
) -> Result<(), String> {
    validate_id(game_version)?;
    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("游戏目录没有找到……先让 RL 找到世界，再安装加载器，好吗？".to_string());
    }
    let base_version = game_dir
        .join("versions")
        .join(game_version)
        .join(format!("{game_version}.json"));
    if !base_version.is_file() {
        return Err(format!(
            "还没有安装原版 {game_version}……先把原版放进来，人家再替它套上加载器。"
        ));
    }

    if kind == "forge" {
        return install_forge(
            app,
            flag,
            task_id,
            &game_dir,
            game_version,
            java_path,
            loader_version,
        )
        .await;
    }

    if kind == "neoforge" {
        return install_neoforge(
            app,
            flag,
            task_id,
            &game_dir,
            game_version,
            java_path,
            loader_version,
        )
        .await;
    }

    emit(
        app,
        task_id,
        game_version,
        "正在读加载器列表",
        0,
        0,
        0,
        1,
        "preparing",
    );
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(60))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?;

    let meta_base = if kind == "fabric" {
        "https://meta.fabricmc.net/v2"
    } else {
        "https://meta.quiltmc.org/v3"
    };
    let loaders_url = format!("{meta_base}/versions/loader/{game_version}");
    let loaders: Value = client
        .get(&loaders_url)
        .send()
        .await
        .map_err(|error| format!("加载器列表没有连上……{error}"))?
        .error_for_status()
        .map_err(|error| format!("加载器列表暂时没有回应……{error}"))?
        .json()
        .await
        .map_err(|error| format!("加载器列表读不懂……{error}"))?;

    let loader_version = match loader_version
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            validate_id(value)?;
            value.to_string()
        }
        None => loaders
            .as_array()
            .and_then(|items| {
                items
                    .iter()
                    .find(|item| {
                        item.pointer("/loader/stable")
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                    })
                    .or_else(|| items.first())
            })
            .and_then(|item| item.pointer("/loader/version"))
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{kind} 没有给 {game_version} 准备加载器版本……"))?
            .to_string(),
    };

    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }

    let profile_url =
        format!("{meta_base}/versions/loader/{game_version}/{loader_version}/profile/json");
    let profile: Value = client
        .get(&profile_url)
        .send()
        .await
        .map_err(|error| format!("加载器 profile 没有连上……{error}"))?
        .error_for_status()
        .map_err(|error| format!("加载器 profile 暂时没有回应……{error}"))?
        .json()
        .await
        .map_err(|error| format!("加载器 profile 读不懂……{error}"))?;

    let profile_id = profile
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("{kind}-loader-{loader_version}-{game_version}"));
    validate_id(&profile_id)?;

    let version_dir = game_dir.join("versions").join(&profile_id);
    if version_dir.join(format!("{profile_id}.json")).is_file() {
        return Err(format!("这个加载器版本已经在世界里了：{profile_id}"));
    }

    let libraries = profile
        .get("libraries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut targets = Vec::new();
    for library in &libraries {
        if let Some(target) = library_target(&game_dir, library) {
            targets.push(target);
        }
    }
    let total_files = targets.len() as u64 + 1;
    let done_files = Arc::new(AtomicU64::new(0));
    let done_bytes = Arc::new(AtomicU64::new(0));
    let last_emit = Arc::new(std::sync::Mutex::new(
        Instant::now() - Duration::from_secs(2),
    ));

    emit(
        app,
        task_id,
        &profile_id,
        "正在准备加载器库",
        0,
        0,
        0,
        total_files,
        "downloading",
    );

    let stream = futures::stream::iter(targets.into_iter().map(|target| {
        let client = client.clone();
        let flag = flag;
        let done_files = done_files.clone();
        let done_bytes = done_bytes.clone();
        let app = app.clone();
        let task_id = task_id.to_string();
        let version_id = profile_id.clone();
        let last_emit = last_emit.clone();
        async move {
            download_library(
                &client,
                &target,
                &flag,
                &app,
                &task_id,
                &version_id,
                &done_files,
                &done_bytes,
                total_files,
                &last_emit,
            )
            .await
        }
    }));
    let mut stream = Box::pin(stream.buffer_unordered(threads));
    let mut errors = Vec::new();
    while let Some(result) = stream.next().await {
        if let Err(error) = result {
            errors.push(error);
            break;
        }
    }
    drop(stream);

    if flag.load(Ordering::Relaxed) || errors.iter().any(|error| error == "CANCELED") {
        return Err("CANCELED".to_string());
    }
    if let Some(error) = errors.into_iter().next() {
        return Err(error);
    }

    fs::create_dir_all(&version_dir).map_err(|error| format!("版本文件夹没有建好……{error}"))?;
    let text = serde_json::to_string_pretty(&profile).map_err(|error| error.to_string())?;
    fs::write(version_dir.join(format!("{profile_id}.json")), text)
        .map_err(|error| format!("加载器版本没有写成……{error}"))?;

    done_files.fetch_add(1, Ordering::Relaxed);
    let total_bytes = done_bytes.load(Ordering::Relaxed);
    emit(
        app,
        task_id,
        &profile_id,
        "加载器已经准备好了",
        total_bytes,
        total_bytes,
        total_files,
        total_files,
        "done",
    );
    Ok(())
}

async fn install_neoforge(
    app: &AppHandle,
    flag: &AtomicBool,
    task_id: &str,
    game_dir: &Path,
    game_version: &str,
    java_path: &str,
    loader_version: Option<&str>,
) -> Result<(), String> {
    if java_path.trim().is_empty() || !Path::new(java_path).is_file() {
        return Err("NeoForge 安装器需要一把本机的 Java……去设置里挑一个，好吗？".to_string());
    }

    let mut parts = game_version.split('.');
    if parts.next() != Some("1") {
        return Err("NeoForge 暂时只认 1.x 的游戏版本……".to_string());
    }
    let minor = parts.next().unwrap_or("0");
    let patch = parts.next().unwrap_or("0");
    let prefix = format!("{minor}.{patch}.");

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(120))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?;

    emit(
        app,
        task_id,
        game_version,
        "正在查 NeoForge 版本",
        0,
        0,
        0,
        1,
        "preparing",
    );
    let metadata = client
        .get("https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml")
        .send()
        .await
        .map_err(|error| format!("NeoForge 版本列表没有连上……{error}"))?
        .error_for_status()
        .map_err(|error| format!("NeoForge 版本列表暂时没有回应……{error}"))?
        .text()
        .await
        .map_err(|error| format!("NeoForge 版本列表读不懂……{error}"))?;

    let mut versions: Vec<String> = metadata
        .split("<version>")
        .skip(1)
        .filter_map(|part| part.split("</version>").next())
        .map(str::trim)
        .filter(|value| value.starts_with(&prefix))
        .map(str::to_string)
        .collect();
    versions.sort_by_key(|value| version_key(value));
    let version = match loader_version
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            validate_id(value)?;
            value.to_string()
        }
        None => versions
            .last()
            .cloned()
            .ok_or_else(|| format!("NeoForge 还没有为 {game_version} 准备安装器……"))?,
    };

    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }

    let installer_url = format!(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/{version}/neoforge-{version}-installer.jar"
    );
    let installer = std::env::temp_dir().join(format!("ripples-neoforge-{task_id}.jar"));
    let response = client
        .get(&installer_url)
        .send()
        .await
        .map_err(|error| format!("NeoForge 安装器没有下载下来……{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "NeoForge 安装器暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    let total = response.content_length().unwrap_or(0);
    let mut output =
        File::create(&installer).map_err(|error| format!("NeoForge 安装器没有打开……{error}"))?;
    let mut stream = response.bytes_stream();
    let mut done = 0u64;
    let mut last = Instant::now() - Duration::from_secs(2);
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&installer);
            return Err("CANCELED".to_string());
        }
        let chunk = chunk.map_err(|error| format!("NeoForge 安装器下载中断……{error}"))?;
        output
            .write_all(&chunk)
            .map_err(|error| format!("NeoForge 安装器没有写成……{error}"))?;
        done += chunk.len() as u64;
        if last.elapsed() >= Duration::from_millis(220) {
            last = Instant::now();
            emit(
                app,
                task_id,
                game_version,
                "正在下载 NeoForge 安装器",
                done,
                total,
                0,
                1,
                "downloading",
            );
        }
    }
    output.flush().map_err(|error| error.to_string())?;
    drop(output);

    emit(
        app,
        task_id,
        game_version,
        "正在运行 NeoForge 安装器",
        total,
        total,
        0,
        1,
        "downloading",
    );
    let result = Command::new(java_path)
        .arg("-jar")
        .arg(&installer)
        .arg("--installClient")
        .current_dir(game_dir)
        .output();
    let _ = fs::remove_file(&installer);
    let output = result.map_err(|error| format!("NeoForge 安装器没有跑起来……{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail = stderr
            .chars()
            .rev()
            .take(700)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();
        return Err(format!(
            "NeoForge 安装器没有完成……{}",
            if tail.trim().is_empty() {
                format!("退出码 {:?}", output.status.code())
            } else {
                tail
            }
        ));
    }

    let created = fs::read_dir(game_dir.join("versions"))
        .map_err(|error| format!("版本文件夹没有读出来……{error}"))?
        .flatten()
        .any(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            name.contains("neoforge") && name.contains(&version.to_lowercase())
        });
    if !created {
        return Err("NeoForge 安装器跑完了，但人家没有找到新版本文件夹……".to_string());
    }
    emit(
        app,
        task_id,
        game_version,
        "NeoForge 已经准备好了",
        total,
        total,
        1,
        1,
        "done",
    );
    Ok(())
}

pub async fn install_optifine(
    app: AppHandle,
    registry: download::DownloadRegistry,
    task_id: String,
    game_dir: String,
    game_version: String,
    installer_path: String,
    java_path: String,
) -> Result<DownloadTaskInfo, String> {
    let version_id = format!("{game_version}-optifine");
    let flag = registry.register(&task_id, &version_id)?;
    let info = DownloadTaskInfo {
        task_id: task_id.clone(),
        version_id: version_id.clone(),
    };
    let app_for_task = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = install_optifine_inner(
            &app_for_task,
            &flag,
            &task_id,
            &game_dir,
            &game_version,
            &installer_path,
            &java_path,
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

async fn install_optifine_inner(
    app: &AppHandle,
    flag: &AtomicBool,
    task_id: &str,
    game_dir: &str,
    game_version: &str,
    installer_path: &str,
    java_path: &str,
) -> Result<(), String> {
    validate_id(game_version)?;
    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("游戏目录没有找到……先让 RL 找到世界，再安装 OptiFine，好吗？".to_string());
    }
    let base_version = game_dir
        .join("versions")
        .join(game_version)
        .join(format!("{game_version}.json"));
    if !base_version.is_file() {
        return Err(format!(
            "还没有安装原版 {game_version}……先把原版放进来，人家再替它披上 OptiFine。"
        ));
    }
    let installer_source = PathBuf::from(installer_path);
    if !installer_source.is_file() {
        return Err("OptiFine 安装器好像不在原来的地方了……重新选一次，好吗？".to_string());
    }
    if java_path.trim().is_empty() || !Path::new(java_path).is_file() {
        return Err("OptiFine 安装器需要一把本机的 Java……去设置里挑一个，好吗？".to_string());
    }

    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }
    emit(
        app,
        task_id,
        game_version,
        "正在准备 OptiFine 安装器",
        0,
        0,
        0,
        1,
        "preparing",
    );

    let installer = std::env::temp_dir().join(format!("ripples-optifine-{task_id}.jar"));
    fs::copy(&installer_source, &installer)
        .map_err(|error| format!("OptiFine 安装器没有复制好……{error}"))?;

    let before = version_dir_names(&game_dir);
    emit(
        app,
        task_id,
        game_version,
        "正在运行 OptiFine 安装器",
        0,
        0,
        0,
        1,
        "downloading",
    );
    let result = Command::new(java_path)
        .arg("-jar")
        .arg(&installer)
        .arg("--installClient")
        .current_dir(&game_dir)
        .output();
    let _ = fs::remove_file(&installer);
    let output = result.map_err(|error| format!("OptiFine 安装器没有跑起来……{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        let tail = detail
            .chars()
            .rev()
            .take(700)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();
        return Err(format!(
            "OptiFine 安装器没有完成……{}",
            if tail.trim().is_empty() {
                format!("退出码 {:?}", output.status.code())
            } else {
                tail
            }
        ));
    }

    let after = version_dir_names(&game_dir);
    let created = after
        .into_iter()
        .filter(|name| !before.contains(name))
        .find(|name| name.to_lowercase().contains("optifine"));
    match created {
        Some(name) => {
            emit(
                app,
                task_id,
                game_version,
                &format!("OptiFine 已经准备好了：{name}"),
                1,
                1,
                1,
                1,
                "done",
            );
            Ok(())
        }
        None => Err(
            "OptiFine 安装器跑完了，但人家没有找到新版本文件夹……它可能把文件放在别的地方了。"
                .to_string(),
        ),
    }
}

fn version_dir_names(game_dir: &Path) -> Vec<String> {
    fs::read_dir(game_dir.join("versions"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderVersionInfo {
    pub version: String,
    pub label: String,
    pub stable: bool,
}

pub async fn list_versions(
    game_version: &str,
    kind: &str,
) -> Result<Vec<LoaderVersionInfo>, String> {
    validate_id(game_version)?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(45))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?;

    let mut rows = match kind {
        "fabric" | "quilt" => {
            let meta_base = if kind == "fabric" {
                "https://meta.fabricmc.net/v2"
            } else {
                "https://meta.quiltmc.org/v3"
            };
            let url = format!("{meta_base}/versions/loader/{game_version}");
            let value: Value = client
                .get(url)
                .send()
                .await
                .map_err(|error| format!("加载器版本列表没有连上……{error}"))?
                .error_for_status()
                .map_err(|error| format!("加载器版本列表暂时没有回应……{error}"))?
                .json()
                .await
                .map_err(|error| format!("加载器版本列表读不懂……{error}"))?;
            value
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            let version = item
                                .pointer("/loader/version")
                                .and_then(Value::as_str)?
                                .to_string();
                            let stable = item
                                .pointer("/loader/stable")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            Some(LoaderVersionInfo {
                                label: if stable {
                                    format!("{version} · 稳定")
                                } else {
                                    version.clone()
                                },
                                version,
                                stable,
                            })
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        }
        "forge" => {
            let xml = client
                .get("https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml")
                .send()
                .await
                .map_err(|error| format!("Forge 版本列表没有连上……{error}"))?
                .error_for_status()
                .map_err(|error| format!("Forge 版本列表暂时没有回应……{error}"))?
                .text()
                .await
                .map_err(|error| format!("Forge 版本列表读不懂……{error}"))?;
            let prefix = format!("{game_version}-");
            maven_versions(&xml)
                .into_iter()
                .filter(|value| value.starts_with(&prefix))
                .map(|version| LoaderVersionInfo {
                    label: version.clone(),
                    version,
                    stable: true,
                })
                .collect()
        }
        "neoforge" => {
            let mut parts = game_version.split('.');
            if parts.next() != Some("1") {
                return Ok(Vec::new());
            }
            let minor = parts.next().unwrap_or("0");
            let patch = parts.next().unwrap_or("0");
            let prefix = format!("{minor}.{patch}.");
            let xml = client
                .get("https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml")
                .send()
                .await
                .map_err(|error| format!("NeoForge 版本列表没有连上……{error}"))?
                .error_for_status()
                .map_err(|error| format!("NeoForge 版本列表暂时没有回应……{error}"))?
                .text()
                .await
                .map_err(|error| format!("NeoForge 版本列表读不懂……{error}"))?;
            maven_versions(&xml)
                .into_iter()
                .filter(|value| value.starts_with(&prefix))
                .map(|version| LoaderVersionInfo {
                    label: version.clone(),
                    version,
                    stable: true,
                })
                .collect()
        }
        _ => Vec::new(),
    };

    rows.sort_by(|left, right| version_key(&right.version).cmp(&version_key(&left.version)));
    rows.dedup_by(|left, right| left.version == right.version);
    rows.truncate(80);
    Ok(rows)
}

fn maven_versions(xml: &str) -> Vec<String> {
    xml.split("<version>")
        .skip(1)
        .filter_map(|part| part.split("</version>").next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

fn version_key(value: &str) -> Vec<u64> {
    value
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

struct LibraryTarget {
    url: String,
    path: PathBuf,
    sha1: String,
}

async fn install_forge(
    app: &AppHandle,
    flag: &AtomicBool,
    task_id: &str,
    game_dir: &Path,
    game_version: &str,
    java_path: &str,
    loader_version: Option<&str>,
) -> Result<(), String> {
    if java_path.trim().is_empty() || !Path::new(java_path).is_file() {
        return Err("Forge 安装器需要一把本机的 Java……去设置里挑一个，好吗？".to_string());
    }

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(120))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("网络没有准备好……{error}"))?;

    emit(
        app,
        task_id,
        game_version,
        "正在查 Forge 版本",
        0,
        0,
        0,
        1,
        "preparing",
    );
    let promotions: Value = client
        .get("https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json")
        .send()
        .await
        .map_err(|error| format!("Forge 版本列表没有连上……{error}"))?
        .error_for_status()
        .map_err(|error| format!("Forge 版本列表暂时没有回应……{error}"))?
        .json()
        .await
        .map_err(|error| format!("Forge 版本列表读不懂……{error}"))?;

    let forge_version = match loader_version
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            validate_id(value)?;
            value.to_string()
        }
        None => {
            let promos = promotions
                .get("promos")
                .and_then(Value::as_object)
                .ok_or_else(|| "Forge 没有给出可用的版本列表……".to_string())?;
            let suffix = promos
                .get(&format!("{game_version}-recommended"))
                .or_else(|| promos.get(&format!("{game_version}-latest")))
                .and_then(Value::as_str)
                .ok_or_else(|| format!("Forge 还没有为 {game_version} 准备安装器……"))?;
            format!("{game_version}-{suffix}")
        }
    };

    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }

    let installer_url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{forge_version}/forge-{forge_version}-installer.jar"
    );
    let installer = std::env::temp_dir().join(format!("ripples-forge-{task_id}.jar"));
    let response = client
        .get(&installer_url)
        .send()
        .await
        .map_err(|error| format!("Forge 安装器没有下载下来……{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Forge 安装器暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }
    let total = response.content_length().unwrap_or(0);
    let mut output =
        File::create(&installer).map_err(|error| format!("Forge 安装器没有打开……{error}"))?;
    let mut stream = response.bytes_stream();
    let mut done = 0u64;
    let mut last = Instant::now() - Duration::from_secs(2);
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&installer);
            return Err("CANCELED".to_string());
        }
        let chunk = chunk.map_err(|error| format!("Forge 安装器下载中断……{error}"))?;
        output
            .write_all(&chunk)
            .map_err(|error| format!("Forge 安装器没有写成……{error}"))?;
        done += chunk.len() as u64;
        if last.elapsed() >= Duration::from_millis(220) {
            last = Instant::now();
            emit(
                app,
                task_id,
                game_version,
                "正在下载 Forge 安装器",
                done,
                total,
                0,
                1,
                "downloading",
            );
        }
    }
    output.flush().map_err(|error| error.to_string())?;
    drop(output);

    emit(
        app,
        task_id,
        game_version,
        "正在运行 Forge 安装器",
        total,
        total,
        0,
        1,
        "downloading",
    );
    let result = Command::new(java_path)
        .arg("-jar")
        .arg(&installer)
        .arg("--installClient")
        .current_dir(game_dir)
        .output();
    let _ = fs::remove_file(&installer);
    let output = result.map_err(|error| format!("Forge 安装器没有跑起来……{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail = stderr
            .chars()
            .rev()
            .take(700)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();
        return Err(format!(
            "Forge 安装器没有完成……{}",
            if tail.trim().is_empty() {
                format!("退出码 {:?}", output.status.code())
            } else {
                tail
            }
        ));
    }

    let version_dir = game_dir
        .join("versions")
        .join(format!("{game_version}-forge-{forge_version}"));
    if !version_dir.is_dir() {
        return Err("Forge 安装器跑完了，但人家没有找到新版本文件夹……".to_string());
    }
    emit(
        app,
        task_id,
        &format!("{game_version}-forge-{forge_version}"),
        "Forge 已经准备好了",
        total,
        total,
        1,
        1,
        "done",
    );
    Ok(())
}

fn library_target(game_dir: &Path, library: &Value) -> Option<LibraryTarget> {
    let name = library.get("name")?.as_str()?;
    let relative = maven_path(name)?;
    let base = library
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("https://libraries.minecraft.net/");
    let base = if base.ends_with('/') {
        base.to_string()
    } else {
        format!("{base}/")
    };
    let sha1 = library
        .get("sha1")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let path = game_dir.join("libraries").join(relative);
    Some(LibraryTarget {
        url: format!("{base}{}", maven_path(name)?),
        path,
        sha1,
    })
}

fn maven_path(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = parts.get(3).filter(|value| !value.is_empty());
    let file = match classifier {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.jar"),
        None => format!("{artifact}-{version}.jar"),
    };
    Some(format!("{group}/{artifact}/{version}/{file}"))
}

async fn download_library(
    client: &reqwest::Client,
    target: &LibraryTarget,
    flag: &AtomicBool,
    app: &AppHandle,
    task_id: &str,
    version_id: &str,
    done_files: &AtomicU64,
    done_bytes: &AtomicU64,
    total_files: u64,
    last_emit: &std::sync::Mutex<Instant>,
) -> Result<(), String> {
    if target.path.is_file() && target.sha1.is_empty() {
        done_files.fetch_add(1, Ordering::Relaxed);
        if let Ok(metadata) = fs::metadata(&target.path) {
            done_bytes.fetch_add(metadata.len(), Ordering::Relaxed);
        }
        emit_if_due(
            app,
            task_id,
            version_id,
            done_files,
            done_bytes,
            total_files,
            last_emit,
        );
        return Ok(());
    }

    if flag.load(Ordering::Relaxed) {
        return Err("CANCELED".to_string());
    }

    if let Some(parent) = target.path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("库文件夹没有建好……{error}"))?;
    }
    let part = target.path.with_extension("part");
    let response = client
        .get(&target.url)
        .send()
        .await
        .map_err(|error| format!("{} 没有下载下来……{error}", target.url))?;
    if !response.status().is_success() {
        return Err(format!(
            "{} 暂时没有回应……（HTTP {}）",
            target.url,
            response.status().as_u16()
        ));
    }
    let mut output = File::create(&part).map_err(|error| format!("库文件没有打开……{error}"))?;
    let mut hasher = Sha1::new();
    let mut stream = response.bytes_stream();
    let mut size = 0u64;
    while let Some(chunk) = stream.next().await {
        if flag.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&part);
            return Err("CANCELED".to_string());
        }
        let chunk = chunk.map_err(|error| format!("库文件下载中断……{error}"))?;
        hasher.update(&chunk);
        output
            .write_all(&chunk)
            .map_err(|error| format!("库文件没有写成……{error}"))?;
        size += chunk.len() as u64;
        done_bytes.fetch_add(chunk.len() as u64, Ordering::Relaxed);
    }
    output.flush().map_err(|error| error.to_string())?;
    drop(output);

    if !target.sha1.is_empty() && !hex_digest(hasher.finalize()).eq_ignore_ascii_case(&target.sha1)
    {
        let _ = fs::remove_file(&part);
        return Err(format!("{} 的指纹不对……", target.url));
    }
    if target.path.exists() {
        let _ = fs::remove_file(&target.path);
    }
    fs::rename(&part, &target.path).map_err(|error| format!("库文件没有放稳……{error}"))?;
    let _ = size;
    done_files.fetch_add(1, Ordering::Relaxed);
    emit_if_due(
        app,
        task_id,
        version_id,
        done_files,
        done_bytes,
        total_files,
        last_emit,
    );
    Ok(())
}

fn emit_if_due(
    app: &AppHandle,
    task_id: &str,
    version_id: &str,
    done_files: &AtomicU64,
    done_bytes: &AtomicU64,
    total_files: u64,
    last_emit: &std::sync::Mutex<Instant>,
) {
    let should_emit = last_emit
        .lock()
        .map(|mut last| {
            if last.elapsed() < Duration::from_millis(180) {
                return false;
            }
            *last = Instant::now();
            true
        })
        .unwrap_or(true);
    if should_emit {
        emit(
            app,
            task_id,
            version_id,
            "正在下载加载器库",
            done_bytes.load(Ordering::Relaxed),
            0,
            done_files.load(Ordering::Relaxed),
            total_files,
            "downloading",
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit(
    app: &AppHandle,
    task_id: &str,
    version_id: &str,
    label: &str,
    done_bytes: u64,
    total_bytes: u64,
    done_files: u64,
    total_files: u64,
    status: &str,
) {
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            task_id: task_id.to_string(),
            version_id: version_id.to_string(),
            label: label.to_string(),
            done_bytes,
            total_bytes,
            done_files,
            total_files,
            status: status.to_string(),
        },
    );
}

fn validate_id(value: &str) -> Result<(), String> {
    if value.is_empty() || value.contains("..") || value.contains('/') || value.contains('\\') {
        return Err("这个版本名字里藏着不该有的小路……".to_string());
    }
    Ok(())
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
    fn maps_maven_coordinates() {
        assert_eq!(
            maven_path("net.fabricmc:fabric-loader:0.16.14").as_deref(),
            Some("net/fabricmc/fabric-loader/0.16.14/fabric-loader-0.16.14.jar")
        );
        assert_eq!(
            maven_path("org.example:demo:1.0:natives-windows").as_deref(),
            Some("org/example/demo/1.0/demo-1.0-natives-windows.jar")
        );
        assert!(maven_path("bad").is_none());
    }

    #[test]
    fn rejects_unsafe_ids() {
        assert!(validate_id("fabric-loader-0.16.14-1.21.1").is_ok());
        assert!(validate_id("../escape").is_err());
        assert!(validate_id("a/b").is_err());
    }
}
