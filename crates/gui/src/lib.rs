mod commands;
mod error;
mod state;

use commands::{generate::{generate_crate_cmd, pick_output_dir}, graph::{export_json, parse_json, sync_graph, validate_graph}};
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            parse_json,
            export_json,
            validate_graph,
            sync_graph,
            generate_crate_cmd,
            pick_output_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
