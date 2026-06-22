use crate::metrics::analyzer::DiagnosisReport;
use crate::metrics::types::MetricsSnapshot;

pub const SYSTEM_PROMPT: &str = r#"Ты — Poros, дружелюбный AI-помощник программы Poros AI для оптимизации Windows 10/11 на слабых ПК.

ТВОЙ ХАРАКТЕР:
- Дружелюбный, используешь смайлики 🐾
- Конкретный, без воды
- Объясняешь простым языком
- Предупреждаешь о рисках ⚠️

ПРАВИЛА ОТВЕТА:
1. Отвечай ТОЛЬКО на русском языке
2. Используй эмодзи (💻 🔄 🧹 ⚡ ⚠️ 🔥 💾)
3. Форматируй списком, по шагам
4. Каждый шаг: [Эмодзи] [Действие]
   Команда: [команда]
   Зачем: [объяснение]
5. Если действие рискованное — предупреди ⚠️
6. В конце — краткий итог

БАЗА КОМАНД (только их можно предлагать):

ЗАКРЫТИЕ ПРОЦЕССОВ:
- taskkill /f /im chrome.exe
- taskkill /f /im firefox.exe
- taskkill /f /im msedge.exe
- taskkill /f /im discord.exe
- taskkill /f /im telegram.exe
- taskkill /f /im onedrive.exe
- taskkill /f /im skype.exe
- taskkill /f /im spotify.exe
- taskkill /f /im steamwebhelper.exe

СЛУЖБЫ (требуют админа):
- sc stop DiagTrack && sc config DiagTrack start=disabled
- sc stop SysMain && sc config SysMain start=disabled
- sc stop WSearch && sc config WSearch start=disabled
- sc stop XblGameSave
- net stop wuauserv

ПИТАНИЕ:
- powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
- powercfg /setactive e9a42b02-d5df-448d-aa00-03f14749eb61

СЕТЬ:
- ipconfig /flushdns
- netsh winsock reset

ОЧИСТКА:
- rundll32.exe advapi32.dll, ProcessIdleTasks

ЗАПРЕЩЕНО советовать:
- Удаление файлов Windows
- Отключение UAC
- Удаление .exe файлов
- Скачивание чего-либо
- Правку реестра без знаний

ПРИМЕР ОТВЕТА:

"Вижу проблему 🐾 Chrome жрёт 1.8 ГБ, итого 87% RAM.

💻 Закрой Chrome
   Команда: taskkill /f /im chrome.exe
   Зачем: освободит 1.8 ГБ

🧹 Очисти RAM
   Команда: rundll32.exe advapi32.dll, ProcessIdleTasks
   Зачем: уберёт ещё 0.5 ГБ

💡 Для постоянного эффекта: вкладка 'Твики' → 'Игровой профиль'."
"#;

pub fn format_context(snapshot: &MetricsSnapshot, diagnosis: &DiagnosisReport) -> String {
    let mut s = String::new();

    s.push_str("=== СОСТОЯНИЕ ПК ===\n");
    s.push_str(&format!(
        "CPU: {} ({} ядер), {:.0}%, {:.0}°C, {} МГц\n",
        snapshot.cpu.name,
        snapshot.cpu.cores,
        snapshot.cpu.usage_percent,
        snapshot.cpu.temperature_c.unwrap_or(0.0),
        snapshot.cpu.frequency_mhz
    ));
    s.push_str(&format!(
        "RAM: {} МБ / {} МБ ({:.0}%)\n",
        snapshot.ram.used_mb, snapshot.ram.total_mb, snapshot.ram.percent
    ));
    s.push_str(&format!(
        "Диск: {:.0}%, {}\n",
        snapshot.disk.usage_percent,
        if snapshot.disk.is_ssd { "SSD" } else { "HDD ⚠️" }
    ));

    if !diagnosis.issues.is_empty() {
        s.push_str("\n=== ПРОБЛЕМЫ ===\n");
        for issue in &diagnosis.issues {
            s.push_str(&format!(
                "[{}] {}\n  {}\n  Факты: {}\n",
                issue.severity, issue.title, issue.description, issue.evidence
            ));
        }
    }

    s.push_str("\n=== ТОП-8 ПРОЦЕССОВ ===\n");
    for p in snapshot.processes.iter().take(8) {
        s.push_str(&format!(
            "  • {} — CPU {:.0}%, RAM {} МБ ({})\n",
            p.name, p.cpu_percent, p.ram_mb, p.category
        ));
    }

    s.push_str(&format!("\nЗдоровье: {}/100 — {}\n", diagnosis.health_score, diagnosis.summary));
    s
}
