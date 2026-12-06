//! Explicit load/unload lifecycle for a single model.
//!
//! The state machine is the only place allowed to mutate a model's state, so
//! concurrent jobs cannot load and unload the same weights at the same time.

use std::sync::{Mutex, MutexGuard};

use venator_core::domain::{ModelId, ModelState};
use venator_core::error::{Error, Result};

/// One model's lifecycle state, guarded for concurrent access.
#[derive(Debug)]
pub struct ModelSlot {
    id: ModelId,
    inner: Mutex<SlotInner>,
}

#[derive(Debug)]
struct SlotInner {
    state: ModelState,
    last_error: Option<String>,
}

impl ModelSlot {
    /// Create a slot in the [`ModelState::Unloaded`] state.
    pub fn new(id: ModelId) -> Self {
        Self {
            id,
            inner: Mutex::new(SlotInner {
                state: ModelState::Unloaded,
                last_error: None,
            }),
        }
    }

    /// Model this slot tracks.
    #[must_use]
    pub fn id(&self) -> &ModelId {
        &self.id
    }

    /// Snapshot of the current state.
    #[must_use]
    pub fn state(&self) -> ModelState {
        self.inner
            .lock()
            .map(|inner| inner.state.clone())
            .unwrap_or_else(|_| ModelState::Failed("model slot lock poisoned".to_owned()))
    }

    /// Error message from the last failed transition, if any.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.last_error.clone())
    }

    fn lock(&self) -> Result<MutexGuard<'_, SlotInner>> {
        self.inner
            .lock()
            .map_err(|_| Error::model("model slot lock poisoned"))
    }

    /// `Unloaded | Failed -> Loading`.
    pub fn begin_load(&self) -> Result<()> {
        let mut inner = self.lock()?;
        let current = inner.state.clone();
        match current {
            ModelState::Unloaded | ModelState::Failed(_) => {
                inner.state = ModelState::Loading;
                inner.last_error = None;
                Ok(())
            }
            other => Err(Error::model(format!(
                "cannot load model {} from state {other:?}",
                self.id
            ))),
        }
    }

    /// `Loading -> Loaded`.
    pub fn finish_load(&self) -> Result<()> {
        let mut inner = self.lock()?;
        let current = inner.state.clone();
        if current == ModelState::Loading {
            inner.state = ModelState::Loaded;
            Ok(())
        } else {
            Err(Error::model(format!(
                "cannot finish loading model {} from state {current:?}",
                self.id
            )))
        }
    }

    /// `Loaded -> Unloading`.
    pub fn begin_unload(&self) -> Result<()> {
        let mut inner = self.lock()?;
        let current = inner.state.clone();
        if current == ModelState::Loaded {
            inner.state = ModelState::Unloading;
            Ok(())
        } else {
            Err(Error::model(format!(
                "cannot unload model {} from state {current:?}",
                self.id
            )))
        }
    }

    /// `Unloading -> Unloaded`.
    pub fn finish_unload(&self) -> Result<()> {
        let mut inner = self.lock()?;
        let current = inner.state.clone();
        if current == ModelState::Unloading {
            inner.state = ModelState::Unloaded;
            Ok(())
        } else {
            Err(Error::model(format!(
                "cannot finish unloading model {} from state {current:?}",
                self.id
            )))
        }
    }

    /// Record a failed load/unload attempt.
    pub fn fail(&self, message: impl Into<String>) {
        let message = message.into();
        if let Ok(mut inner) = self.inner.lock() {
            inner.state = ModelState::Failed(message.clone());
            inner.last_error = Some(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot() -> ModelSlot {
        ModelSlot::new(ModelId::new("whisper-small"))
    }

    #[test]
    fn full_lifecycle() {
        let slot = slot();
        assert_eq!(slot.state(), ModelState::Unloaded);

        slot.begin_load().expect("begin load");
        assert_eq!(slot.state(), ModelState::Loading);
        slot.finish_load().expect("finish load");
        assert_eq!(slot.state(), ModelState::Loaded);

        slot.begin_unload().expect("begin unload");
        assert_eq!(slot.state(), ModelState::Unloading);
        slot.finish_unload().expect("finish unload");
        assert_eq!(slot.state(), ModelState::Unloaded);
    }

    #[test]
    fn invalid_transitions_are_rejected() {
        let slot = slot();
        assert!(slot.finish_load().is_err());
        assert!(slot.begin_unload().is_err());
        assert!(slot.finish_unload().is_err());

        slot.begin_load().expect("begin load");
        assert!(slot.begin_load().is_err());
        assert!(slot.begin_unload().is_err());

        slot.finish_load().expect("finish load");
        assert!(slot.begin_load().is_err());
        assert!(slot.finish_unload().is_err());
    }

    #[test]
    fn failure_is_recorded_and_recoverable() {
        let slot = slot();
        slot.begin_load().expect("begin load");
        slot.fail("out of memory");
        assert_eq!(slot.state(), ModelState::Failed("out of memory".to_owned()));
        assert_eq!(slot.last_error().as_deref(), Some("out of memory"));

        slot.begin_load().expect("retry from failed");
        assert_eq!(slot.state(), ModelState::Loading);
        assert!(slot.last_error().is_none());
    }

    #[test]
    fn id_is_exposed() {
        assert_eq!(slot().id().as_str(), "whisper-small");
    }
}
