use tauri::State;
use crate::AppState;

#[tauri::command]
pub fn scan_cleanable(_state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "size_mb": 0 }))
}

#[tauri::command]
pub fn clean_temp(_state: State<'_, AppState>) -> Result<String, String> {
    Ok("cleaned".into())
}

#[tauri::command]
pub fn clean_ram(_state: State<'_, AppState>) -> Result<String, String> {
    Ok("ram cleaned".into())
}
