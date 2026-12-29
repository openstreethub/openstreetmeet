/// Returns the names of the rule presets shipped with the app.
#[tauri::command]
pub fn preset_names() -> Vec<String> {
    osm_domain::presets()
        .into_iter()
        .map(|preset| preset.name)
        .collect()
}
