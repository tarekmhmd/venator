use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::OnceLock;

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::sampling::LlamaSampler;
use venator_core::config::LlmConfig;
use venator_core::error::{Error, Result};
use venator_core::progress::{ProgressEvent, ProgressSink, Stage};
use venator_core::traits::Llm;
use venator_core::Cancel;

struct LoadedModel {
    backend: &'static LlamaBackend,
    model: LlamaModel,
}

static LOADED: OnceLock<std::sync::Mutex<Option<LoadedModel>>> = OnceLock::new();
static LOAD_LOCK: OnceLock<std::sync::Mutex<()>> = OnceLock::new();

/// Real local llama.cpp-backed LLM (CPU-first).
pub struct LlamaLlm {
    model_path: PathBuf,
    n_ctx: u32,
    n_gpu_layers: u32,
    threads: i32,
}

impl std::fmt::Debug for LlamaLlm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaLlm")
            .field("model_path", &self.model_path)
            .field("n_ctx", &self.n_ctx)
            .field("n_gpu_layers", &self.n_gpu_layers)
            .finish()
    }
}

impl LlamaLlm {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get() as i32)
            .unwrap_or(4);
        Self {
            model_path: model_path.into(),
            n_ctx: 2048,
            n_gpu_layers: 0, // CPU-first mandatory baseline
            threads: threads.clamp(1, 8),
        }
    }

    pub fn with_n_ctx(mut self, n_ctx: u32) -> Self {
        self.n_ctx = n_ctx.max(256);
        self
    }
    pub fn with_n_gpu_layers(mut self, n: u32) -> Self {
        self.n_gpu_layers = n;
        self
    }
    pub fn model_path(&self) -> &std::path::Path {
        &self.model_path
    }

    fn ensure_loaded(&self) -> Result<()> {
        let lock = LOAD_LOCK.get_or_init(|| std::sync::Mutex::new(()));
        let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
        let cell = LOADED.get_or_init(|| std::sync::Mutex::new(None));
        let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_some() {
            return Ok(());
        }
        if !self.model_path.exists() {
            return Err(Error::llm(format!(
                "LLM model not found: {}",
                self.model_path.display()
            )));
        }
        let backend =
            Box::leak(Box::new(LlamaBackend::init().map_err(|e| {
                Error::llm(format!("llama backend init failed: {e}"))
            })?));
        let params = LlamaModelParams::default().with_n_gpu_layers(self.n_gpu_layers);
        let model = LlamaModel::load_from_file(backend, &self.model_path, &params)
            .map_err(|e| Error::llm(format!("failed to load GGUF model: {e}")))?;
        *guard = Some(LoadedModel { backend, model });
        Ok(())
    }

    fn build_prompt(user_prompt: &str) -> String {
        format!(
            "<|im_start|>system\nYou are VENATOR, a local-first learning assistant. Be clear, factual, and helpful. When you do not know, say so.<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",
            user_prompt.trim()
        )
    }
}

impl Llm for LlamaLlm {
    fn name(&self) -> &str {
        "llama.cpp"
    }

    fn complete(
        &self,
        prompt: &str,
        config: &LlmConfig,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
        on_token: &mut dyn FnMut(&str),
    ) -> Result<String> {
        cancel.check()?;
        progress(ProgressEvent::Stage { stage: Stage::Llm });
        progress(ProgressEvent::Progress {
            stage: Stage::Llm,
            done: 0,
            total: Some(1),
        });

        self.ensure_loaded()?;
        let cell = LOADED.get().ok_or_else(|| Error::llm("model not loaded"))?;
        let guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        let loaded = guard
            .as_ref()
            .ok_or_else(|| Error::llm("model not loaded"))?;
        let model = &loaded.model;
        let backend = loaded.backend;

        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(self.n_ctx))
            .with_n_threads(self.threads)
            .with_n_threads_batch(self.threads);
        let mut ctx = model
            .new_context(backend, ctx_params)
            .map_err(|e| Error::llm(format!("failed to create llama context: {e}")))?;

        let full_prompt = if prompt.contains("<|im_start|>") {
            prompt.to_string()
        } else {
            Self::build_prompt(prompt)
        };
        let tokens = model.vocab().tokenize(full_prompt.as_bytes(), true, true);
        let max_tokens = config.max_tokens.min(1024) as i32;
        let mut batch = LlamaBatch::new(512, 1);
        let last_index = tokens.len() as i32 - 1;
        for (i, token) in (0_i32..).zip(tokens) {
            let is_last = i == last_index;
            batch
                .add(token, i, &[0], is_last)
                .map_err(|e| Error::llm(format!("batch add failed: {e}")))?;
        }
        ctx.decode(&mut batch)
            .map_err(|e| Error::llm(format!("prompt decode failed: {e}")))?;
        let mut n_cur = batch.n_tokens();
        let mut n_generated = 0i32;
        let mut out = String::new();
        let mut sampler = LlamaSampler::greedy();

        while n_generated < max_tokens {
            cancel.check()?;
            let token = sampler.sample(&ctx, batch.n_tokens() - 1);
            sampler.accept(token);
            if model.vocab().is_eog(token) {
                break;
            }
            let bytes = model.vocab().token_to_piece(token, true, None);
            let piece = String::from_utf8_lossy(&bytes).to_string();
            if !piece.is_empty() {
                out.push_str(&piece);
                on_token(&piece);
            }
            batch.clear();
            batch
                .add(token, n_cur, &[0], true)
                .map_err(|e| Error::llm(format!("batch add failed: {e}")))?;
            n_cur += 1;
            n_generated += 1;
            ctx.decode(&mut batch)
                .map_err(|e| Error::llm(format!("decode failed: {e}")))?;
        }

        progress(ProgressEvent::Progress {
            stage: Stage::Llm,
            done: 1,
            total: Some(1),
        });
        Ok(out.trim().to_string())
    }
}
