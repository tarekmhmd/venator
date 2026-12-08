use std::path::PathBuf;
use std::sync::Arc;

use venator_asr::{MockAsr, WhisperAsr};
use venator_core::config::AsrConfig;
use venator_core::error::Error;
use venator_core::progress::ProgressSink;
use venator_core::traits::{Asr, ChatStore, CourseStore, Llm, Media, ModelManager, Store, Vad};
use venator_core::{Cancel, Result, Transcript};
use venator_llm::{LlamaLlm, MockLlm};
use venator_media::{EarshotVad, MockMedia};
use venator_models::{Manifest, ModelRegistry};
use venator_store::SqliteStore;

use crate::jobs::JobRegistry;

/// Shared application state managed by Tauri.
#[derive(Clone)]
pub struct AppState {
    pub media: Arc<dyn Media>,
    pub vad: Arc<dyn Vad>,
    pub asr: Arc<dyn Asr>,
    pub llm: Arc<dyn Llm>,
    /// True only when `llm` is a real, configured backend. Prevents mock
    /// output from being presented as real inference.
    pub llm_enabled: bool,
    pub store: Arc<dyn Store>,
    pub courses: Arc<dyn CourseStore>,
    pub chats: Arc<dyn ChatStore>,
    pub models: Arc<dyn ModelManager>,
    pub jobs: Arc<JobRegistry>,
}

impl AppState {
    /// Build the in-memory state used by tests.
    pub fn bootstrap() -> Result<Self> {
        Self::bootstrap_with_store(SqliteStore::open_in_memory()?, true)
    }

    /// Build the desktop state with persistent local storage.
    pub fn bootstrap_persistent() -> Result<Self> {
        let path = default_db_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(venator_core::Error::Io)?;
        }
        Self::bootstrap_with_store(SqliteStore::open(&path)?, false)
    }

    fn bootstrap_with_store(store: SqliteStore, use_mocks: bool) -> Result<Self> {
        let models = ModelRegistry::with_noop_loader(Manifest::default())?;
        let media: Arc<dyn Media> = if use_mocks {
            Arc::new(MockMedia::default())
        } else {
            Arc::new(venator_media::FfmpegMedia::new(resolve_ffmpeg()))
        };
        let asr: Arc<dyn Asr> = if use_mocks {
            Arc::new(MockAsr::default())
        } else {
            match resolve_whisper_model() {
                Some(model) => Arc::new(WhisperAsr::new(model)),
                None => Arc::new(UnavailableAsr),
            }
        };
        let (llm, llm_enabled): (Arc<dyn Llm>, bool) = if use_mocks {
            (Arc::new(MockLlm::default()), false)
        } else {
            match resolve_qwen_model() {
                Some(model) => (Arc::new(LlamaLlm::new(model)), true),
                None => (Arc::new(MockLlm::default()), false),
            }
        };
        let store = Arc::new(store);
        let store_dyn: Arc<dyn Store> = store.clone();
        let courses: Arc<dyn CourseStore> = store.clone();
        let chats: Arc<dyn ChatStore> = store;
        Ok(Self {
            media,
            vad: Arc::new(EarshotVad),
            asr,
            llm,
            llm_enabled,
            store: store_dyn,
            courses,
            chats,
            models: Arc::new(models),
            jobs: Arc::new(JobRegistry::default()),
        })
    }

    /// Test helper: state with an LLM backend marked as available.
    #[cfg(test)]
    pub fn bootstrap_with_llm_enabled() -> Result<Self> {
        let mut state = Self::bootstrap()?;
        state.llm_enabled = true;
        Ok(state)
    }
}

fn default_db_path() -> PathBuf {
    if let Ok(dir) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(dir).join("Venator").join("venator.db");
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join(".venator").join("venator.db");
    }
    PathBuf::from("venator.db")
}

fn resolve_ffmpeg() -> PathBuf {
    let candidates = [
        std::env::var_os("VENATOR_FFMPEG").map(PathBuf::from),
        Some(PathBuf::from(
            r"G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\ffmpeg.exe",
        )),
        Some(PathBuf::from(r"C:\Program Files\ffmpeg\bin\ffmpeg.exe")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|c| c.exists())
        .unwrap_or_else(|| PathBuf::from("ffmpeg"))
}
#[derive(Debug, Default)]
struct UnavailableAsr;

impl Asr for UnavailableAsr {
    fn name(&self) -> &str {
        "unavailable-asr"
    }

    fn transcribe(
        &self,
        _audio: &[f32],
        _sample_rate: u32,
        _config: &AsrConfig,
        _progress: &ProgressSink<'_>,
        _cancel: &Cancel,
    ) -> Result<Transcript> {
        Err(Error::asr(
            "No local ASR engine is configured. The Whisper model file exists in Drive cache, \
             but a whisper runtime binary/integration is not bundled in this build. \
             Use the deterministic notes pipeline with a transcript source once an ASR engine is configured, \
             or build with a supported whisper runtime.",
        ))
    }
}
fn resolve_whisper_model() -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("VENATOR_WHISPER_MODEL").map(PathBuf::from),
        Some(PathBuf::from(
            r"G:\My Drive\VENATOR\07_MODEL_CACHE\ggml-large-v3-turbo-q5_0.bin",
        )),
    ];
    candidates.into_iter().flatten().find(|c| c.exists())
}

fn resolve_qwen_model() -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("VENATOR_QWEN_MODEL").map(PathBuf::from),
        Some(PathBuf::from(
            r"G:\My Drive\VENATOR\07_MODEL_CACHE\qwen2.5-1.5b-instruct-q4_0.gguf",
        )),
    ];
    candidates.into_iter().flatten().find(|c| c.exists())
}
