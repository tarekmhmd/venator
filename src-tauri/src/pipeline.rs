//! Blocking job pipeline: media -> VAD -> ASR -> notes -> store.
//!
//! It runs on a `spawn_blocking` thread and only talks to trait objects, so it
//! is independent of Tauri and easy to unit test.

use std::path::Path;

use venator_core::config::{AsrConfig, LlmConfig, VadConfig};
use venator_core::domain::{Note, NoteId, NoteSection, NotesDoc, Transcript};
use venator_core::error::{Error, Result};
use venator_core::progress::{ProgressEvent, Stage};
use venator_core::{unix_millis, Cancel};
use venator_media::export::render_markdown;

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

    let title = request
        .title
        .clone()
        .unwrap_or_else(|| default_title(&request.source));
    let use_llm = request.llm.unwrap_or_else(|| LlmConfig::default().enabled);

    let (doc, tags) = if use_llm {
        if !state.llm_enabled {
            return Err(Error::llm(
                "LLM notes were requested, but no real LLM backend is configured. \
                 Leave LLM disabled to use the deterministic notes engine.",
            ));
        }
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
        let doc = NotesDoc {
            title: title.clone(),
            summary: answer.clone(),
            sections: vec![NoteSection {
                heading: "Notes".to_owned(),
                body: answer,
            }],
            transcript: Some(transcript),
        };
        (doc, vec!["llm".to_owned()])
    } else {
        // Deterministic path: no model, no GPU, no network.
        let notes = venator_notes::build(&transcript, &title);
        (notes.doc, notes.tags)
    };

    emit(JobEvent::Stage {
        stage: Stage::Store,
    });

    let body = render_markdown(&doc);
    let note = Note {
        id: None,
        title: doc.title.clone(),
        body,
        tags,
        created_at_ms: unix_millis(),
        updated_at_ms: unix_millis(),
    };
    let note_id = state.store.save(&note)?;

    cancel.check()?;
    Ok(note_id)
}

/// Build the notes prompt sent to the LLM.
#[must_use]
pub fn notes_prompt(transcript: &Transcript) -> String {
    format!(
        "You are a meeting-notes assistant. Summarise the transcript into concise notes \
         with a summary and action items. Reply in Markdown.\n\n---\n{}\n---\n",
        transcript.prompt_view()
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
            llm: Some(false),
        }
    }

    #[test]
    fn deterministic_path_runs_without_the_llm() {
        let state = AppState::bootstrap().expect("state");
        let events = Mutex::new(Vec::new());
        let sink = |event: JobEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };

        let mut req = request();
        req.llm = None; // default: deterministic engine

        let note_id = run(&state, &req, &Cancel::new(), &sink).expect("pipeline");
        let stored = state.store.get(note_id).expect("get").expect("note exists");

        assert_eq!(stored.title, "Sample");
        assert!(!stored.body.is_empty());
        assert!(stored.body.contains("mock transcript"), "{}", stored.body);
        assert!(stored.body.contains("## Transcript"), "{}", stored.body);

        let guard = events.lock().expect("events lock");
        assert!(!guard
            .iter()
            .any(|event| matches!(event, JobEvent::Partial { .. })));
        assert!(!guard
            .iter()
            .any(|event| matches!(event, JobEvent::Stage { stage: Stage::Llm })));
    }

    #[test]
    fn explicit_false_also_skips_the_llm() {
        let state = AppState::bootstrap().expect("state");
        let mut req = request();
        req.llm = Some(false);
        let note_id = run(&state, &req, &Cancel::new(), &|_| {}).expect("pipeline");
        let stored = state.store.get(note_id).expect("get").expect("note exists");
        assert!(!stored.body.is_empty());
        assert!(stored.body.contains("## Transcript"), "{}", stored.body);
    }

    #[test]
    fn llm_requested_without_backend_returns_clear_error() {
        let state = AppState::bootstrap().expect("state");
        let mut req = request();
        req.llm = Some(true);
        let err = run(&state, &req, &Cancel::new(), &|_| {}).expect_err("must fail");
        let msg = err.to_string();
        assert!(msg.contains("no real LLM backend"), "{msg}");
    }

    #[test]
    fn llm_path_works_when_backend_is_enabled() {
        let state = AppState::bootstrap_with_llm_enabled().expect("state");
        let events = Mutex::new(Vec::new());
        let sink = |event: JobEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };

        let mut req = request();
        req.llm = Some(true);
        let note_id = run(&state, &req, &Cancel::new(), &sink).expect("pipeline");
        let stored = state.store.get(note_id).expect("get").expect("note exists");
        assert_eq!(stored.title, "Sample");
        assert!(stored.body.contains("## Transcript"), "{}", stored.body);

        let guard = events.lock().expect("events lock");
        assert!(guard
            .iter()
            .any(|event| matches!(event, JobEvent::Partial { .. })));
        assert!(guard
            .iter()
            .any(|event| matches!(event, JobEvent::Stage { stage: Stage::Llm })));
    }

    #[test]
    fn derives_a_title_from_the_file_name() {
        let state = AppState::bootstrap().expect("state");
        let mut req = request();
        req.title = None;
        req.llm = None;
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
        assert!(prompt.contains("[00:00] hello world"));
        assert!(prompt.contains("meeting-notes assistant"));
    }
}
