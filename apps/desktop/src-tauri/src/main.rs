//! Desktop app for running a streetlifting competition.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::preset_names])
        .run(tauri::generate_context!())
}
