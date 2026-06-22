use crate::AppState;
use crate::metrics::analyzer::Analyzer;
use tauri::State;

#[tauri::command]
pub async fn get_system_info(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let snapshot = state.metrics_collector.snapshot();
    Ok(serde_json::json!({
        "os": std::env::consts::OS,
        "hostname": std::env::var("COMPUTERNAME").unwrap_or_default(),
        "username": std::env::var("USERNAME").unwrap_or_default(),
        "cpu_name": snapshot.cpu.name,
        "cpu_cores": snapshot.cpu.cores,
        "ram_total_gb": snapshot.ram.total_mb as f32 / 1024.0,
        "is_ssd": snapshot.disk.is_ssd,
    }))
}

#[tauri::command]
pub async fn get_full_diagnostics(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let snapshot = state.metrics_collector.snapshot();
    let diagnosis = Analyzer::analyze(&snapshot);
    Ok(serde_json::json!({ "snapshot": snapshot, "diagnosis": diagnosis }))
}
