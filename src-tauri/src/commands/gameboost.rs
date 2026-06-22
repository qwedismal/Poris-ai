use tauri::State;
use crate::AppState;

#[tauri::command]
pub fn activate(_state: State<'_, AppState>) -> Result<String, String> {
    Ok("activated".into())
}

#[tauri::command]
pub fn deactivate(_state: State<'_, AppState>) -> Result<String, String> {
    Ok("deactivated".into())
}

#[tauri::command]
pub fn is_active(_state: State<'_, AppState>) -> Result<bool, String> {
    Ok(false)
}
