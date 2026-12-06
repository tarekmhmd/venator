//! Tauri commands and the event type streamed back to the UI.

use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;

use venator_core::domain::NoteId;
use venator_core::progress::{ProgressEvent, Stage};

use crate::pipeline;
use crate::state::AppState;

/// Parameters sent by the UI when starting a job.
#[derive(Debug, Clone, Deserialize)]
pub struct StartJobRequest {
    /// Audio or video file to process.
    pub source: PathBuf,
    /// Optional ASR language hint.
    #[serde(default)]
    pub language: Option<String>,
    /// Optional note title; derived from the file name otherwise.
    #[serde(default)]
    pub title: Option<String>,
}

/// Events streamed over [`Channel`] while a job runs.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum JobEvent {
    /// Job accepted and queued.
    Started { job_id: String },
    /// Pipeline entered a stage.
    Stage { stage: Stage },
    /// Work inside the current stage advanced.
    Progress {
        stage: Stage,
        done: u64,
        total: Option<u64>,
    },
    /// Partial LLM output, streamed token by token.
    Partial { text: String },
    /// Pipeline finished and stored a note.
    Done { note_id: NoteId, elapsed_ms: u64 },
    /// Pipeline failed; the job is gone.
    Failed { message: String },
    /// The user cancelled the job.
    Cancelled,
}

impl From<ProgressEvent> for JobEvent {
    fn from(event: ProgressEvent) -> Self {
        match event {
            ProgressEvent::Stage { stage } => Self::Stage { stage },
            ProgressEvent::Progress { stage, done, total } => Self::Progress { stage, done, total },
            ProgressEvent::Message { text } => Self::Partial { text },
        }
    }
}

/// Start a background job and stream its progress over `on_event`.
///
/// Returns the job id immediately; work happens on a blocking thread.
#[tauri::command]
pub async fn start_job(
    state: tauri::State<'_, AppState>,
    request: StartJobRequest,
    on_event: Channel<JobEvent>,
) -> Result<String, String> {
    let (job_id, cancel) = state.jobs.create();
    let app_state = state.inner().clone();
    let task_job_id = job_id.clone();
    let channel = on_event;

    let _ = channel.send(JobEvent::Started {
        job_id: job_id.clone(),
    });

    let _handle = tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        let emit = |event: JobEvent| {
            let _ = channel.send(event);
        };

        match pipeline::run(&app_state, &request, &cancel, &emit) {
            Ok(note_id) => emit(JobEvent::Done {
                note_id,
                elapsed_ms: elapsed_ms(started),
            }),
            Err(error) if error.is_cancelled() => emit(JobEvent::Cancelled),
            Err(error) => emit(JobEvent::Failed {
                message: error.to_string(),
            }),
        }

        app_state.jobs.finish(&task_job_id);
    });

    Ok(job_id)
}

/// Request cancellation of a running job.
///
/// Returns `false` when the job already finished or the id is unknown.
#[tauri::command]
pub fn cancel_job(state: tauri::State<'_, AppState>, job_id: String) -> bool {
    state.jobs.cancel(&job_id)
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_events_map_to_job_events() {
        assert_eq!(
            JobEvent::from(ProgressEvent::Stage { stage: Stage::Asr }),
            JobEvent::Stage { stage: Stage::Asr }
        );
        assert_eq!(
            JobEvent::from(ProgressEvent::Progress {
                stage: Stage::Llm,
                done: 2,
                total: Some(10)
            }),
            JobEvent::Progress {
                stage: Stage::Llm,
                done: 2,
                total: Some(10)
            }
        );
        assert_eq!(
            JobEvent::from(ProgressEvent::Message {
                text: "hello".to_owned()
            }),
            JobEvent::Partial {
                text: "hello".to_owned()
            }
        );
    }

    #[test]
    fn job_events_serialise_with_a_type_tag() {
        let json = serde_json::to_string(&JobEvent::Done {
            note_id: NoteId(7),
            elapsed_ms: 42,
        })
        .expect("serialise");
        assert_eq!(json, r#"{"type":"done","note_id":7,"elapsed_ms":42}"#);
    }
}
