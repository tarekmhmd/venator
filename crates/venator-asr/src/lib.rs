//! Speech-to-text adapters.
//!
//! `WhisperAsr` is the intended whisper.cpp backend; it stays a stub so this
//! crate compiles without cmake, MSVC or CUDA. `MockAsr` is fully functional.

#![forbid(unsafe_code)]

pub mod mock;
pub mod whisper;

pub use mock::MockAsr;
pub use whisper::WhisperAsr;
