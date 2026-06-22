use super::types::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DiagnosisReport {
    pub issues: Vec<Issue>,
    pub bottlenecks: Vec<String>,
    pub health_score: u8,
    pub summary: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Issue {
    pub severity: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub actions: Vec<SuggestedAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SuggestedAction {
    pub action_type: String,
    pub target: String,
    pub description: String,
    pub expected_improvement: String,
    pub reversible: bool,
}

pub fn classify_process(name: &str) -> String {
    let n = name.to_lowercase();
    if n.contains("chrome") || n.contains("firefox") || n.contains("msedge") || n.contains("brave") { "Браузер".into() }
    else if n.contains("discord") || n.contains("telegram") || n.contains("skype") { "Мессенджер".into() }
    else if n.contains("steam") || n.contains("epic") { "Игровая платформа".into() }
    else if n.contains("spotify") { "Музыка".into() }
    else if n.contains("onedrive") || n.contains("dropbox") { "Облако".into() }
    else { "Приложение".into() }
}

pub struct Analyzer;

impl Analyzer {
    pub fn analyze(snapshot: &MetricsSnapshot) -> DiagnosisReport {
        let mut issues = vec![];
        let mut bottlenecks = vec![];
        let mut health: i32 = 100;

        if snapshot.cpu.throttling {
            health -= 20;
            issues.push(Issue {
                severity: "high".into(), category: "cpu_throttling".into(),
                title: "🔥 CPU троттлит".into(),
                description: "Процессор снижает частоту из-за перегрева.".into(),
                evidence: format!("Частота: {} МГц / Макс: {} МГц", snapshot.cpu.frequency_mhz, snapshot.cpu.max_frequency_mhz),
                actions: vec![],
            });
            bottlenecks.push("CPU (троттлинг)".into());
        }

        if snapshot.ram.percent > 90.0 {
            health -= 25;
            issues.push(Issue {
                severity: "high".into(), category: "ram_pressure".into(),
                title: "💾 RAM переполнена".into(),
                description: "Windows сбрасывает данные в подкачку, вызывая фризы.".into(),
                evidence: format!("{:.0}% использовано", snapshot.ram.percent),
                actions: vec![],
            });
            bottlenecks.push("RAM".into());
        } else if snapshot.ram.percent > 75.0 {
            health -= 10;
            issues.push(Issue {
                severity: "medium".into(), category: "ram_warning".into(),
                title: "💾 Высокое использование RAM".into(),
                description: "Стоит закрыть лишние программы.".into(),
                evidence: format!("{:.0}% использовано", snapshot.ram.percent),
                actions: vec![],
            });
        }

        if !snapshot.disk.is_ssd && snapshot.ram.percent > 70.0 {
            health -= 15;
            issues.push(Issue {
                severity: "medium".into(), category: "hdd_bottleneck".into(),
                title: "💿 HDD + много RAM = фризы".into(),
                description: "На HDD при нехватке RAM будут фризы. Решение: добавить RAM или поставить SSD.".into(),
                evidence: "Диск: HDD".into(),
                actions: vec![],
            });
        }

        let summary = match health {
            90..=100 => "✅ Система в отличном состоянии",
            70..=89 => "⚠️ Есть небольшие проблемы",
            50..=69 => "🟠 Заметные проблемы",
            30..=49 => "🔴 Серьёзные проблемы",
            _ => "💀 Критическое состояние",
        }.to_string();

        DiagnosisReport {
            issues, bottlenecks,
            health_score: health.max(0) as u8,
            summary,
        }
    }
}
