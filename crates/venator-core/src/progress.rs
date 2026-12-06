//! Progress events emitted by engines and forwarded over the Tauri channel.

use serde::{Deserialize, Serialize};

/// Pipeline stage a progress event belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Media,
    Vad,
    Asr,
    Llm,
    Store,
    Export,
}

impl Stage {
    /// Human-readable label for logs and the UI.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Media => "media",
            Self::Vad => "vad",
            Self::Asr => "asr",
            Self::Llm => "llm",
            Self::Store => "store",
            Self::Export => "export",
        }
    }
}

/// One progress notification from an engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProgressEvent {
    /// The pipeline entered a new stage.
    Stage { stage: Stage },
    /// Work inside the current stage advanced.
    Progress {
        stage: Stage,
        done: u64,
        total: Option<u64>,
    },
    /// Free-form status text (also used for partial LLM tokens).
    Message { text: String },
}

impl ProgressEvent {
    /// Completion ratio in `0.0..=1.0`, when a total is known.
    #[must_use]
    pub fn fraction(&self) -> Option<f64> {
        match self {
            Self::Progress {
                done,
                total: Some(total),
                ..
            } if *total > 0 => Some((*done as f64 / *total as f64).clamp(0.0, 1.0)),
            _ => None,
        }
    }
}

/// Callback signature engines use to report progress.
///
/// The lifetime keeps borrowed sinks (for example a closure that borrows the
/// Tauri channel emitter) usable without requiring `'static`.
pub type ProgressSink<'a> = dyn Fn(ProgressEvent) + Send + Sync + 'a;

/// A sink that ignores everything; handy in tests and headless runs.
pub fn noop_progress(_event: ProgressEvent) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_is_clamped() {
        let event = ProgressEvent::Progress {
            stage: Stage::Asr,
            done: 150,
            total: Some(100),
        };
        assert_eq!(event.fraction(), Some(1.0));

        let unknown = ProgressEvent::Progress {
            stage: Stage::Asr,
            done: 5,
            total: None,
        };
        assert_eq!(unknown.fraction(), None);
        assert_eq!(ProgressEvent::Message { text: "x".into() }.fraction(), None);
    }

    #[test]
    fn stage_labels() {
        assert_eq!(Stage::Media.label(), "media");
        assert_eq!(Stage::Export.label(), "export");
    }
}
