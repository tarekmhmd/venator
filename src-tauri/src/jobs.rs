//! Registry of running jobs so the UI can cancel them.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use venator_core::Cancel;

static NEXT_JOB_ID: AtomicU64 = AtomicU64::new(1);

/// Tracks running jobs by id.
#[derive(Debug, Default)]
pub struct JobRegistry {
    jobs: Mutex<HashMap<String, Cancel>>,
}

impl JobRegistry {
    /// Register a job and return its id plus cancellation token.
    pub fn create(&self) -> (String, Cancel) {
        let id = format!("job-{}", NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed));
        let cancel = Cancel::new();
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(id.clone(), cancel.clone());
        }
        (id, cancel)
    }

    /// Cancel a running job; false when the id is unknown or already finished.
    pub fn cancel(&self, id: &str) -> bool {
        match self.jobs.lock() {
            Ok(jobs) => match jobs.get(id) {
                Some(cancel) => {
                    cancel.cancel();
                    true
                }
                None => false,
            },
            Err(_) => false,
        }
    }

    /// Remove a finished job from the registry.
    pub fn finish(&self, id: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.remove(id);
        }
    }

    /// Number of jobs currently tracked.
    #[must_use]
    pub fn active(&self) -> usize {
        self.jobs.lock().map(|jobs| jobs.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_cancellable() {
        let registry = JobRegistry::default();
        let (first_id, first) = registry.create();
        let (second_id, second) = registry.create();

        assert_ne!(first_id, second_id);
        assert_eq!(registry.active(), 2);
        assert!(registry.cancel(&first_id));
        assert!(first.is_cancelled());
        assert!(!second.is_cancelled());
        assert!(!first_id.is_empty());
    }

    #[test]
    fn cancelling_unknown_or_finished_job_returns_false() {
        let registry = JobRegistry::default();
        let (id, _cancel) = registry.create();
        registry.finish(&id);
        assert_eq!(registry.active(), 0);
        assert!(!registry.cancel(&id));
        assert!(!registry.cancel("job-does-not-exist"));
    }
}
