use std::process::Command;
use tauri::State;
use crate::AppState;

const ALLOWED_TO_KILL: &[&str] = &[
    "chrome.exe", "firefox.exe", "msedge.exe", "brave.exe", "opera.exe",
    "discord.exe", "telegram.exe", "skype.exe", "whatsapp.exe",
    "onedrive.exe", "dropbox.exe", "spotify.exe",
    "steamwebhelper.exe", "epicgameslauncher.exe",
    "ccleaner.exe", "utorrent.exe",
];

const ALLOWED_CMD_PREFIXES: &[&str] = &[
    "powercfg", "sc ", "net ", "ipconfig", "netsh", "bcdedit",
    "tasklist", "wmic", "systeminfo", "dxdiag", "taskkill",
    "rundll32", "cleanmgr", "defrag", "sfc",
];

#[tauri::command]
pub fn kill_process(name: String) -> Result<String, String> {
    let name_lower = name.to_lowercase();
    if !ALLOWED_TO_KILL.iter().any(|n| *n == name_lower) {
        return Err(format!("❌ Запрещено убивать {}", name));
    }
    let out = Command::new("taskkill").args(&["/F", "/IM", &name]).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(format!("✅ {}", String::from_utf8_lossy(&out.stdout).trim()))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[tauri::command]
pub async fn execute_command(command: String) -> Result<String, String> {
    let cmd_lower = command.to_lowercase();
    if !ALLOWED_CMD_PREFIXES.iter().any(|p| cmd_lower.starts_with(p)) {
        return Err("❌ Команда не в whitelist".to_string());
    }
    let out = Command::new("cmd").args(&["/C", &command]).output().map_err(|e| e.to_string())?;
    Ok(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    Command::new("explorer").arg(&path).spawn().map_err(|e| e.to_string())?;
    Ok(())
}
