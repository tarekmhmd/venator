//! Deterministic in-memory media source for tests and the UI stub.

use std::path::Path;

use venator_core::error::Result;
use venator_core::progress::{ProgressEvent, ProgressSink, Stage};
use venator_core::traits::Media;
use venator_core::{Cancel, MediaInfo};

/// Media adapter that fabricates silence of a fixed duration.
#[derive(Debug, Clone)]
pub struct MockMedia {
    /// Clip duration reported by [`Media::probe`].
    pub duration_ms: u64,
    /// Sample rate of the fabricated audio.
    pub sample_rate: u32,
    /// Codec label reported by [`Media::probe`].
    pub codec: String,
}

impl Default for MockMedia {
    fn default() -> Self {
        Self {
            duration_ms: 1_000,
            sample_rate: 16_000,
            codec: "mock".to_owned(),
        }
    }
}

impl MockMedia {
    /// Override the clip duration.
    #[must_use]
    pub fn with_duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }
}

impl Media for MockMedia {
    fn probe(&self, source: &Path) -> Result<MediaInfo> {
        Ok(MediaInfo {
            path: source.to_path_buf(),
            duration_ms: self.duration_ms,
            sample_rate: self.sample_rate,
            channels: 1,
            codec: Some(self.codec.clone()),
        })
    }

    fn audio_16k_mono(
        &self,
        source: &Path,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Vec<f32>> {
        cancel.check()?;
        let info = self.probe(source)?;
        let frames = (u64::from(self.sample_rate) * info.duration_ms / 1000) as usize;

        progress(ProgressEvent::Stage {
            stage: Stage::Media,
        });
        progress(ProgressEvent::Progress {
            stage: Stage::Media,
            done: frames as u64,
            total: Some(frames as u64),
        });

        cancel.check()?;
        Ok(vec![0.0; frames])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Mutex;

    fn source() -> PathBuf {
        PathBuf::from("meeting.mp4")
    }

    #[test]
    fn probe_returns_configured_metadata() {
        let media = MockMedia::default().with_duration_ms(2_500);
        let info = media.probe(&source()).expect("probe");
        assert_eq!(info.path, source());
        assert_eq!(info.duration_ms, 2_500);
        assert_eq!(info.sample_rate, 16_000);
        assert_eq!(info.channels, 1);
        assert_eq!(info.codec.as_deref(), Some("mock"));
    }

    #[test]
    fn audio_length_follows_duration() {
        let media = MockMedia::default().with_duration_ms(500);
        let audio = media
            .audio_16k_mono(
                &source(),
                &venator_core::progress::noop_progress,
                &Cancel::new(),
            )
            .expect("decode");
        assert_eq!(audio.len(), 8_000);
        assert!(audio.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn cancellation_stops_decoding() {
        let media = MockMedia::default();
        let cancel = Cancel::new();
        cancel.cancel();
        let err = media
            .audio_16k_mono(&source(), &venator_core::progress::noop_progress, &cancel)
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }

    #[test]
    fn progress_events_are_emitted() {
        let events = Mutex::new(Vec::new());
        let sink = |event: ProgressEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };
        let media = MockMedia::default().with_duration_ms(100);
        media
            .audio_16k_mono(&source(), &sink, &Cancel::new())
            .expect("decode");

        let guard = events.lock().expect("events lock");
        assert!(matches!(
            guard.first(),
            Some(ProgressEvent::Stage {
                stage: Stage::Media
            })
        ));
        assert!(matches!(
            guard.get(1),
            Some(ProgressEvent::Progress {
                stage: Stage::Media,
                total: Some(_),
                ..
            })
        ));
    }
}
