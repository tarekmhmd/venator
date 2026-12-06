//! Blocking job pipeline: media -> VAD -> ASR -> LLM -> store -> export.
//!
//! It runs on a `spawn_blocking` thread and only talks to trait objects, so it
//! is independent of Tauri and easy to unit test.

use std::path::Path;

use venator_core::config::{AsrConfig, LlmConfig, VadConfig};
use venator_core::domain::{Note, NoteId, NoteSection, NotesDoc, Transcript};
use venator_core::error::Result;
use venator_core::progress::{ProgressEvent, Stage};
use venator_core::traits::{Asr, Llm, Media, Store, Vad};
use venator_core::{unix_millis, Cancel};

use crate::commands::{JobEvent, StartJobRequest};
use crate::state::AppState;

/// Callback the pipeline uses to push events to the UI.
pub type EventSink<'a> = dyn Fn(JobEvent) + Send + Sync + 'a;

/// Run one job to completion on the current (blocking) thread.
pub fn run(
    state: &AppState,
    request: &StartJobRequest,
    cancel: &Cancel,
    emit: &EventSink<'_>,
) -> Result<NoteId> {
    cancel.check()?;
    emit(JobEvent::Stage {
        stage: Stage::Media,
    });

    let progress = |event: ProgressEvent| emit(JobEvent::from(event));
    let info = state.media.probe(&request.source)?;
    let audio = state
        .media
        .audio_16k_mono(&request.source, &progress, cancel)?;
    cancel.check()?;

    emit(JobEvent::Stage { stage: Stage::Vad });
    let speech = state.vad.speech_segments(
        &audio,
        info.sample_rate.max(1),
        &VadConfig::default(),
        cancel,
    )?;
    tracing::debug!(segments = speech.len(), "voice activity detection finished");
    cancel.check()?;

    emit(JobEvent::Stage { stage: Stage::Asr });
    let asr_config = AsrConfig {
        language: request.language.clone(),
        ..AsrConfig::default()
    };
    let transcript = state.asr.transcribe(
        &audio,
        info.sample_rate.max(1),
        &asr_config,
        &progress,
        cancel,
    )?;
    cancel.check()?;

    emit(JobEvent::Stage { stage: Stage::Llm });
    let prompt = notes_prompt(&transcript);
    let answer = state.llm.complete(
        &prompt,
        &LlmConfig::default(),
        &progress,
        cancel,
        &mut |token| {
            emit(JobEvent::Partial {
                text: token.to_owned(),
            })
        },
    )?;
    cancel.check()?;

    emit(JobEvent::Stage {
        stage: Stage::Store,
    });
    let title = request
        .title
        .clone()
        .unwrap_or_else(|| default_title(&request.source));
    let doc = NotesDoc {
        title: title.clone(),
        summary: answer.clone(),
        sections: vec![NoteSection {
            heading: "Notes".to_owned(),
            body: answer,
        }],
        transcript: Some(transcript),
    };

    let note = Note {
        id: None,
        title: doc.title,
        body: doc.summary,
        tags: vec!["auto".to_owned()],
        created_at_ms: unix_millis(),
        updated_at_ms: unix_millis(),
    };
    let note_id = state.store.save(&note)?;

    emit(JobEvent::Stage {
        stage: Stage::Export,
    });
    cancel.check()?;
    // The export destination is chosen by the user in a later iteration; the
    // stage is still reported so progress stays continuous.
    Ok(note_id)
}

/// Build the notes prompt sent to the LLM.
#[must_use]
pub fn notes_prompt(transcript: &Transcript) -> String {
    format!(
        "You are a meeting-notes assistant. Summarise the transcript into concise notes \
         with a summary and action items. Reply in Markdown.\n\n---\n{}\n---\n",
        transcript.text()
    )
}

fn default_title(source: &Path) -> String {
    source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| "Untitled note".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Mutex;

    fn request() -> StartJobRequest {
        StartJobRequest {
            source: PathBuf::from("sample-meeting.wav"),
            language: Some("en".to_owned()),
            title: Some("Sample".to_owned()),
        }
    }

    #[test]
    fn runs_all_stages_with_mock_engines() {
        let state = AppState::bootstrap().expect("state");
        let events = Mutex::new(Vec::new());
        let sink = |event: JobEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };

        let note_id = run(&state, &request(), &Cancel::new(), &sink).expect("pipeline");
        assert!(note_id.0 > 0);

        let stored = state.store.get(note_id).expect("get").expect("note exists");
        assert_eq!(stored.title, "Sample");
        assert_eq!(stored.tags, vec!["auto".to_owned()]);

        let guard = events.lock().expect("events lock");
        let mut stages: Vec<Stage> = Vec::new();
        for stage in guard.iter().filter_map(|event| match event {
            JobEvent::Stage { stage } => Some(*stage),
            _ => None,
        }) {
            // Engines also announce their own stage; collapse duplicates.
            if stages.last() != Some(&stage) {
                stages.push(stage);
            }
        }
        assert_eq!(
            stages,
            vec![
                Stage::Media,
                Stage::Vad,
                Stage::Asr,
                Stage::Llm,
                Stage::Store,
                Stage::Export
            ]
        );
        assert!(guard
            .iter()
            .any(|event| matches!(event, JobEvent::Partial { .. })));
    }

    #[test]
    fn derives_a_title_from_the_file_name() {
        let state = AppState::bootstrap().expect("state");
        let mut req = request();
        req.title = None;
        let note_id = run(&state, &req, &Cancel::new(), &|_| {}).expect("pipeline");
        let stored = state.store.get(note_id).expect("get").expect("note exists");
        assert_eq!(stored.title, "sample-meeting");
    }

    #[test]
    fn cancellation_stops_before_media() {
        let state = AppState::bootstrap().expect("state");
        let cancel = Cancel::new();
        cancel.cancel();
        let err = run(&state, &request(), &cancel, &|_| {}).expect_err("must fail");
        assert!(err.is_cancelled());
    }

    #[test]
    fn prompt_includes_transcript_text() {
        let transcript = Transcript {
            segments: vec![venator_core::TranscriptSegment {
                start_ms: 0,
                end_ms: 1_000,
                text: "hello world".to_owned(),
                speaker: None,
            }],
            language: None,
            duration_ms: 1_000,
        };
        let prompt = notes_prompt(&transcript);
        assert!(prompt.contains("hello world"));
        assert!(prompt.contains("meeting-notes assistant"));
    }
}
