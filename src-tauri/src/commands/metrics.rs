use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_current(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let snapshot = state.metrics_collector.snapshot();
    Ok(serde_json::to_value(snapshot).unwrap())
}

#[tauri::command]
pub fn get_history(
    seconds: usize,
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let history = state.metrics_collector.get_history(seconds);
    Ok(serde_json::to_value(history).unwrap())
}
