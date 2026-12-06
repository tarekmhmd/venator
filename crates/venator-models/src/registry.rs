//! Registry that binds a manifest to model slots and a loader backend.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use venator_core::domain::{ModelId, ModelState};
use venator_core::error::{Error, Result};
use venator_core::traits::ModelManager;

use crate::manifest::{Manifest, ModelEntry};
use crate::slot::ModelSlot;

/// Backend that actually maps/unmaps weights.
///
/// The real implementation will hand off to whisper.cpp/llama.cpp; tests use
/// [`NoopLoader`].
pub trait ModelLoader: Send + Sync {
    /// Load the weights described by `entry`.
    fn load(&self, entry: &ModelEntry) -> Result<()>;

    /// Release the weights described by `entry`.
    fn unload(&self, entry: &ModelEntry) -> Result<()>;
}

/// Loader that does nothing; useful until native engines are wired.
#[derive(Debug, Default)]
pub struct NoopLoader;

impl ModelLoader for NoopLoader {
    fn load(&self, _entry: &ModelEntry) -> Result<()> {
        Ok(())
    }

    fn unload(&self, _entry: &ModelEntry) -> Result<()> {
        Ok(())
    }
}

/// Manifest-backed [`ModelManager`] with per-model lifecycle slots.
pub struct ModelRegistry {
    manifest: Manifest,
    slots: RwLock<HashMap<String, Arc<ModelSlot>>>,
    loader: Arc<dyn ModelLoader>,
}

impl ModelRegistry {
    /// Build a registry, validating the manifest first.
    pub fn new(manifest: Manifest, loader: Arc<dyn ModelLoader>) -> Result<Self> {
        manifest.validate()?;
        let slots = manifest
            .models
            .iter()
            .map(|entry| {
                (
                    entry.id.0.clone(),
                    Arc::new(ModelSlot::new(entry.id.clone())),
                )
            })
            .collect();
        Ok(Self {
            manifest,
            slots: RwLock::new(slots),
            loader,
        })
    }

    /// Build a registry whose loader does nothing.
    pub fn with_noop_loader(manifest: Manifest) -> Result<Self> {
        Self::new(manifest, Arc::new(NoopLoader))
    }

    /// The manifest this registry was built from.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Lifecycle slot for one model, if it exists.
    #[must_use]
    pub fn slot(&self, id: &ModelId) -> Option<Arc<ModelSlot>> {
        self.slots
            .read()
            .ok()
            .and_then(|slots| slots.get(id.as_str()).cloned())
    }

    fn entry_and_slot(&self, id: &ModelId) -> Result<(ModelEntry, Arc<ModelSlot>)> {
        let entry = self
            .manifest
            .get(id)
            .cloned()
            .ok_or_else(|| Error::model(format!("unknown model: {id}")))?;
        let slot = self
            .slot(id)
            .ok_or_else(|| Error::model(format!("model has no lifecycle slot: {id}")))?;
        Ok((entry, slot))
    }
}

impl ModelManager for ModelRegistry {
    fn load(&self, id: &ModelId) -> Result<()> {
        let (entry, slot) = self.entry_and_slot(id)?;
        if slot.state() == ModelState::Loaded {
            return Ok(());
        }

        slot.begin_load()?;
        match self.loader.load(&entry) {
            Ok(()) => slot.finish_load(),
            Err(error) => {
                slot.fail(error.to_string());
                Err(error)
            }
        }
    }

    fn unload(&self, id: &ModelId) -> Result<()> {
        let (entry, slot) = self.entry_and_slot(id)?;
        slot.begin_unload()?;
        match self.loader.unload(&entry) {
            Ok(()) => slot.finish_unload(),
            Err(error) => {
                slot.fail(error.to_string());
                Err(error)
            }
        }
    }

    fn state(&self, id: &ModelId) -> Result<ModelState> {
        Ok(self.entry_and_slot(id)?.1.state())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{ModelKind, MANIFEST_SCHEMA_VERSION};
    use std::path::PathBuf;

    fn entry(id: &str) -> ModelEntry {
        ModelEntry {
            id: ModelId::new(id),
            name: id.to_owned(),
            kind: ModelKind::Llm,
            file: PathBuf::from(format!("{id}.gguf")),
            sha256: "a".repeat(64),
            size_bytes: 1,
            quantization: None,
            source_url: None,
            license: None,
        }
    }

    fn manifest() -> Manifest {
        Manifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            models: vec![entry("qwen-small")],
        }
    }

    fn id() -> ModelId {
        ModelId::new("qwen-small")
    }

    #[test]
    fn tracks_lifecycle_and_is_idempotent_when_loaded() {
        let registry = ModelRegistry::with_noop_loader(manifest()).expect("registry");
        assert_eq!(registry.state(&id()).expect("state"), ModelState::Unloaded);

        registry.load(&id()).expect("load");
        assert_eq!(registry.state(&id()).expect("state"), ModelState::Loaded);
        registry.load(&id()).expect("second load is a no-op");

        registry.unload(&id()).expect("unload");
        assert_eq!(registry.state(&id()).expect("state"), ModelState::Unloaded);
    }

    #[test]
    fn unknown_model_is_an_error() {
        let registry = ModelRegistry::with_noop_loader(manifest()).expect("registry");
        let unknown = ModelId::new("nope");
        assert!(registry.load(&unknown).is_err());
        assert!(registry.state(&unknown).is_err());
        assert!(registry.slot(&unknown).is_none());
    }

    #[test]
    fn loader_failure_marks_slot_failed() {
        struct FailingLoader;
        impl ModelLoader for FailingLoader {
            fn load(&self, _entry: &ModelEntry) -> Result<()> {
                Err(Error::model("out of VRAM"))
            }
            fn unload(&self, _entry: &ModelEntry) -> Result<()> {
                Ok(())
            }
        }

        let registry = ModelRegistry::new(manifest(), Arc::new(FailingLoader)).expect("registry");
        let err = registry.load(&id()).expect_err("must fail");
        assert!(err.to_string().contains("out of VRAM"));
        assert!(matches!(
            registry.state(&id()).expect("state"),
            ModelState::Failed(_)
        ));
    }

    #[test]
    fn invalid_manifest_is_rejected_at_construction() {
        let mut bad = manifest();
        bad.models.push(entry("qwen-small"));
        assert!(ModelRegistry::with_noop_loader(bad).is_err());
    }
}
