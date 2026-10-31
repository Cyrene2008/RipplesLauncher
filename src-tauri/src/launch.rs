use crate::model::{LaunchOptions, LaunchResult};
use md5::{Digest, Md5};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use zip::ZipArchive;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Default)]
struct EffectiveVersion {
    id: String,
    jar_id: String,
    main_class: String,
    asset_index: String,
    libraries: Vec<Value>,
    arguments: Option<Value>,
    minecraft_arguments: Option<String>,
    version_type: String,
    java_version: Option<u32>,
}

pub fn spawn(
    game_dir: &str,
    instance_id: &str,
    options: &LaunchOptions,
) -> Result<(LaunchResult, Child), String> {
    if instance_id.is_empty()
        || instance_id.contains("..")
        || instance_id.contains('/')
        || instance_id.contains('\\')
    {
        return Err("这个名字里藏着不该有的小路……人家不敢往里走。".to_string());
    }

    let game_dir = PathBuf::from(game_dir);
    if !game_dir.is_dir() {
        return Err("这个世界好像不在原来的地方了……人家找不到它的文件夹。".to_string());
    }
    let version_dir = game_dir.join("versions").join(instance_id);
    if !version_dir.is_dir() {
        return Err(format!(
            "人家没有在 {} 找到这个世界的版本小房间。",
            version_dir.display()
        ));
    }
    let content_dir = if crate::instance::is_version_isolated(&version_dir) {
        version_dir.clone()
    } else {
        game_dir.clone()
    };

    let java_path = PathBuf::from(&options.java_path);
    if !java_path.is_file() {
        return Err("这把 Java 钥匙好像不在原位了……去「习惯」里重新挑一把，好吗？".to_string());
    }

    let effective = load_effective_version(&game_dir, instance_id, 0)?;
    if effective.main_class.trim().is_empty() {
        return Err("这一页少了 mainClass，世界不知道该从哪里醒来……".to_string());
    }
    if let Some(required) = effective.java_version {
        if options.java_major > 0 && options.java_major < required {
            return Err(format!(
                "这扇门需要 Java {required} 以上，当前是 {}……去「习惯」里换一把更合适的钥匙，好吗？",
                options.java_major
            ));
        }
    }

    let features = build_features(options);
    let mut warnings = Vec::new();

    let natives_dir = version_dir.join("natives-rl");
    extract_natives(&effective.libraries, &game_dir, &natives_dir, &features)?;

    let (classpath, missing) = build_classpath(&effective, &game_dir, &features)?;
    if !missing.is_empty() {
        let preview = missing
            .iter()
            .take(3)
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("、");
        return Err(format!(
            "还缺几页行囊：{preview}{}。先把它们放回 libraries 里，人家再陪你出发，好吗？",
            if missing.len() > 3 { " 等" } else { "" }
        ));
    }

    let classpath_separator = if cfg!(windows) { ";" } else { ":" };
    let classpath_text = classpath
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(classpath_separator);

    let assets_dir = game_dir.join("assets");
    let asset_index = if effective.asset_index.trim().is_empty() {
        "legacy".to_string()
    } else {
        effective.asset_index.clone()
    };
    let asset_index_path = assets_dir
        .join("indexes")
        .join(format!("{asset_index}.json"));
    if !asset_index_path.is_file() {
        warnings.push(format!(
            "资源索引 {} 还没有回家，世界可能会少一点声音和颜色。",
            asset_index_path.display()
        ));
    }
    let game_assets = assets_dir.join("virtual").join("legacy");

    let version_jar = game_dir
        .join("versions")
        .join(&effective.jar_id)
        .join(format!("{}.jar", effective.jar_id));
    if !version_jar.is_file() {
        return Err(format!(
            "还缺版本核心 {}。先把这页放回去，人家再陪你出发，好吗？",
            version_jar.display()
        ));
    }

    let uuid = if options.auth_uuid.trim().is_empty() {
        offline_uuid(&options.username)
    } else {
        options.auth_uuid.clone()
    };
    let access_token = if options.access_token.trim().is_empty() {
        "0".to_string()
    } else {
        options.access_token.clone()
    };
    let user_type = if options.user_type.trim().is_empty() {
        "legacy".to_string()
    } else {
        options.user_type.clone()
    };
    let xuid = options.xuid.clone();
    let placeholders = build_placeholders(
        &game_dir,
        &content_dir,
        &natives_dir,
        &assets_dir,
        &game_assets,
        &version_jar,
        &classpath_text,
        classpath_separator,
        &asset_index,
        &effective.id,
        &uuid,
        &access_token,
        &user_type,
        &xuid,
        options,
    );

    let mut jvm_args = collect_jvm_args(&effective, &features);
    jvm_args.retain(|argument| {
        !argument.starts_with("-Xmx")
            && !argument.starts_with("-Xms")
            && !argument.starts_with("-Dlog4j2.formatMsgNoLookups=")
    });
    jvm_args.insert(0, format!("-Xmx{}M", options.memory_mb.clamp(512, 65_536)));
    jvm_args.insert(
        1,
        format!("-Xms{}M", (options.memory_mb / 2).clamp(256, 32_768)),
    );
    jvm_args.push("-Dlog4j2.formatMsgNoLookups=true".to_string());
    jvm_args.push("-Dminecraft.launcher.brand=RipplesLauncher".to_string());
    jvm_args.push("-Dminecraft.launcher.version=26.0.0".to_string());
    append_gc_args(&mut jvm_args, options, &mut warnings);
    if options.disable_lwjgl_unsafe
        && !has_jvm_arg(&jvm_args, "-Dorg.lwjgl.system.allocator=system")
    {
        jvm_args.push("-Dorg.lwjgl.system.allocator=system".to_string());
    }

    if options.account_mode == "authlib" {
        let agent = options.authlib_agent_path.trim();
        let server = options.authlib_server_url.trim();
        if agent.is_empty() || server.is_empty() {
            return Err(
                "第三方认证还缺 agent jar 或服务器地址……去「账号」页把它们补上，好吗？".to_string(),
            );
        }
        if !Path::new(agent).is_file() {
            return Err(
                "authlib-injector.jar 好像不在原来的地方了……去「账号」页重新选一次，好吗？"
                    .to_string(),
            );
        }
        if !(server.starts_with("http://") || server.starts_with("https://")) {
            return Err("认证服务器地址要以 http:// 或 https:// 开头……人家不敢乱连。".to_string());
        }
        jvm_args.push(format!("-javaagent:{agent}={server}"));
    }

    let has_classpath = jvm_args.iter().any(|argument| {
        argument.contains("${classpath}") || argument == "-cp" || argument == "-classpath"
    });
    if !has_classpath {
        jvm_args.push("-cp".to_string());
        jvm_args.push(classpath_text.clone());
    }
    if !jvm_args
        .iter()
        .any(|argument| argument.starts_with("-Djava.library.path="))
    {
        jvm_args.push(format!("-Djava.library.path={}", natives_dir.display()));
    }
    if !options.extra_jvm_args.trim().is_empty() {
        jvm_args.extend(
            options
                .extra_jvm_args
                .split_whitespace()
                .map(str::to_string),
        );
    }

    let mut game_args = collect_game_args(&effective, &features);
    if !options.extra_game_args.trim().is_empty() {
        game_args.extend(
            options
                .extra_game_args
                .split_whitespace()
                .map(str::to_string),
        );
    }
    ensure_game_flag(&mut game_args, "--username", &options.username);
    ensure_game_flag(&mut game_args, "--version", &effective.id);
    ensure_game_flag(&mut game_args, "--gameDir", &content_dir.to_string_lossy());
    ensure_game_flag(&mut game_args, "--assetsDir", &assets_dir.to_string_lossy());
    ensure_game_flag(&mut game_args, "--assetIndex", &asset_index);
    ensure_game_flag(&mut game_args, "--uuid", &uuid);
    ensure_game_flag(&mut game_args, "--accessToken", &access_token);
    ensure_game_flag(&mut game_args, "--userType", &user_type);
    if !xuid.is_empty() {
        ensure_game_flag(&mut game_args, "--xuid", &xuid);
    }
    ensure_game_flag(&mut game_args, "--versionType", "RipplesLauncher");
    ensure_game_flag(&mut game_args, "--userProperties", "{}");
    if options.width > 0 && options.height > 0 {
        ensure_game_flag(&mut game_args, "--width", &options.width.to_string());
        ensure_game_flag(&mut game_args, "--height", &options.height.to_string());
    }

    jvm_args = jvm_args
        .into_iter()
        .map(|argument| replace_placeholders(&argument, &placeholders))
        .collect();
    game_args = game_args
        .into_iter()
        .map(|argument| replace_placeholders(&argument, &placeholders))
        .collect();

    if !game_args.iter().any(|argument| argument == "--username") {
        game_args.push("--username".to_string());
        game_args.push(options.username.clone());
    }

    run_pre_launch_command(&content_dir, &options.pre_launch_command, &mut warnings)?;

    let logs_dir = content_dir.join("logs");
    fs::create_dir_all(&logs_dir).map_err(|error| error.to_string())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let log_path = logs_dir.join(format!("ripples-{timestamp}.log"));
    let log_file = File::create(&log_path).map_err(|error| error.to_string())?;
    let error_file = log_file.try_clone().map_err(|error| error.to_string())?;

    let mut command = Command::new(&java_path);
    command
        .args(&jvm_args)
        .arg(&effective.main_class)
        .args(&game_args)
        .current_dir(&content_dir)
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(error_file));
    #[cfg(target_os = "windows")]
    command.creation_flags(CREATE_NO_WINDOW);
    #[cfg(target_os = "windows")]
    if options.use_high_performance_gpu {
        command.env("SHIM_MCCOMPAT", "0x800000001");
    }

    let child = command
        .spawn()
        .map_err(|error| format!("门没有被推开……Java 说：{error}"))?;

    let mut display_parts = vec![options.java_path.clone()];
    display_parts.extend(jvm_args.iter().cloned());
    display_parts.push(effective.main_class.clone());
    display_parts.extend(game_args.iter().cloned());
    let display = display_parts
        .iter()
        .map(|argument| quote_argument(argument))
        .collect::<Vec<_>>()
        .join(" ");

    Ok((
        LaunchResult {
            pid: child.id(),
            command: display,
            log_path: log_path.to_string_lossy().to_string(),
            warnings,
        },
        child,
    ))
}

