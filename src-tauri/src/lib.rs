mod auth;
mod commands;
mod config;
mod curseforge;
mod download;
mod instance;
mod java;
mod launch;
mod loader;
mod memory;
mod model;
mod modrinth;
mod translate;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::LaunchRegistry::default())
        .manage(commands::WebviewHealth::default())
        .manage(auth::AuthRegistry::default())
        .manage(download::DownloadRegistry::default())
        .setup(|app| {
            use tauri::Manager;
            let health = app.state::<commands::WebviewHealth>().inner().clone();
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut strikes = 0u8;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(10));
                    if health.stale_for() < std::time::Duration::from_secs(45) {
                        strikes = 0;
                        continue;
                    }
                    if let Some(window) = handle.get_webview_window("main") {
                        if window.is_minimized().unwrap_or(false)
                            || !window.is_focused().unwrap_or(false)
                        {
                            health.touch();
                            strikes = 0;
                            continue;
                        }
                        strikes = strikes.saturating_add(1);
                        if strikes >= 2 || window.reload().is_err() {
                            handle.restart();
                        }
                    }
                    health.touch();
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::webview_heartbeat,
            commands::load_settings,
            commands::save_settings,
            commands::load_instance_settings,
            commands::save_instance_settings,
            commands::set_instance_isolation,
            commands::get_app_info,
            commands::detect_java,
            commands::prepare_memory,
            commands::scan_instances,
            commands::scan_instance_resources,
            commands::set_resource_enabled,
            commands::delete_resources,
            commands::delete_instance,
            commands::analyze_mods,
            commands::export_instance,
            commands::export_mrpack,
            commands::import_modpack,
            commands::install_mod,
            commands::read_log_tail,
            commands::read_latest_crash_report,
            commands::reveal_path,
            commands::open_url,
            commands::launch_instance,
            commands::cancel_launch,
            commands::begin_microsoft_login,
            commands::poll_microsoft_login,
            commands::restore_microsoft_login,
            commands::fetch_vanilla_catalog,
            commands::start_vanilla_install,
            commands::start_loader_install,
            commands::list_loader_versions,
            commands::start_optifine_install,
            commands::search_modrinth,
            commands::fetch_modrinth_versions,
            commands::translate_modrinth,
            commands::start_modrinth_install,
            commands::search_curseforge,
            commands::fetch_curseforge_files,
            commands::start_curseforge_install,
            commands::cancel_download,
            commands::account_state,
            commands::logout_account,
        ])
        .run(tauri::generate_context!())
        .expect("error while running RipplesLauncher");
}
