use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=../.env");
    if std::env::var("CURSEFORGE_API_KEY").is_err() {
        if let Ok(text) = fs::read_to_string("../.env") {
            for line in text.lines() {
                let line = line.trim();
                if let Some(value) = line.strip_prefix("CURSEFORGE_API_KEY=") {
                    let value = value.trim().trim_matches('"').trim_matches('\'');
                    if !value.is_empty() {
                        println!("cargo:rustc-env=CURSEFORGE_API_KEY={value}");
                    }
                    break;
                }
            }
        }
    }
    tauri_build::build()
}