fn has_jvm_arg(args: &[String], needle: &str) -> bool {
    args.iter().any(|argument| argument == needle)
}

fn push_jvm_flag(args: &mut Vec<String>, flag: &str) {
    if !has_jvm_arg(args, flag) {
        args.push(flag.to_string());
    }
}

fn append_gc_args(args: &mut Vec<String>, options: &LaunchOptions, warnings: &mut Vec<String>) {
    let mode = options.gc_mode.trim().to_ascii_lowercase();
    let explicit = matches!(mode.as_str(), "g1" | "g1_tuned" | "zgc" | "zgc_gen");
    if explicit {
        args.retain(|argument| {
            !(argument.starts_with("-XX:+Use") && argument.ends_with("GC"))
                && argument != "-XX:+ZGenerational"
        });
    }
    let mut g1_selected = false;
    match mode.as_str() {
        "g1" | "g1_tuned" => {
            push_jvm_flag(args, "-XX:+UseG1GC");
            g1_selected = true;
        }
        "zgc" | "zgc_gen" => {
            if options.java_major == 0 || options.java_major < 15 {
                warnings
                    .push("这个 Java 还不认识 ZGC，人家改用 JVM 默认的垃圾回收器了。".to_string());
            } else {
                push_jvm_flag(args, "-XX:+UseZGC");
                if mode == "zgc_gen" {
                    if options.java_major >= 21 {
                        push_jvm_flag(args, "-XX:+ZGenerational");
                    } else {
                        warnings.push("分代 ZGC 需要 Java 21 以上，这次先用普通 ZGC。".to_string());
                    }
                }
            }
        }
        _ => {}
    }

    if mode == "g1_tuned" {
        for flag in [
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=50",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            "-XX:G1HeapRegionSize=8M",
            "-XX:G1ReservePercent=20",
            "-XX:G1HeapWastePercent=5",
            "-XX:G1MixedGCCountTarget=4",
            "-XX:InitiatingHeapOccupancyPercent=15",
            "-XX:G1MixedGCLiveThresholdPercent=90",
            "-XX:G1RSetUpdatingPauseTimePercent=5",
            "-XX:SurvivorRatio=32",
            "-XX:MaxTenuringThreshold=1",
        ] {
            push_jvm_flag(args, flag);
        }
    }

    if options.memory_optimize {
        if matches!(mode.as_str(), "" | "auto" | "g1") {
            args.retain(|argument| {
                !(argument.starts_with("-XX:+Use") && argument.ends_with("GC"))
                    || argument == "-XX:+UseG1GC"
            });
            if !g1_selected {
                push_jvm_flag(args, "-XX:+UseG1GC");
            }
            for flag in [
                "-XX:+ParallelRefProcEnabled",
                "-XX:MaxGCPauseMillis=200",
                "-XX:+UnlockExperimentalVMOptions",
                "-XX:+DisableExplicitGC",
                "-XX:+AlwaysPreTouch",
                "-XX:G1NewSizePercent=30",
                "-XX:G1MaxNewSizePercent=40",
                "-XX:G1HeapRegionSize=8M",
                "-XX:G1ReservePercent=20",
                "-XX:G1HeapWastePercent=5",
                "-XX:G1MixedGCCountTarget=4",
                "-XX:InitiatingHeapOccupancyPercent=15",
                "-XX:G1MixedGCLiveThresholdPercent=90",
                "-XX:G1RSetUpdatingPauseTimePercent=5",
                "-XX:SurvivorRatio=32",
                "-XX:MaxTenuringThreshold=1",
                "-XX:+PerfDisableSharedMem",
            ] {
                push_jvm_flag(args, flag);
            }
        } else if mode == "g1_tuned" {
            // 调优 G1 已经带着更细的参数，不再叠加第二套。
        } else {
            warnings.push(
                "内存优化参数是给 G1 准备的，和现在的 GC 选择不搭，人家就不硬塞了。".to_string(),
            );
        }
    }
}

