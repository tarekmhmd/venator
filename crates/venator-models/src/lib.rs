//! Local model inventory: manifest, checksums and lifecycle state machine.
//!
//! No model weights are bundled or downloaded by this crate; it only knows how
//! to validate files the user already has.

#![forbid(unsafe_code)]

pub mod checksum;
pub mod manifest;
pub mod registry;
pub mod slot;

pub use checksum::{sha256_bytes, sha256_file, verify_file};
pub use manifest::{Manifest, ModelEntry, ModelKind, MANIFEST_SCHEMA_VERSION};
pub use registry::{ModelLoader, ModelRegistry, NoopLoader};
pub use slot::ModelSlot;
