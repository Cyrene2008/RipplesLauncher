mod commands;
mod instance;
mod java;
mod launch;
mod model;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::detect_java,
            commands::scan_instances,
            commands::scan_instance_resources,
            commands::set_resource_enabled,
            commands::read_log_tail,
            commands::reveal_path,
            commands::open_url,
            commands::launch_instance,
        ])
        .run(tauri::generate_context!())
        .expect("error while running RipplesLauncher");
}