fn run_pre_launch_command(
    content_dir: &Path,
    raw: &str,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(());
    }
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.arg("/C").arg(raw);
        command
    } else {
        let mut command = Command::new("sh");
        command.arg("-c").arg(raw);
        command
    };
    command
        .current_dir(content_dir)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    command.creation_flags(CREATE_NO_WINDOW);
    let output = command
        .output()
        .map_err(|error| format!("启动前命令没有跑起来……{error}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        let detail = detail.trim();
        let detail = if detail.chars().count() > 300 {
            detail.chars().take(300).collect::<String>()
        } else {
            detail.to_string()
        };
        return Err(format!(
            "启动前命令没有走完……（退出码 {}）{}",
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "未知".to_string()),
            if detail.is_empty() {
                String::new()
            } else {
                format!("：{detail}")
            }
        ));
    }
    warnings.push("启动前命令已经跑完。".to_string());
    Ok(())
}

fn load_effective_version(
    game_dir: &Path,
    instance_id: &str,
    depth: u8,
) -> Result<EffectiveVersion, String> {
    if depth > 16 {
        return Err("这个世界的继承链绕成了死结……人家解不开。".to_string());
    }
    let version_dir = game_dir.join("versions").join(instance_id);
    let json_path = find_version_json(&version_dir)
        .ok_or_else(|| format!("人家没有找到 {} 的版本 JSON。", version_dir.display()))?;
    let text = fs::read_to_string(&json_path).map_err(|error| error.to_string())?;
    let json: Value =
        serde_json::from_str(&text).map_err(|error| format!("这一页 JSON 读不懂：{error}"))?;

    let parent = if let Some(parent_id) = json.get("inheritsFrom").and_then(Value::as_str) {
        Some(load_effective_version(game_dir, parent_id, depth + 1)?)
    } else {
        None
    };

    let id = json
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or(instance_id)
        .to_string();
    let jar_id = json
        .get("jar")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| parent.as_ref().map(|value| value.jar_id.clone()))
        .unwrap_or_else(|| id.clone());
    let main_class = json
        .get("mainClass")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| parent.as_ref().map(|value| value.main_class.clone()))
        .unwrap_or_default();
    let asset_index = json
        .pointer("/assetIndex/id")
        .and_then(Value::as_str)
        .or_else(|| json.get("assets").and_then(Value::as_str))
        .map(str::to_string)
        .or_else(|| parent.as_ref().map(|value| value.asset_index.clone()))
        .unwrap_or_else(|| "legacy".to_string());

    let mut libraries = parent
        .as_ref()
        .map(|value| value.libraries.clone())
        .unwrap_or_default();
    if let Some(child_libraries) = json.get("libraries").and_then(Value::as_array) {
        for library in child_libraries {
            let name = library
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if let Some(existing) = libraries
                .iter_mut()
                .find(|item| item.get("name").and_then(Value::as_str).unwrap_or_default() == name)
            {
                *existing = library.clone();
            } else {
                libraries.push(library.clone());
            }
        }
    }

    let arguments = merge_arguments(
        parent.as_ref().and_then(|value| value.arguments.as_ref()),
        json.get("arguments"),
    );
    let minecraft_arguments = json
        .get("minecraftArguments")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            parent
                .as_ref()
                .and_then(|value| value.minecraft_arguments.clone())
        });
    let version_type = json
        .get("type")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| parent.as_ref().map(|value| value.version_type.clone()))
        .unwrap_or_else(|| "RipplesLauncher".to_string());
    let java_version = json
        .pointer("/javaVersion/majorVersion")
        .and_then(Value::as_u64)
        .map(|value| value as u32)
        .or_else(|| parent.as_ref().and_then(|value| value.java_version));

    Ok(EffectiveVersion {
        id,
        jar_id,
        main_class,
        asset_index,
        libraries,
        arguments,
        minecraft_arguments,
        version_type,
        java_version,
    })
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
        if name.ends_with(".json") {
            if let Ok(text) = fs::read_to_string(&path) {
                if text.contains("\"mainClass\"") {
                    return Some(path);
                }
            }
        }
    }
    None
}

