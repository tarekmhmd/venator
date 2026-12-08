//! `ffmpeg` sidecar backed [`Media`] implementation.
//!
//! Uses a local `ffmpeg` executable (LGPL build) to probe and decode media into
//! 16 kHz mono PCM f32 samples. No ffmpeg headers/libraries are needed at build.

use std::path::{Path, PathBuf};
use std::process::Command;

use venator_core::error::{Error, Result};
use venator_core::progress::ProgressSink;
use venator_core::traits::Media;
use venator_core::{Cancel, MediaInfo};

/// ffmpeg-backed media adapter.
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

    fn ensure_executable(&self) -> Result<()> {
        if self.executable.exists() {
            Ok(())
        } else {
            Err(Error::media(format!(
                "ffmpeg executable not found: {}. Configure a local LGPL ffmpeg build.",
                self.executable.display()
            )))
        }
    }

    fn probe_duration_ms(&self, source: &Path) -> Result<u64> {
        let output = Command::new(&self.executable)
            .arg("-nostdin")
            .arg("-hide_banner")
            .arg("-i")
            .arg(source)
            .arg("-f")
            .arg("null")
            .arg("-")
            .output()
            .map_err(|e| Error::media(format!("failed to run ffmpeg for probe: {e}")))?;
        // ffmpeg writes info to stderr; exit code may be non-zero for null output on some inputs.
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(ms) = parse_duration_ms(&stderr) {
            return Ok(ms);
        }
        // Fallback: if we got nothing useful, still error clearly.
        if !output.status.success() && !stderr.contains("Duration:") {
            return Err(Error::media(format!(
                "ffmpeg could not probe {}: {}",
                source.display(),
                tail_line(&stderr)
            )));
        }
        Ok(0)
    }
}

impl Media for FfmpegMedia {
    fn probe(&self, source: &Path) -> Result<MediaInfo> {
        self.ensure_source(source)?;
        self.ensure_executable()?;
        let duration_ms = self.probe_duration_ms(source)?;
        Ok(MediaInfo {
            path: source.to_path_buf(),
            duration_ms,
            sample_rate: 16_000,
            channels: 1,
            codec: None,
        })
    }

    fn audio_16k_mono(
        &self,
        source: &Path,
        _progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Vec<f32>> {
        cancel.check()?;
        self.ensure_source(source)?;
        self.ensure_executable()?;

        let output = Command::new(&self.executable)
            .arg("-nostdin")
            .arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-i")
            .arg(source)
            .arg("-vn")
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg("16000")
            .arg("-f")
            .arg("f32le")
            .arg("pipe:1")
            .output()
            .map_err(|e| Error::media(format!("failed to run ffmpeg decode: {e}")))?;

        cancel.check()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::media(format!(
                "ffmpeg failed to decode {}: {}",
                source.display(),
                tail_line(&stderr)
            )));
        }

        let bytes = output.stdout;
        if bytes.is_empty() {
            return Err(Error::media(format!(
                "ffmpeg produced no audio for {}. Ensure the file contains an audio track.",
                source.display()
            )));
        }
        if bytes.len() % 4 != 0 {
            return Err(Error::media("decoded audio was not aligned to f32 samples"));
        }
        let mut samples = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            samples.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Ok(samples)
    }
}

fn parse_duration_ms(stderr: &str) -> Option<u64> {
    // Example: Duration: 00:01:02.34,
    let marker = "Duration:";
    let pos = stderr.find(marker)?;
    let rest = stderr[pos + marker.len()..].trim();
    let end = rest.find(',').unwrap_or(rest.len());
    let time = rest[..end].trim();
    let mut parts = time.split(':');
    let h: f64 = parts.next()?.parse().ok()?;
    let m: f64 = parts.next()?.parse().ok()?;
    let s: f64 = parts.next()?.parse().ok()?;
    let ms = ((h * 3600.0 + m * 60.0 + s) * 1000.0).round();
    if ms.is_finite() && ms >= 0.0 {
        Some(ms as u64)
    } else {
        None
    }
}

fn tail_line(stderr: &str) -> String {
    stderr
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("unknown ffmpeg error")
        .trim()
        .to_owned()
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
    fn decode_reports_missing_source() {
        let media = FfmpegMedia::new("ffmpeg.exe");
        let err = media
            .audio_16k_mono(&missing_path(), &noop_progress, &Cancel::new())
            .expect_err("must fail");
        assert!(err.to_string().contains("source not found"));
    }

    #[test]
    fn decode_honours_cancellation_before_work() {
        let media = FfmpegMedia::new("ffmpeg.exe");
        let cancel = Cancel::new();
        cancel.cancel();
        let err = media
            .audio_16k_mono(&missing_path(), &noop_progress, &cancel)
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }

    #[test]
    fn missing_executable_is_reported_clearly() {
        let media = FfmpegMedia::new("C:/definitely-missing-ffmpeg.exe");
        // create a temp file to pass source existence check
        let src = std::env::temp_dir().join("venator-ffmpeg-src-placeholder.tmp");
        std::fs::write(&src, b"x").expect("write temp");
        let err = media.probe(&src).expect_err("must fail");
        let _ = std::fs::remove_file(&src);
        assert!(err.to_string().contains("ffmpeg executable not found"));
    }

    #[test]
    fn executable_is_exposed() {
        let media = FfmpegMedia::new("C:/tools/ffmpeg.exe");
        assert_eq!(media.executable(), Path::new("C:/tools/ffmpeg.exe"));
    }
}
