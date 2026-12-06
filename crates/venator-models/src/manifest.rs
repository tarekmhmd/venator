//! JSON manifest of locally available models.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use venator_core::domain::ModelId;
use venator_core::error::{Error, Result};

use crate::checksum::verify_file;

/// Schema version understood by this crate.
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Top-level manifest document (`models/manifest.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// Must equal [`MANIFEST_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Known model files.
    #[serde(default)]
    pub models: Vec<ModelEntry>,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            schema_version: MANIFEST_SCHEMA_VERSION,
            models: Vec::new(),
        }
    }
}

/// What a model file is used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelKind {
    Asr,
    Llm,
    Vad,
    Embedding,
}

/// One model file on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelEntry {
    /// Stable identifier used by the rest of the app.
    pub id: ModelId,
    /// Human-readable name.
    pub name: String,
    /// What the weights are for.
    pub kind: ModelKind,
    /// Path relative to the model root directory.
    pub file: PathBuf,
    /// Expected SHA-256 as lowercase hex.
    pub sha256: String,
    /// Expected file size in bytes.
    pub size_bytes: u64,
    /// Optional quantisation label (e.g. `q4_k_m`).
    #[serde(default)]
    pub quantization: Option<String>,
    /// Optional upstream URL (never fetched automatically).
    #[serde(default)]
    pub source_url: Option<String>,
    /// Optional license identifier of the weights.
    #[serde(default)]
    pub license: Option<String>,
}

impl Manifest {
    /// Parse and validate a manifest from JSON.
    pub fn from_json(json: &str) -> Result<Self> {
        let manifest: Self = serde_json::from_str(json)
            .map_err(|error| Error::model(format!("invalid manifest JSON: {error}")))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Serialise the manifest as pretty JSON.
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|error| Error::model(format!("cannot serialise manifest: {error}")))
    }

    /// Check schema version, unique ids, checksum shape and relative paths.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != MANIFEST_SCHEMA_VERSION {
            return Err(Error::model(format!(
                "unsupported manifest schema v{} (expected v{})",
                self.schema_version, MANIFEST_SCHEMA_VERSION
            )));
        }

        let mut seen = HashSet::new();
        for entry in &self.models {
            if entry.id.as_str().trim().is_empty() {
                return Err(Error::model("manifest contains an empty model id"));
            }
            if !seen.insert(entry.id.as_str()) {
                return Err(Error::model(format!("duplicate model id: {}", entry.id)));
            }
            if entry.sha256.len() != 64 || !entry.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(Error::model(format!(
                    "model {} has an invalid SHA-256 digest",
                    entry.id
                )));
            }
            if entry.file.as_os_str().is_empty() {
                return Err(Error::model(format!(
                    "model {} has an empty file path",
                    entry.id
                )));
            }
            if entry.file.is_absolute() {
                return Err(Error::model(format!(
                    "model {} must use a path relative to the model root",
                    entry.id
                )));
            }
        }

        Ok(())
    }

    /// Look up one entry by id.
    #[must_use]
    pub fn get(&self, id: &ModelId) -> Option<&ModelEntry> {
        self.models.iter().find(|entry| &entry.id == id)
    }

    /// Verify the checksum of one model file rooted at `root`.
    pub fn verify(&self, id: &ModelId, root: &Path) -> Result<()> {
        let entry = self
            .get(id)
            .ok_or_else(|| Error::model(format!("unknown model: {id}")))?;
        verify_file(&root.join(&entry.file), &entry.sha256)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn entry(id: &str) -> ModelEntry {
        ModelEntry {
            id: ModelId::new(id),
            name: id.to_owned(),
            kind: ModelKind::Asr,
            file: PathBuf::from(format!("{id}.bin")),
            sha256: "a".repeat(64),
            size_bytes: 1,
            quantization: None,
            source_url: None,
            license: None,
        }
    }

    fn manifest(entries: Vec<ModelEntry>) -> Manifest {
        Manifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            models: entries,
        }
    }

    #[test]
    fn round_trips_through_json() {
        let original = manifest(vec![entry("whisper-small")]);
        let json = original.to_json().expect("serialise");
        let parsed = Manifest::from_json(&json).expect("parse");
        assert_eq!(parsed, original);
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let mut bad = manifest(Vec::new());
        bad.schema_version = 99;
        let err = bad.validate().expect_err("must fail");
        assert!(err.to_string().contains("unsupported manifest schema"));
    }

    #[test]
    fn rejects_duplicate_ids() {
        let err = manifest(vec![entry("dup"), entry("dup")])
            .validate()
            .expect_err("must fail");
        assert!(err.to_string().contains("duplicate model id"));
    }

    #[test]
    fn rejects_bad_checksum() {
        let mut bad = entry("broken");
        bad.sha256 = "not-a-digest".to_owned();
        let err = manifest(vec![bad]).validate().expect_err("must fail");
        assert!(err.to_string().contains("invalid SHA-256"));
    }

    #[test]
    fn rejects_absolute_paths() {
        let mut bad = entry("absolute");
        bad.file = std::env::temp_dir().join("absolute.bin");
        let err = manifest(vec![bad]).validate().expect_err("must fail");
        assert!(err.to_string().contains("relative to the model root"));
    }

    #[test]
    fn verify_checks_checksum_on_disk() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let filename = format!("venator-manifest-{}-{nanos}.bin", std::process::id());
        let root = std::env::temp_dir();
        std::fs::write(root.join(&filename), b"abc").expect("write model file");

        let mut good = entry("valid");
        good.file = PathBuf::from(&filename);
        good.sha256 = ABC_SHA256.to_owned();

        let manifest = manifest(vec![good]);
        manifest
            .verify(&ModelId::new("valid"), &root)
            .expect("checksum matches");

        let err = manifest
            .verify(&ModelId::new("missing"), &root)
            .expect_err("unknown model");
        assert!(err.to_string().contains("unknown model"));

        let _ = std::fs::remove_file(root.join(filename));
    }
}
