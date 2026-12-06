//! Placeholder for the `ffmpeg-sidecar` backed [`Media`] implementation.
//!
//! Keeping the sidecar behind this type means the rest of the workspace never
//! needs ffmpeg headers or libraries at compile time.

use std::path::{Path, PathBuf};

use venator_core::error::{Error, Result};
use venator_core::progress::ProgressSink;
use venator_core::traits::Media;
use venator_core::{Cancel, MediaInfo};

/// ffmpeg-backed media adapter.
///
/// The executable path is stored now; probing and decoding are deliberately
/// left as stubs until the sidecar is bundled.
#[derive(Debug, Clone)]
pub struct FfmpegMedia {
    executable: PathBuf,
}

impl FfmpegMedia {
    /// Create an adapter around an `ffmpeg` executable path.
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
        }
    }

    /// Path to the configured `ffmpeg` executable.
    #[must_use]
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    fn ensure_source(&self, source: &Path) -> Result<()> {
        if source.exists() {
            Ok(())
        } else {
            Err(Error::media(format!(
                "source not found: {}",
                source.display()
            )))
        }
    }
}

impl Media for FfmpegMedia {
    fn probe(&self, source: &Path) -> Result<MediaInfo> {
        self.ensure_source(source)?;
        Err(Error::media(format!(
            "ffmpeg probe is not wired yet (sidecar: {})",
            self.executable.display()
        )))
    }

    fn audio_16k_mono(
        &self,
        source: &Path,
        _progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Vec<f32>> {
        cancel.check()?;
        self.ensure_source(source)?;
        Err(Error::media(format!(
            "ffmpeg decode is not wired yet (sidecar: {})",
            self.executable.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use venator_core::progress::noop_progress;

    fn missing_path() -> PathBuf {
        std::env::temp_dir().join("venator-definitely-missing-input.wav")
    }

    #[test]
    fn probe_reports_missing_source() {
        let media = FfmpegMedia::new("ffmpeg.exe");
        let err = media.probe(&missing_path()).expect_err("must fail");
        assert!(err.to_string().contains("source not found"));
    }

    #[test]
    fn decode_honours_cancellation_before_touching_disk() {
        let media = FfmpegMedia::new("ffmpeg.exe");
        let cancel = Cancel::new();
        cancel.cancel();
        let err = media
            .audio_16k_mono(&missing_path(), &noop_progress, &cancel)
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }

    #[test]
    fn executable_is_exposed() {
        let media = FfmpegMedia::new("C:/tools/ffmpeg.exe");
        assert_eq!(media.executable(), Path::new("C:/tools/ffmpeg.exe"));
    }
}