fn merge_arguments(parent: Option<&Value>, child: Option<&Value>) -> Option<Value> {
    match (parent, child) {
        (None, None) => None,
        (Some(parent), None) => Some(parent.clone()),
        (None, Some(child)) => Some(child.clone()),
        (Some(parent), Some(child)) => {
            let mut result = parent.clone();
            if let (Some(parent_object), Some(child_object)) =
                (result.as_object_mut(), child.as_object())
            {
                for (key, value) in child_object {
                    if key == "jvm" || key == "game" {
                        let mut merged = parent_object
                            .get(key)
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        if let Some(child_values) = value.as_array() {
                            merged.extend(child_values.clone());
                        }
                        parent_object.insert(key.clone(), Value::Array(merged));
                    } else {
                        parent_object.insert(key.clone(), value.clone());
                    }
                }
            }
            Some(result)
        }
    }
}

fn build_features(options: &LaunchOptions) -> HashMap<String, bool> {
    let mut features = HashMap::new();
    features.insert("is_demo_user".to_string(), false);
    features.insert(
        "has_custom_resolution".to_string(),
        options.width > 0 && options.height > 0,
    );
    features.insert("has_quick_plays_support".to_string(), false);
    features.insert("is_quick_play_singleplayer".to_string(), false);
    features.insert("is_quick_play_multiplayer".to_string(), false);
    features.insert("is_quick_play_realms".to_string(), false);
    features
}

