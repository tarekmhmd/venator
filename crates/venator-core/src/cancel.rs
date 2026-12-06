//! Cooperative cancellation shared by the UI, the job registry and engines.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::error::{Error, Result};

/// Cheap, cloneable cancellation flag.
///
/// Clones share the same flag: cancelling any handle stops every holder.
#[derive(Debug, Clone, Default)]
pub struct Cancel {
    flag: Arc<AtomicBool>,
}

impl Cancel {
    /// Create a fresh, uncancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation. Idempotent and safe from any thread.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// True once [`Cancel::cancel`] has been called on any clone.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    /// Return [`Error::Cancelled`] when cancellation was requested.
    ///
    /// Engines call this between blocks so a long job stops promptly.
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }

    /// A new handle that observes the same flag.
    #[must_use]
    pub fn child(&self) -> Self {
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_uncancelled() {
        let cancel = Cancel::new();
        assert!(!cancel.is_cancelled());
        assert!(cancel.check().is_ok());
    }

    #[test]
    fn clones_share_the_flag() {
        let cancel = Cancel::new();
        let child = cancel.child();
        child.cancel();
        assert!(cancel.is_cancelled());
        assert!(matches!(cancel.check(), Err(Error::Cancelled)));
    }

    #[test]
    fn cancellation_crosses_threads() {
        let cancel = Cancel::new();
        let worker = cancel.clone();
        let handle = std::thread::spawn(move || {
            while worker.check().is_ok() {
                std::thread::yield_now();
            }
        });
        cancel.cancel();
        handle.join().expect("worker thread must finish");
    }
}
