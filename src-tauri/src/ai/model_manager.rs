use anyhow::Result;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub filename: String,
    pub url: String,
    pub size_mb: u64,
    pub sha256: String,
    pub min_ram_gb: u32,
    pub recommended_for: String,
}

pub struct ModelManager {
    models_dir: PathBuf,
}

impl ModelManager {
    pub fn new() -> Self {
        let appdata = std::env::var("APPDATA")
            .or_else(|_| std::env::var("USERPROFILE").map(|p| format!("{}\\.config", p)))
            .unwrap_or_else(|_| ".".to_string());
        let models_dir = PathBuf::from(appdata)
            .join("PorosAI")
            .join("models");
        std::fs::create_dir_all(&models_dir).ok();
        Self { models_dir }
    }

    /// Список доступных моделей для скачивания
    pub fn catalog() -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "qwen2.5-1.5b".into(),
                name: "Qwen 2.5 (1.5B) — Быстрая".into(),
                description: "Лёгкая модель, быстрые ответы. Идеальна для слабых ПК.".into(),
                filename: "qwen2.5-1.5b-instruct-q4_k_m.gguf".into(),
                url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf".into(),
                size_mb: 1100,
                sha256: "".into(), // можно добавить для проверки
                min_ram_gb: 2,
                recommended_for: "Слабые ПК, 2-4 ГБ RAM".into(),
            },
            ModelInfo {
                id: "phi-3-mini".into(),
                name: "Phi-3 Mini (3.8B) — Умная".into(),
                description: "Баланс скорости и качества. Microsoft Phi-3.".into(),
                filename: "Phi-3-mini-4k-instruct-q4.gguf".into(),
                url: "https://huggingface.co/microsoft/Phi-3-mini-4k-instruct-gguf/resolve/main/Phi-3-mini-4k-instruct-q4.gguf".into(),
                size_mb: 2300,
                sha256: "".into(),
                min_ram_gb: 4,
                recommended_for: "Средние ПК, 4-8 ГБ RAM".into(),
            },
            ModelInfo {
                id: "llama-3.2-3b".into(),
                name: "Llama 3.2 (3B) — Универсальная".into(),
                description: "Meta Llama 3.2, хорошее качество ответов.".into(),
                filename: "Llama-3.2-3B-Instruct-Q4_K_M.gguf".into(),
                url: "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct-Q4_K_M.gguf".into(),
                size_mb: 2000,
                sha256: "".into(),
                min_ram_gb: 4,
                recommended_for: "Средние ПК, 4+ ГБ RAM".into(),
            },
        ]
    }

    /// Путь к скачанной модели
    pub fn get_path(&self, model_id: &str) -> Option<PathBuf> {
        let info = Self::catalog().into_iter().find(|m| m.id == model_id)?;
        let path = self.models_dir.join(&info.filename);
        if path.exists() { Some(path) } else { None }
    }

    /// Скачать модель с прогрессом
    pub async fn download<F>(
        &self,
        model_id: &str,
        mut on_progress: F,
    ) -> Result<PathBuf>
    where
        F: FnMut(u64, u64) + Send + 'static,
    {
        let info = Self::catalog()
            .into_iter()
            .find(|m| m.id == model_id)
            .ok_or_else(|| anyhow::anyhow!("Модель не найдена: {}", model_id))?;

        let target = self.models_dir.join(&info.filename);
        if target.exists() {
            log::info!("✅ Модель уже скачана: {:?}", target);
            return Ok(target);
        }

        log::info!("📥 Скачиваю {} ({} МБ)...", info.name, info.size_mb);

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(1800))
            .build()?;

        let response = client.get(&info.url).send().await?;
        let total = response.content_length().unwrap_or(info.size_mb * 1024 * 1024);

        let mut stream = response.bytes_stream();
        let mut file = tokio::fs::File::create(&target).await?;
        let mut downloaded: u64 = 0;

        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
            on_progress(downloaded, total);
        }

        file.flush().await?;
        log::info!("✅ Модель скачана: {:?}", target);
        Ok(target)
    }

    /// Список скачанных моделей
    pub fn list_downloaded(&self) -> Vec<ModelInfo> {
        Self::catalog()
            .into_iter()
            .filter(|m| self.models_dir.join(&m.filename).exists())
            .collect()
    }

    /// Найти любую скачанную модель (для автозагрузки)
    pub fn find_any_downloaded(&self) -> Result<Option<PathBuf>> {
        for info in Self::catalog() {
            let path = self.models_dir.join(&info.filename);
            if path.exists() {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    /// Удалить модель
    pub fn delete(&self, model_id: &str) -> Result<()> {
        if let Some(path) = self.get_path(model_id) {
            std::fs::remove_file(path)?;
            log::info!("🗑️ Модель удалена: {}", model_id);
        }
        Ok(())
    }

    /// Сколько места занимают модели
    pub fn total_size_mb(&self) -> u64 {
        let mut total = 0u64;
        if let Ok(entries) = std::fs::read_dir(&self.models_dir) {
            for entry in entries.flatten() {
                if let Ok(meta) = entry.metadata() {
                    total += meta.len() / 1024 / 1024;
                }
            }
        }
        total
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }
}