fn rules_allow(value: Option<&Value>, features: &HashMap<String, bool>) -> bool {
    let Some(rules) = value.and_then(Value::as_array) else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, features) {
            allowed = rule
                .get("action")
                .and_then(Value::as_str)
                .map(|action| action == "allow")
                .unwrap_or(false);
        }
    }
    allowed
}

fn rule_matches(rule: &Value, features: &HashMap<String, bool>) -> bool {
    if let Some(os) = rule.get("os") {
        if let Some(name) = os.get("name").and_then(Value::as_str) {
            let current = if cfg!(target_os = "windows") {
                "windows"
            } else if cfg!(target_os = "macos") {
                "osx"
            } else {
                "linux"
            };
            if name != current {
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

    if let Some(required_features) = rule.get("features").and_then(Value::as_object) {
        for (key, value) in required_features {
            let expected = value.as_bool().unwrap_or(false);
            if features.get(key).copied().unwrap_or(false) != expected {
                return false;
            }
        }
    }
    true
}

fn collect_argument_values(value: &Value, features: &HashMap<String, bool>, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_argument_values(item, features, out);
            }
        }
        Value::Object(object) => {
            if rules_allow(object.get("rules"), features) {
                if let Some(value) = object.get("value") {
                    collect_argument_values(value, features, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_jvm_args(effective: &EffectiveVersion, features: &HashMap<String, bool>) -> Vec<String> {
    let mut result = Vec::new();
    if let Some(arguments) = &effective.arguments {
        if let Some(jvm) = arguments.get("jvm") {
            collect_argument_values(jvm, features, &mut result);
        }
    }
    result
}

fn collect_game_args(
    effective: &EffectiveVersion,
    features: &HashMap<String, bool>,
) -> Vec<String> {
    let mut result = Vec::new();
    if let Some(arguments) = &effective.arguments {
        if let Some(game) = arguments.get("game") {
            collect_argument_values(game, features, &mut result);
        }
    }
    if result.is_empty() {
        if let Some(legacy) = &effective.minecraft_arguments {
            result.extend(legacy.split_whitespace().map(str::to_string));
        }
    }
    result
}

fn ensure_game_flag(args: &mut Vec<String>, flag: &str, value: &str) {
    if !args.iter().any(|argument| argument == flag) {
        args.push(flag.to_string());
        args.push(value.to_string());
    }
}

fn maven_path(name: &str) -> Option<PathBuf> {
    let (coordinates, extension) = match name.split_once('@') {
        Some((coordinates, extension)) => (coordinates, extension),
        None => (name, "jar"),
    };
    let parts: Vec<&str> = coordinates.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = parts.get(3).copied();
    let file_name = if let Some(classifier) = classifier {
        format!("{artifact}-{version}-{classifier}.{extension}")
    } else {
        format!("{artifact}-{version}.{extension}")
    };
    Some(
        PathBuf::from(group)
            .join(artifact)
            .join(version)
            .join(file_name),
    )
}

fn library_artifact_path(library: &Value, game_dir: &Path) -> Option<PathBuf> {
    if let Some(path) = library
        .pointer("/downloads/artifact/path")
        .and_then(Value::as_str)
    {
        return Some(game_dir.join("libraries").join(path));
    }
    let name = library.get("name").and_then(Value::as_str)?;
    maven_path(name).map(|path| game_dir.join("libraries").join(path))
}

fn native_artifact_path(library: &Value, game_dir: &Path) -> Option<PathBuf> {
    let natives = library.get("natives")?.as_object()?;
    let os_key = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    };
    let classifier_template = natives.get(os_key)?.as_str()?;
    let classifier = classifier_template.replace(
        "${arch}",
        if cfg!(target_pointer_width = "64") {
            "64"
        } else {
            "32"
        },
    );

    if let Some(path) = library
        .pointer(&format!("/downloads/classifiers/{classifier}/path"))
        .and_then(Value::as_str)
    {
        return Some(game_dir.join("libraries").join(path));
    }

    let name = library.get("name").and_then(Value::as_str)?;
    maven_path(&format!("{name}:{classifier}")).map(|path| game_dir.join("libraries").join(path))
}

fn build_classpath(
    effective: &EffectiveVersion,
    game_dir: &Path,
    features: &HashMap<String, bool>,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    let version_jar = game_dir
        .join("versions")
        .join(&effective.jar_id)
        .join(format!("{}.jar", effective.jar_id));
    let mut classpath = Vec::new();
    let mut missing = Vec::new();

    if version_jar.is_file() {
        classpath.push(version_jar);
    } else {
        missing.push(version_jar);
    }

    for library in &effective.libraries {
        if !rules_allow(library.get("rules"), features) {
            continue;
        }
        let has_natives = library.get("natives").is_some();
        let has_artifact = library.pointer("/downloads/artifact").is_some();
        if has_natives && !has_artifact {
            continue;
        }
        let Some(path) = library_artifact_path(library, game_dir) else {
            continue;
        };
        if path.is_file() {
            classpath.push(path);
        } else {
            missing.push(path);
        }
    }

    Ok((classpath, missing))
}

fn extract_natives(
    libraries: &[Value],
    game_dir: &Path,
    natives_dir: &Path,
    features: &HashMap<String, bool>,
) -> Result<(), String> {
    if natives_dir.exists() {
        fs::remove_dir_all(natives_dir).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(natives_dir).map_err(|error| error.to_string())?;

    for library in libraries {
        if !rules_allow(library.get("rules"), features) || library.get("natives").is_none() {
            continue;
        }
        let Some(path) = native_artifact_path(library, game_dir) else {
            continue;
        };
        if !path.is_file() {
            continue;
        }

        let file = File::open(&path).map_err(|error| error.to_string())?;
        let mut archive =
            ZipArchive::new(file).map_err(|error| format!("这个 natives 包读不开：{error}"))?;
        let excludes = library
            .pointer("/extract/exclude")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
            if entry.is_dir() {
                continue;
            }
            let Some(enclosed) = entry.enclosed_name() else {
                continue;
            };
            let entry_name = enclosed.to_string_lossy().replace('\\', "/");
            if entry_name.starts_with("META-INF/") {
                continue;
            }
            if excludes.iter().any(|exclude| {
                exclude
                    .as_str()
                    .map(|prefix| entry_name.starts_with(prefix))
                    .unwrap_or(false)
            }) {
                continue;
            }
            let target = natives_dir.join(enclosed);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let mut output = File::create(&target).map_err(|error| error.to_string())?;
            std::io::copy(&mut entry, &mut output).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn build_placeholders(
    game_dir: &Path,
    content_dir: &Path,
    natives_dir: &Path,
    assets_dir: &Path,
    game_assets: &Path,
    version_jar: &Path,
    classpath: &str,
    classpath_separator: &str,
    asset_index: &str,
    version_name: &str,
    uuid: &str,
    access_token: &str,
    user_type: &str,
    xuid: &str,
    options: &LaunchOptions,
) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert("classpath".to_string(), classpath.to_string());
    values.insert(
        "classpath_separator".to_string(),
        classpath_separator.to_string(),
    );
    values.insert(
        "natives_directory".to_string(),
        natives_dir.to_string_lossy().to_string(),
    );
    values.insert(
        "library_directory".to_string(),
        game_dir.join("libraries").to_string_lossy().to_string(),
    );
    values.insert(
        "libraries_directory".to_string(),
        game_dir.join("libraries").to_string_lossy().to_string(),
    );
    values.insert(
        "game_directory".to_string(),
        content_dir.to_string_lossy().to_string(),
    );
    values.insert(
        "assets_root".to_string(),
        assets_dir.to_string_lossy().to_string(),
    );
    values.insert(
        "game_assets".to_string(),
        game_assets.to_string_lossy().to_string(),
    );
    values.insert("assets_index_name".to_string(), asset_index.to_string());
    values.insert("version_name".to_string(), version_name.to_string());
    values.insert("version_type".to_string(), "RipplesLauncher".to_string());
    values.insert("launcher_name".to_string(), "RipplesLauncher".to_string());
    values.insert("launcher_version".to_string(), "26.0.0".to_string());
    values.insert(
        "primary_jar".to_string(),
        version_jar.to_string_lossy().to_string(),
    );
    values.insert("auth_player_name".to_string(), options.username.clone());
    values.insert("auth_uuid".to_string(), uuid.to_string());
    values.insert("auth_access_token".to_string(), access_token.to_string());
    values.insert("access_token".to_string(), access_token.to_string());
    values.insert(
        "auth_session".to_string(),
        format!("token:{access_token}:{uuid}"),
    );
    values.insert("user_type".to_string(), user_type.to_string());
    values.insert("user_properties".to_string(), "{}".to_string());
    values.insert("profile_name".to_string(), options.username.clone());
    values.insert("clientid".to_string(), String::new());
    values.insert("auth_xuid".to_string(), xuid.to_string());
    values.insert("resolution_width".to_string(), options.width.to_string());
    values.insert("resolution_height".to_string(), options.height.to_string());
    values.insert("quickPlayPath".to_string(), String::new());
    values.insert("quickPlaySingleplayer".to_string(), String::new());
    values.insert("quickPlayMultiplayer".to_string(), String::new());
    values.insert("quickPlayRealms".to_string(), String::new());
    values
}

fn replace_placeholders(argument: &str, values: &HashMap<String, String>) -> String {
    let mut result = argument.to_string();
    for (key, value) in values {
        result = result.replace(&format!("${{{key}}}"), value);
    }
    result
}

fn offline_uuid(username: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{username}").as_bytes());
    let mut bytes = hasher.finalize();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut hex = String::with_capacity(32);
    for byte in bytes.iter() {
        hex.push_str(&format!("{byte:02x}"));
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn quote_argument(argument: &str) -> String {
    if argument.is_empty() {
        "\"\"".to_string()
    } else if argument.contains(' ') || argument.contains('"') {
        format!("\"{}\"", argument.replace('"', "\\\""))
    } else {
        argument.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn options() -> LaunchOptions {
        serde_json::from_value(json!({
            "javaPath": "java",
            "memoryMb": 4096,
            "username": "Ripple",
            "width": 0,
            "height": 0
        }))
        .expect("launch options")
    }

    #[test]
    fn tuned_g1_replaces_other_gc_flags() {
        let mut options = options();
        options.gc_mode = "g1_tuned".to_string();
        options.java_major = 21;
        let mut args = vec!["-XX:+UseZGC".to_string()];
        let mut warnings = Vec::new();
        append_gc_args(&mut args, &options, &mut warnings);
        assert!(args.iter().any(|value| value == "-XX:+UseG1GC"));
        assert!(!args.iter().any(|value| value == "-XX:+UseZGC"));
        assert!(args.iter().any(|value| value == "-XX:MaxGCPauseMillis=50"));
    }

    #[test]
    fn generational_zgc_falls_back_below_java_21() {
        let mut options = options();
        options.gc_mode = "zgc_gen".to_string();
        options.java_major = 17;
        let mut args = Vec::new();
        let mut warnings = Vec::new();
        append_gc_args(&mut args, &options, &mut warnings);
        assert!(args.iter().any(|value| value == "-XX:+UseZGC"));
        assert!(!args.iter().any(|value| value == "-XX:+ZGenerational"));
        assert!(!warnings.is_empty());
    }

    #[test]
    fn memory_optimize_does_not_stack_on_tuned_g1() {
        let mut options = options();
        options.gc_mode = "g1_tuned".to_string();
        options.memory_optimize = true;
        options.java_major = 21;
        let mut args = Vec::new();
        let mut warnings = Vec::new();
        append_gc_args(&mut args, &options, &mut warnings);
        assert_eq!(
            args.iter()
                .filter(|value| value.as_str() == "-XX:MaxGCPauseMillis=50")
                .count(),
            1
        );
        assert!(!args.iter().any(|value| value == "-XX:MaxGCPauseMillis=200"));
    }
}
