use crate::AppState;
use crate::metrics::analyzer::Analyzer;
use std::path::PathBuf;
use tauri::{State, Emitter};

#[tauri::command]
pub async fn ask_poros(
    question: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let snapshot = state.metrics_collector.snapshot();
    let diagnosis = Analyzer::analyze(&snapshot);

    let client = state.ai_client.lock();
    if !client.is_loaded() {
        return Err("🐾 AI модель не загружена. Открой Настройки → AI и скачай модель.".to_string());
    }
    client.ask(&question, &snapshot, &diagnosis)
}

#[tauri::command]
pub async fn check_ai_status(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let client = state.ai_client.lock();
    let mm = state.model_manager.as_ref();
    let downloaded = mm.list_downloaded();
    let total_size = mm.total_size_mb();
    let models_dir = mm.models_dir().to_string_lossy().to_string();

    Ok(serde_json::json!({
        "loaded": client.is_loaded(),
        "current_model": client.current_model(),
        "loaded_path": client.loaded_path(),
        "downloaded": downloaded,
        "models_dir": models_dir,
        "total_size_mb": total_size
    }))
}

#[tauri::command]
pub async fn list_models() -> Result<Vec<crate::ai::ModelInfo>, String> {
    Ok(crate::ai::ModelManager::catalog())
}

#[tauri::command]
pub async fn download_model(
    model_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mm = state.model_manager.as_ref();
    let app_clone = app.clone();
    let model_id_clone = model_id.clone();

    let path = mm.download(model_id.clone(), move |downloaded, total| {
        let payload = serde_json::json!({
            "model": model_id_clone,
            "downloaded": downloaded,
            "total": total,
            "percent": (downloaded as f32 / total as f32) * 100.0
        });
        let _ = app_clone.emit("download-progress", payload);
    }).await.map_err(|e| e.to_string())?;

    // Авто-загружаем модель
    let mut client = state.ai_client.lock();
    client.load(&path).map_err(|e| e.to_string())?;

    Ok("Готово".to_string())
}

#[tauri::command]
pub async fn set_ai_model(
    model_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mm = state.model_manager.as_ref();
    let path = mm.get_path(&model_id)
        .ok_or_else(|| format!("Модель {} не скачана", model_id))?;
    let mut client = state.ai_client.lock();
    client.load(&path).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn delete_model(
    model_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.model_manager.delete(&model_id).map_err(|e| e.to_string())
}
