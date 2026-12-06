//! Tracing initialisation.
//!
//! The log filter comes from `RUST_LOG`; the default is `info`. Initialising
//! twice is a no-op rather than a panic, which keeps tests and hot reloads
//! predictable.

use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{fmt, EnvFilter};

/// Install the global subscriber if one is not installed yet.
pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .try_init();
}
