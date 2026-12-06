//! Placeholder for the llama.cpp backed [`Llm`] implementation.
//!
//! Adding `llama-cpp` requires cmake, MSVC and (optionally) CUDA, so the
//! dependency is intentionally absent from this scaffold.

use std::path::{Path, PathBuf};

use venator_core::config::LlmConfig;
use venator_core::error::{Error, Result};
use venator_core::progress::ProgressSink;
use venator_core::traits::Llm;
use venator_core::Cancel;

/// llama.cpp adapter over a quantised GGUF model.
#[derive(Debug, Clone)]
pub struct LlamaLlm {
    model_path: PathBuf,
    context_tokens: u32,
}

impl LlamaLlm {
    /// Create an adapter for a GGUF model file.
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            context_tokens: 4_096,
        }
    }

    /// Override the context window size.
    #[must_use]
    pub fn with_context_tokens(mut self, context_tokens: u32) -> Self {
        self.context_tokens = context_tokens.max(1);
        self
    }

    /// Configured model file.
    #[must_use]
    pub fn model_path(&self) -> &Path {
        &self.model_path
    }

    /// Configured context window.
    #[must_use]
    pub fn context_tokens(&self) -> u32 {
        self.context_tokens
    }
}

impl Llm for LlamaLlm {
    fn name(&self) -> &str {
        "llama-cpp"
    }

    fn complete(
        &self,
        prompt: &str,
        _config: &LlmConfig,
        _progress: &ProgressSink<'_>,
        cancel: &Cancel,
        _on_token: &mut dyn FnMut(&str),
    ) -> Result<String> {
        cancel.check()?;
        if prompt.trim().is_empty() {
            return Err(Error::llm("prompt is empty"));
        }
        Err(Error::llm(format!(
            "llama.cpp engine not wired yet (model: {}, ctx: {})",
            self.model_path.display(),
            self.context_tokens
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use venator_core::progress::noop_progress;

    fn engine() -> LlamaLlm {
        LlamaLlm::new("models/qwen2.5-1.5b-instruct-q4_k_m.gguf")
    }

    #[test]
    fn metadata_is_exposed() {
        let engine = engine().with_context_tokens(0);
        assert_eq!(engine.name(), "llama-cpp");
        assert_eq!(engine.context_tokens(), 1);
        assert!(engine
            .model_path()
            .ends_with("qwen2.5-1.5b-instruct-q4_k_m.gguf"));
    }

    #[test]
    fn stub_reports_missing_backend() {
        let err = engine()
            .complete(
                "Summarise this",
                &LlmConfig::default(),
                &noop_progress,
                &Cancel::new(),
                &mut |_| {},
            )
            .expect_err("stub must fail");
        assert!(err.to_string().contains("not wired yet"));
    }

    #[test]
    fn rejects_empty_prompt() {
        let err = engine()
            .complete(
                "   ",
                &LlmConfig::default(),
                &noop_progress,
                &Cancel::new(),
                &mut |_| {},
            )
            .expect_err("must fail");
        assert!(matches!(err, Error::Llm(_)));
    }

    #[test]
    fn honours_cancellation() {
        let cancel = Cancel::new();
        cancel.cancel();
        let err = engine()
            .complete(
                "hi",
                &LlmConfig::default(),
                &noop_progress,
                &cancel,
                &mut |_| {},
            )
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }
}
