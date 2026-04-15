mod commands;
mod config;
mod error;
mod formats;
mod hash;
mod pipeline;
mod timestamp;
mod trailing_bytes;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_default_config,
            commands::detect_format,
            commands::compute_file_hashes,
            commands::process_files,
            commands::scan_directory,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
