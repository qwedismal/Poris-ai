mod system;
mod ai;
mod metrics;
mod tweaks;
mod cleaner;
mod gameboost;
mod commands;
mod utils;

use parking_lot::Mutex;
use std::sync::Arc;
use tauri::Manager;

pub struct AppState {
    pub metrics_collector: Arc<metrics::collector::MetricsCollector>,
    pub ai_client: Arc<Mutex<ai::llama::EmbeddedAI>>,
    pub system_info: Arc<system::SystemInfo>,
    pub tweak_engine: Arc<tweaks::TweakEngine>,
    pub game_boost: Arc<gameboost::GameBoost>,
    pub cleaner: Arc<cleaner::Cleaner>,
    pub model_manager: Arc<ai::ModelManager>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("🐾 Запуск Poros AI v0.1.0...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = AppState {
                metrics_collector: Arc::new(metrics::collector::MetricsCollector::new()),
                ai_client: Arc::new(Mutex::new(ai::llama::EmbeddedAI::new())),
                system_info: Arc::new(system::SystemInfo::new()),
                tweak_engine: Arc::new(tweaks::TweakEngine::new()),
                game_boost: Arc::new(gameboost::GameBoost::new()),
                cleaner: Arc::new(cleaner::Cleaner::new()),
                model_manager: Arc::new(ai::ModelManager::new()),
            };

            // Фоновый мониторинг
            let collector = state.metrics_collector.clone();
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                metrics::background::start_monitoring(collector, app_handle).await;
            });

            // Авто-загрузка AI модели, если она уже скачана
            let ai_arc = state.ai_client.clone();
            let mm_arc = state.model_manager.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(Some(path)) = mm_arc.find_any_downloaded() {
                    log::info!("🐾 Найдена скачанная модель: {:?}", path);
                    if let Ok(mut ai) = ai_arc.try_lock() {
                        let _ = ai.load(&path);
                    }
                }
            });

            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_info,
            commands::system::get_full_diagnostics,
            commands::ai::ask_poros,
            commands::ai::check_ai_status,
            commands::ai::set_ai_model,
            commands::ai::download_model,
            commands::ai::delete_model,
            commands::ai::list_models,
            commands::tweaks::list_tweaks,
            commands::tweaks::apply_tweak,
            commands::tweaks::revert_tweak,
            commands::cleaner::scan_cleanable,
            commands::cleaner::clean_temp,
            commands::cleaner::clean_ram,
            commands::gameboost::activate,
            commands::gameboost::deactivate,
            commands::gameboost::is_active,
            commands::metrics::get_current,
            commands::metrics::get_history,
            commands::utils::execute_command,
            commands::utils::kill_process,
            commands::utils::open_path,
        ])
        .run(tauri::generate_context!())
        .expect("❌ Ошибка при запуске Poros AI");
}
