use super::collector::MetricsCollector;
use std::sync::Arc;
use std::time::Duration;
use std::collections::HashMap;
use tauri::AppHandle;
use tauri::api::notification::Notification;

pub async fn start_monitoring(collector: Arc<MetricsCollector>, _app: AppHandle) {
    log::info!("🐾 Poros начал мониторинг системы");
    let mut last_alert: HashMap<String, i64> = HashMap::new();

    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let snapshot = collector.snapshot();
        let now = chrono::Utc::now().timestamp();

        if snapshot.ram.percent > 95.0 {
            let key = "ram_full";
            let should = last_alert.get(key).map_or(true, |t| now - t > 60);
            if should {
                let _ = Notification::new("com.porosai.app")
                    .title("💾 RAM переполнена")
                    .body(&format!("{:.0}% использовано", snapshot.ram.percent))
                    .show();
                last_alert.insert(key.to_string(), now);
            }
        }

        if snapshot.cpu.throttling {
            let key = "throttling";
            let should = last_alert.get(key).map_or(true, |t| now - t > 180);
            if should {
                let _ = Notification::new("com.porosai.app")
                    .title("⚠️ CPU троттлит")
                    .body("Процессор снижает частоту. Проверьте охлаждение.")
                    .show();
                last_alert.insert(key.to_string(), now);
            }
        }
    }
}
