//! Application state shared by Tauri commands and background jobs.
//!
//! Engines are trait objects, so native adapters can replace the mocks without
//! touching the commands.

use std::sync::Arc;

use venator_asr::MockAsr;
use venator_core::traits::{Asr, Llm, Media, ModelManager, Store, Vad};
use venator_core::Result;
use venator_llm::MockLlm;
use venator_media::{MockMedia, MockVad};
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
    pub store: Arc<dyn Store>,
    pub models: Arc<dyn ModelManager>,
    pub jobs: Arc<JobRegistry>,
}

impl AppState {
    /// Build the state used by the desktop shell.
    ///
    /// Every engine is currently a mock; swapping in a native adapter is a
    /// one-line change per field.
    pub fn bootstrap() -> Result<Self> {
        let models = ModelRegistry::with_noop_loader(Manifest::default())?;
        Ok(Self {
            media: Arc::new(MockMedia::default()),
            vad: Arc::new(MockVad::default()),
            asr: Arc::new(MockAsr::default()),
            llm: Arc::new(MockLlm::default()),
            store: Arc::new(SqliteStore::open_in_memory()?),
            models: Arc::new(models),
            jobs: Arc::new(JobRegistry::default()),
        })
    }
}
