use crate::model::JavaInfo;
use std::collections::HashSet;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn java_exe_name() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

pub fn detect_java() -> Result<Vec<JavaInfo>, String> {
    let mut candidates = Vec::new();

    if let Some(java_home) = env::var_os("JAVA_HOME") {
        candidates.push(PathBuf::from(java_home).join("bin").join(java_exe_name()));
    }
    if let Some(jdk_home) = env::var_os("JDK_HOME") {
        candidates.push(PathBuf::from(jdk_home).join("bin").join(java_exe_name()));
    }
    if let Some(path) = env::var_os("PATH") {
        for entry in env::split_paths(&path) {
            candidates.push(entry.join(java_exe_name()));
        }
    }

    for root in common_roots() {
        collect_java_in_dir(&root, 0, &mut candidates);
    }

    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for candidate in candidates {
        if !candidate.is_file() {
            continue;
        }
        let canonical = candidate.canonicalize().unwrap_or(candidate);
        let key = canonical.to_string_lossy().to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        if let Some(info) = probe_java(&canonical) {
            result.push(info);
        }
    }

    result.sort_by(|a, b| b.major.cmp(&a.major).then_with(|| a.path.cmp(&b.path)));
    Ok(result)
}

fn collect_java_in_dir(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    if depth > 4 || !dir.is_dir() {
        return;
    }
    let direct = dir.join("bin").join(java_exe_name());
    if direct.is_file() {
        out.push(direct);
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_java_in_dir(&path, depth + 1, out);
        }
    }
}

fn common_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Some(program_files) = env::var_os("ProgramFiles") {
            let base = PathBuf::from(program_files);
            for name in [
                "Java",
                "Eclipse Adoptium",
                "Microsoft",
                "Zulu",
                "BellSoft",
                "Amazon Corretto",
                "Semeru",
                "RedHat",
                "Azul",
                "JetBrains",
                "Android",
            ] {
                roots.push(base.join(name));
            }
        }
        if let Some(program_files_x86) = env::var_os("ProgramFiles(x86)") {
            let base = PathBuf::from(program_files_x86);
            for name in ["Java", "Minecraft Launcher", "Microsoft"] {
                roots.push(base.join(name));
            }
        }
        if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
            let base = PathBuf::from(local_app_data).join("Programs");
            for name in ["Eclipse Adoptium", "Microsoft", "Zulu", "BellSoft"] {
                roots.push(base.join(name));
            }
        }
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".jdks"));
            roots.push(home.join(".sdkman").join("candidates").join("java"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        roots.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
        roots.push(PathBuf::from("/System/Library/Java/JavaVirtualMachines"));
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".jdks"));
            roots.push(home.join(".sdkman").join("candidates").join("java"));
        }
    }

    #[cfg(target_os = "linux")]
    {
        roots.push(PathBuf::from("/usr/lib/jvm"));
        roots.push(PathBuf::from("/usr/java"));
        roots.push(PathBuf::from("/opt/java"));
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".jdks"));
            roots.push(home.join(".sdkman").join("candidates").join("java"));
        }
    }

    roots
}

fn probe_java(path: &Path) -> Option<JavaInfo> {
    let mut command = Command::new(path);
    command.args(["-XshowSettings:properties", "-version"]);
    #[cfg(target_os = "windows")]
    command.creation_flags(CREATE_NO_WINDOW);

    let output = command.output().ok()?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );

    let mut java_version = None;
    let mut vendor = None;
    let mut architecture = None;

    for line in text.lines() {
        let line = line.trim();
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "java.version" => java_version = Some(value.trim().to_string()),
                "java.vendor" => vendor = Some(value.trim().to_string()),
                "os.arch" => architecture = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }

    let first_version_line = text
        .lines()
        .find(|line| line.contains("version") && (line.contains('"') || line.contains("openjdk")))
        .unwrap_or("");

    let version = java_version.filter(|value| !value.is_empty()).or_else(|| {
        first_version_line
            .split('"')
            .nth(1)
            .map(|value| value.trim().to_string())
    })?;

    let major = parse_major(&version)?;
    if major < 5 || major > 120 {
        return None;
    }

    let architecture = architecture.unwrap_or_else(|| env::consts::ARCH.to_string());
    let lower_arch = architecture.to_lowercase();
    let is64_bit = lower_arch.contains("64")
        || lower_arch == "amd64"
        || lower_arch == "aarch64"
        || lower_arch == "arm64";

    let vendor = vendor.unwrap_or_else(|| {
        let lower = text.to_lowercase();
        if lower.contains("openjdk") {
            "OpenJDK".to_string()
        } else if lower.contains("adoptium") || lower.contains("temurin") {
            "Eclipse Adoptium".to_string()
        } else if lower.contains("graalvm") {
            "GraalVM".to_string()
        } else {
            "Java".to_string()
        }
    });

    Some(JavaInfo {
        path: path.to_string_lossy().to_string(),
        version,
        vendor,
        major,
        architecture,
        is64_bit,
    })
}

fn parse_major(version: &str) -> Option<u32> {
    let cleaned = version.trim().trim_start_matches("1.");
    let digits: String = cleaned
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    digits.parse().ok()
}
