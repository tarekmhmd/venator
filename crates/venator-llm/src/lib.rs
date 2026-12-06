//! Language-model adapters.
//!
//! `LlamaLlm` is the intended llama.cpp backend; it stays a stub so this
//! crate compiles without cmake, MSVC or CUDA. `MockLlm` streams deterministic
//! tokens for the pipeline tests.

#![forbid(unsafe_code)]

pub mod llama;
pub mod mock;

pub use llama::LlamaLlm;
pub use mock::MockLlm;
