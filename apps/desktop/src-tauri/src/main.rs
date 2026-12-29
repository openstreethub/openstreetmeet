//! Desktop app for running a streetlifting competition.
//!
//! This crate opens the window and answers the page in `apps/desktop/src`. The
//! rules of the sport live in [`osm_domain`].
//!
//! Run `cargo tauri dev` from `apps/desktop` to start the app and reload it as
//! you edit.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::preset_names])
        .run(tauri::generate_context!())
}
