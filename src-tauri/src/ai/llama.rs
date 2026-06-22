use crate::metrics::analyzer::DiagnosisReport;
use crate::metrics::types::MetricsSnapshot;
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::token::data_array::LlamaTokenDataArray;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;
use parking_lot::Mutex;

pub struct EmbeddedAI {
    backend: Option<Arc<LlamaBackend>>,
    model: Option<Arc<LlamaModel>>,
    current_model_name: String,
    loaded_path: String,
}

impl EmbeddedAI {
    pub fn new() -> Self {
        Self {
            backend: None,
            model: None,
            current_model_name: String::new(),
            loaded_path: String::new(),
        }
    }

    /// Загрузить модель из файла
    pub fn load(&mut self, model_path: &Path) -> Result<(), String> {
        log::info!("🔄 Загружаю AI модель: {:?}", model_path);
        
        let backend = LlamaBackend::init()
            .map_err(|e| format!("Backend init: {}", e))?;
        let backend = Arc::new(backend);

        let model_params = LlamaModelParams::default()
            .with_n_gpu_layers(0); // CPU only (для совместимости со слабыми ПК)
        
        let model = LlamaModel::load_from_file(&backend, model_path, &model_params)
            .map_err(|e| format!("Model load: {}", e))?;
        let model = Arc::new(model);

        self.backend = Some(backend);
        self.model = Some(model);
        self.loaded_path = model_path.to_string_lossy().to_string();
        self.current_model_name = model_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        log::info!("✅ AI модель загружена: {}", self.current_model_name);
        Ok(())
    }

    pub fn is_loaded(&self) -> bool {
        self.model.is_some()
    }

    pub fn current_model(&self) -> &str {
        &self.current_model_name
    }

    pub fn loaded_path(&self) -> &str {
        &self.loaded_path
    }

    /// Задать вопрос AI
    pub fn ask(
        &self,
        question: &str,
        snapshot: &MetricsSnapshot,
        diagnosis: &DiagnosisReport,
    ) -> Result<String, String> {
        let model = self.model.as_ref().ok_or("Модель не загружена")?;
        let backend = self.backend.as_ref().ok_or("Backend не инициализирован")?;

        let system_prompt = super::prompts::SYSTEM_PROMPT;
        let context_str = super::prompts::format_context(snapshot, diagnosis);
        let full_prompt = format!(
            "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\nКонтекст ПК:\n{}\n\nВопрос: {}<|im_end|>\n<|im_start|>assistant\n",
            system_prompt, context_str, question
        );

        // Создаём контекст для каждого запроса
        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(4096).unwrap())
            .with_n_threads(num_cpus::get() as i32);

        let mut ctx = model.new_context(backend, ctx_params)
            .map_err(|e| format!("Context: {}", e))?;

        // Токенизация
        let tokens = model.str_to_token(&full_prompt, llama_cpp_2::model::AddBos::Always)
            .map_err(|e| format!("Tokenize: {}", e))?;

        // Генерация
        let mut sampler = LlamaSampler::chain_simple([
            LlamaSampler::temp(0.4),
            LlamaSampler::top_k(40),
            LlamaSampler::top_p(0.9),
        ])
        .map_err(|e| format!("Sampler: {}", e))?;

        let max_tokens = 800;
        let mut response = String::new();
        let mut batch = ctx.get_batch();
        let mut n_cur = 0;

        // Обрабатываем промпт
        for &token in &tokens {
            batch.add(token, n_cur, &[0]).map_err(|e| e.to_string())?;
            n_cur += 1;
        }
        ctx.decode(&mut batch).map_err(|e| e.to_string())?;

        // Генерируем ответ
        for _ in 0..max_tokens {
            let token = sampler.sample(&ctx, batch.tokens().iter().copied().collect::<Vec<_>>().as_slice());
            sampler.accept(token);

            if token == model.token_eos() {
                break;
            }

            // Декодируем токен
            let token_str = model.token_to_str(token, llama_cpp_2::model::Special::Tokenize)
                .map_err(|e| e.to_string())?;
            response.push_str(&token_str);

            // Подготовка следующей итерации
            batch.clear();
            batch.add(token, n_cur, &[0]).map_err(|e| e.to_string())?;
            n_cur += 1;
            ctx.decode(&mut batch).map_err(|e| e.to_string())?;
        }

        if response.is_empty() {
            return Err("AI не смог сгенерировать ответ".to_string());
        }

        Ok(response)
    }
}

impl Default for EmbeddedAI {
    fn default() -> Self {
        Self::new()
    }
}
