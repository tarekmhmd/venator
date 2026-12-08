//! Speech-to-text adapters.
//!
//! `WhisperAsr` runs local Whisper inference via whisper.cpp bindings (CPU by
//! default; no CUDA feature enabled). `MockAsr` is used for tests.

#![forbid(unsafe_code)]

pub mod mock;
pub mod whisper;

pub use mock::MockAsr;
pub use whisper::WhisperAsr;
