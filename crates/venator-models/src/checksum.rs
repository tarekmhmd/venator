//! Streaming SHA-256 helpers used to validate model files.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use sha2::{Digest, Sha256};
use venator_core::error::{Error, Result};

/// Read size; large enough for throughput, small enough to stay off the heap.
pub const CHUNK_SIZE: usize = 64 * 1024;

/// Hash a file without loading it into memory.
pub fn sha256_file(path: &Path) -> Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; CHUNK_SIZE];

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(to_hex(hasher.finalize().as_slice()))
}

/// Hash an in-memory slice.
#[must_use]
pub fn sha256_bytes(bytes: &[u8]) -> String {
    to_hex(Sha256::digest(bytes).as_slice())
}

/// Verify a file against an expected lowercase/uppercase hex digest.
pub fn verify_file(path: &Path, expected_sha256: &str) -> Result<()> {
    let actual = sha256_file(path)?;
    if actual.eq_ignore_ascii_case(expected_sha256.trim()) {
        Ok(())
    } else {
        Err(Error::model(format!(
            "checksum mismatch for {}: expected {}, got {actual}",
            path.display(),
            expected_sha256.trim()
        )))
    }
}

fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;

    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{:02x}", *byte);
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn temp_file(contents: &[u8]) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("venator-models-{}-{nanos}.bin", std::process::id()));
        std::fs::write(&path, contents).expect("write temp file");
        path
    }

    #[test]
    fn hashes_known_bytes() {
        assert_eq!(sha256_bytes(b"abc"), ABC_SHA256);
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn hashes_files_and_verifies() {
        let path = temp_file(b"abc");
        assert_eq!(sha256_file(&path).expect("hash"), ABC_SHA256);
        verify_file(&path, ABC_SHA256).expect("matching digest");
        verify_file(&path, &ABC_SHA256.to_uppercase()).expect("case-insensitive digest");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn mismatch_is_a_model_error() {
        let path = temp_file(b"abc");
        let err = verify_file(&path, &"0".repeat(64)).expect_err("must fail");
        assert!(matches!(err, Error::Model(_)));
        assert!(err.to_string().contains("checksum mismatch"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let err = sha256_file(Path::new("venator-does-not-exist.bin")).expect_err("must fail");
        assert!(matches!(err, Error::Io(_)));
    }
}
