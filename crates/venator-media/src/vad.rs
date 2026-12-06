//! Voice-activity detection.
//!
//! [`EnergyVad`] is a dependency-free RMS gate good enough to exercise the
//! pipeline; a WebRTC or Silero implementation can replace it later behind the
//! same [`Vad`] trait.

use venator_core::config::VadConfig;
use venator_core::domain::SpeechSegment;
use venator_core::error::{Error, Result};
use venator_core::traits::Vad;
use venator_core::Cancel;

/// Frame-energy voice activity detector.
#[derive(Debug, Clone)]
pub struct EnergyVad {
    /// Analysis frame length in milliseconds.
    pub frame_ms: u32,
}

impl Default for EnergyVad {
    fn default() -> Self {
        Self { frame_ms: 20 }
    }
}

impl Vad for EnergyVad {
    fn speech_segments(
        &self,
        audio: &[f32],
        sample_rate: u32,
        config: &VadConfig,
        cancel: &Cancel,
    ) -> Result<Vec<SpeechSegment>> {
        if sample_rate == 0 {
            return Err(Error::media("sample rate must be greater than zero"));
        }

        let frame_len =
            ((u64::from(sample_rate) * u64::from(self.frame_ms.max(1))) / 1000).max(1) as usize;
        let mut raw = Vec::new();
        let mut start: Option<u64> = None;

        for (index, frame) in audio.chunks(frame_len).enumerate() {
            cancel.check()?;

            let energy = frame.iter().map(|sample| sample * sample).sum::<f32>();
            let rms = (energy / frame.len() as f32).sqrt();
            let voiced = rms >= config.threshold;
            let position_ms = (index as u64 * frame_len as u64) * 1000 / u64::from(sample_rate);

            match (voiced, start) {
                (true, None) => start = Some(position_ms),
                (false, Some(begin)) => {
                    if position_ms.saturating_sub(begin) >= config.min_speech_ms {
                        raw.push(SpeechSegment {
                            start_ms: begin,
                            end_ms: position_ms,
                        });
                    }
                    start = None;
                }
                _ => {}
            }
        }

        if let Some(begin) = start {
            let end_ms = (audio.len() as u64) * 1000 / u64::from(sample_rate);
            if end_ms.saturating_sub(begin) >= config.min_speech_ms {
                raw.push(SpeechSegment {
                    start_ms: begin,
                    end_ms,
                });
            }
        }

        Ok(merge_close_segments(raw, config.min_silence_ms))
    }
}

/// Merge segments separated by less than `min_silence_ms`.
fn merge_close_segments(segments: Vec<SpeechSegment>, min_silence_ms: u64) -> Vec<SpeechSegment> {
    let mut merged: Vec<SpeechSegment> = Vec::with_capacity(segments.len());
    for segment in segments {
        match merged.last_mut() {
            Some(last) if segment.start_ms.saturating_sub(last.end_ms) < min_silence_ms => {
                last.end_ms = segment.end_ms;
            }
            _ => merged.push(segment),
        }
    }
    merged
}

/// VAD that returns a preconfigured set of segments.
#[derive(Debug, Clone, Default)]
pub struct MockVad {
    /// Segments returned by every call.
    pub segments: Vec<SpeechSegment>,
}

impl Vad for MockVad {
    fn speech_segments(
        &self,
        _audio: &[f32],
        _sample_rate: u32,
        _config: &VadConfig,
        cancel: &Cancel,
    ) -> Result<Vec<SpeechSegment>> {
        cancel.check()?;
        Ok(self.segments.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 16_000;

    fn tone(samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|index| 0.5 * (index as f32 * 0.1).sin())
            .collect()
    }

    #[test]
    fn finds_a_single_speech_run() {
        let mut audio = vec![0.0; 1_600];
        audio.extend(tone(8_000));
        audio.extend(vec![0.0; 8_000]);

        let segments = EnergyVad::default()
            .speech_segments(&audio, RATE, &VadConfig::default(), &Cancel::new())
            .expect("vad");

        assert_eq!(
            segments,
            vec![SpeechSegment {
                start_ms: 100,
                end_ms: 600
            }]
        );
    }

    #[test]
    fn merges_runs_separated_by_short_silence() {
        let merged = merge_close_segments(
            vec![
                SpeechSegment {
                    start_ms: 0,
                    end_ms: 100,
                },
                SpeechSegment {
                    start_ms: 200,
                    end_ms: 300,
                },
            ],
            300,
        );
        assert_eq!(
            merged,
            vec![SpeechSegment {
                start_ms: 0,
                end_ms: 300
            }]
        );
    }

    #[test]
    fn rejects_zero_sample_rate() {
        let err = EnergyVad::default()
            .speech_segments(&[], 0, &VadConfig::default(), &Cancel::new())
            .expect_err("must fail");
        assert!(matches!(err, Error::Media(_)));
    }

    #[test]
    fn honours_cancellation() {
        let cancel = Cancel::new();
        cancel.cancel();
        let err = EnergyVad::default()
            .speech_segments(&tone(1_000), RATE, &VadConfig::default(), &cancel)
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }

    #[test]
    fn mock_returns_configured_segments() {
        let expected = vec![SpeechSegment {
            start_ms: 10,
            end_ms: 20,
        }];
        let vad = MockVad {
            segments: expected.clone(),
        };
        let actual = vad
            .speech_segments(&[], RATE, &VadConfig::default(), &Cancel::new())
            .expect("vad");
        assert_eq!(actual, expected);
    }
}
