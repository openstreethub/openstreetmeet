//! Commands the page can call.
//!
//! To add one, write a function with `#[tauri::command]` here, list it in
//! `generate_handler!` in `main.rs`, and give it a typed function in
//! `apps/desktop/src/lib/commands.ts`.

/// Returns the names of the rule presets shipped with the app.
#[tauri::command]
pub fn preset_names() -> Vec<String> {
    osm_domain::presets()
        .into_iter()
        .map(|preset| preset.name)
        .collect()
}
