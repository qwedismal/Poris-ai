use tauri::State;
use crate::AppState;

#[tauri::command]
pub fn list_tweaks() -> Result<Vec<serde_json::Value>, String> {
    Ok(vec![])
}

#[tauri::command]
pub fn apply_tweak(_id: String, _state: State<'_, AppState>) -> Result<String, String> {
    Ok("applied".into())
}

#[tauri::command]
pub fn revert_tweak(_id: String, _state: State<'_, AppState>) -> Result<String, String> {
    Ok("reverted".into())
}
