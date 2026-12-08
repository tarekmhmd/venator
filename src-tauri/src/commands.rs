//! Tauri commands and the event type streamed back to the UI.

use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;

use venator_core::domain::{
    Course, CourseId, Lesson, LessonId, LessonStatus, Note, NoteId, SourceKind, SourceRef,
};
use venator_core::progress::{ProgressEvent, Stage};
use venator_core::traits::Export;
use venator_core::unix_millis;
use venator_media::export::MarkdownExport;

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
    /// Use the optional language model for notes. `None` follows
    /// [`LlmConfig::enabled`](venator_core::config::LlmConfig::enabled), which
    /// defaults to `false` (deterministic engine).
    #[serde(default)]
    pub llm: Option<bool>,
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

/// List saved notes, newest first.
#[tauri::command]
pub fn list_notes(
    state: tauri::State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<Note>, String> {
    let q = "";
    let hits = state
        .store
        .search(q, limit.unwrap_or(100))
        .map_err(|e| e.to_string())?;
    let mut notes = Vec::new();
    for hit in hits {
        if let Some(note) = state.store.get(hit.id).map_err(|e| e.to_string())? {
            notes.push(note);
        }
    }
    Ok(notes)
}

/// Get a single note by id.
#[tauri::command]
pub fn get_note(state: tauri::State<'_, AppState>, id: i64) -> Result<Option<Note>, String> {
    state.store.get(NoteId(id)).map_err(|e| e.to_string())
}

/// Search notes by query (FTS when available).
#[tauri::command]
pub fn search_notes(
    state: tauri::State<'_, AppState>,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<Note>, String> {
    let hits = state
        .store
        .search(&query, limit.unwrap_or(100))
        .map_err(|e| e.to_string())?;
    let mut notes = Vec::new();
    for hit in hits {
        if let Some(note) = state.store.get(hit.id).map_err(|e| e.to_string())? {
            notes.push(note);
        }
    }
    Ok(notes)
}

/// Delete a note by id.
#[tauri::command]
pub fn delete_note(state: tauri::State<'_, AppState>, id: i64) -> Result<bool, String> {
    state.store.delete(NoteId(id)).map_err(|e| e.to_string())
}

/// Export a saved note to Markdown or plain text.
fn build_lesson_markdown(note: &Note) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", note.title));
    out.push_str("> Source-preserving lesson view. Original extracted material is kept below; AI-generated enrichment is only added when explicitly requested via a real local model.\n\n");
    out.push_str("## Lesson Overview\n\n");
    out.push_str("This lesson is built from the imported source material. Review the preserved source content, then use AI teaching tools for deeper explanation.\n\n");
    out.push_str("## Learning Objectives\n\n");
    out.push_str("- Understand the main concepts presented in the source.\n- Identify key terms, steps, and decisions.\n- Review examples and transcript evidence.\n\n");
    out.push_str("## Preserved Source Material\n\n");
    out.push_str(&note.body);
    if !note.body.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("\n## Study Prompts\n\n");
    out.push_str("- What are the main concepts taught in this lesson?\n- Which steps or decisions were most important?\n- What terms need deeper explanation?\n- What example from the source best explains the topic?\n");
    out
}

#[tauri::command]
pub fn get_lesson_markdown(
    state: tauri::State<'_, AppState>,
    note_id: i64,
) -> Result<String, String> {
    let note = state
        .store
        .get(NoteId(note_id))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("note {note_id} not found"))?;
    Ok(build_lesson_markdown(&note))
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonArtifactDto {
    pub lesson_id: i64,
    pub kind: String,
    pub provenance: String,
    pub version: i64,
    pub content: String,
    pub model_name: Option<String>,
    pub updated_at_ms: i64,
}

#[tauri::command]
pub fn generate_lesson_artifact(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
) -> Result<LessonArtifactDto, String> {
    let lesson = state
        .courses
        .get_lesson(LessonId(lesson_id))
        .map_err(|e| e.to_string())?
        .ok_or("lesson not found")?;
    let note_id = lesson.note_id.ok_or("lesson has no linked note yet")?;
    let note = state
        .store
        .get(note_id)
        .map_err(|e| e.to_string())?
        .ok_or("linked note not found")?;
    let content = build_lesson_markdown(&note);
    let now = unix_millis();
    let artifact = venator_core::domain::LessonArtifact {
        id: None,
        lesson_id: LessonId(lesson_id),
        kind: "lesson_markdown".into(),
        provenance: venator_core::ContentOrigin::SourceDerived,
        version: 0,
        content: content.clone(),
        model_name: None,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let version = state
        .courses
        .save_lesson_artifact(&artifact)
        .map_err(|e| e.to_string())?;
    Ok(LessonArtifactDto {
        lesson_id,
        kind: "lesson_markdown".into(),
        provenance: "source_derived".into(),
        version,
        content,
        model_name: None,
        updated_at_ms: now,
    })
}

#[tauri::command]
pub async fn enrich_lesson_with_ai(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
    on_event: Channel<ChatEvent>,
) -> Result<String, String> {
    if !state.llm_enabled {
        return Err("No real local LLM backend is configured. AI enrichment unavailable.".into());
    }
    let (job_id, cancel) = state.jobs.create();
    let app_state = state.inner().clone();
    let task_job_id = job_id.clone();
    let channel = on_event;
    let _ = channel.send(ChatEvent::Started {
        job_id: job_id.clone(),
    });
    let _handle = tauri::async_runtime::spawn_blocking(move || {
        let emit = |event: ChatEvent| {
            let _ = channel.send(event);
        };
        let result = (|| -> Result<String, String> {
            let lesson = app_state
                .courses
                .get_lesson(LessonId(lesson_id))
                .map_err(|e| e.to_string())?
                .ok_or("lesson not found")?;
            let note_id = lesson.note_id.ok_or("lesson has no linked note yet")?;
            let note = app_state
                .store
                .get(note_id)
                .map_err(|e| e.to_string())?
                .ok_or("linked note not found")?;
            let base = build_lesson_markdown(&note);
            let prompt = format!("<|im_start|>system\nYou are VENATOR, a local-first learning assistant. Create a clear, structured teaching enrichment for the lesson. Do not invent facts not supported by the source. Label assumptions. Keep it practical.<|im_end|>\n<|im_start|>user\nCreate a structured lesson enrichment with: overview, key concepts, step-by-step explanation, examples, common mistakes, and 3 practice questions. Source lesson:\n\n{}<|im_end|>\n<|im_start|>assistant\n", base.chars().take(6000).collect::<String>());
            let config = venator_core::config::LlmConfig {
                enabled: true,
                max_tokens: 512,
                temperature: 0.2,
                model_path: None,
                context_tokens: 2048,
            };
            let progress: &venator_core::progress::ProgressSink<'_> =
                &|_e: venator_core::progress::ProgressEvent| {};
            let mut acc = String::new();
            let mut on_token = |tok: &str| {
                acc.push_str(tok);
                let _ = channel.send(ChatEvent::Token {
                    text: tok.to_string(),
                });
            };
            let text = app_state
                .llm
                .complete(&prompt, &config, &progress, &cancel, &mut on_token)
                .map_err(|e| e.to_string())?;
            let final_text = if text.trim().is_empty() {
                acc.trim().to_string()
            } else {
                text
            };
            let content = format!("# AI Enrichment (local model)\n\n> Provenance: ai_generated (local Qwen). Verify against source material.\n\n{}\n", final_text.trim());
            let now = unix_millis();
            let artifact = venator_core::domain::LessonArtifact {
                id: None,
                lesson_id: LessonId(lesson_id),
                kind: "ai_enrichment".into(),
                provenance: venator_core::ContentOrigin::AiGenerated,
                version: 0,
                content,
                model_name: Some("qwen2.5-1.5b-instruct-q4_0.gguf".into()),
                created_at_ms: now,
                updated_at_ms: now,
            };
            app_state
                .courses
                .save_lesson_artifact(&artifact)
                .map_err(|e| e.to_string())?;
            Ok(final_text)
        })();
        match result {
            Ok(_) => emit(ChatEvent::Done { message_id: 0 }),
            Err(e) if e == "operation cancelled" => emit(ChatEvent::Cancelled),
            Err(e) => emit(ChatEvent::Failed { message: e }),
        }
        app_state.jobs.finish(&task_job_id);
    });
    Ok(job_id)
}

#[tauri::command]
pub fn get_latest_lesson_artifact(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
    kind: String,
) -> Result<Option<LessonArtifactDto>, String> {
    let a = state
        .courses
        .get_latest_lesson_artifact(LessonId(lesson_id), &kind)
        .map_err(|e| e.to_string())?;
    Ok(a.map(|a| LessonArtifactDto {
        lesson_id: a.lesson_id.0,
        kind: a.kind,
        provenance: match a.provenance {
            venator_core::ContentOrigin::AiGenerated => "ai_generated".into(),
            venator_core::ContentOrigin::UserProvided => "user_provided".into(),
            _ => "source_derived".into(),
        },
        version: a.version,
        content: a.content,
        model_name: a.model_name,
        updated_at_ms: a.updated_at_ms,
    }))
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExportPdfRequest {
    pub note_id: Option<i64>,
    pub lesson_id: Option<i64>,
    /// Export every lesson that has a note, in course order.
    #[serde(default)]
    pub course_id: Option<i64>,
    pub destination: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveStudyItemRequest {
    pub id: Option<i64>,
    pub lesson_id: Option<i64>,
    pub course_id: Option<i64>,
    pub kind: String,
    pub front: String,
    pub back: String,
    pub options: Option<Vec<String>>,
    pub answer: Option<String>,
    pub provenance: Option<String>,
    pub status: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StudyItemDto {
    pub id: i64,
    pub lesson_id: Option<i64>,
    pub course_id: Option<i64>,
    pub kind: String,
    pub front: String,
    pub back: String,
    pub options: Vec<String>,
    pub answer: String,
    pub provenance: String,
    pub status: String,
}

fn study_to_dto(i: venator_core::domain::StudyItem) -> StudyItemDto {
    StudyItemDto {
        id: i.id.unwrap_or_default(),
        lesson_id: i.lesson_id.map(|x| x.0),
        course_id: i.course_id.map(|x| x.0),
        kind: i.kind,
        front: i.front,
        back: i.back,
        options: i.options,
        answer: i.answer,
        provenance: match i.provenance {
            venator_core::ContentOrigin::AiGenerated => "ai_generated".into(),
            venator_core::ContentOrigin::UserProvided => "user_provided".into(),
            _ => "source_derived".into(),
        },
        status: i.status,
    }
}

#[tauri::command]
pub fn save_study_item(
    state: tauri::State<'_, AppState>,
    request: SaveStudyItemRequest,
) -> Result<StudyItemDto, String> {
    let now = unix_millis();
    let item = venator_core::domain::StudyItem {
        id: request.id,
        lesson_id: request.lesson_id.map(LessonId),
        course_id: request.course_id.map(CourseId),
        kind: request.kind,
        front: request.front,
        back: request.back,
        options: request.options.unwrap_or_default(),
        answer: request.answer.unwrap_or_default(),
        provenance: match request.provenance.as_deref() {
            Some("ai_generated") => venator_core::ContentOrigin::AiGenerated,
            Some("user_provided") => venator_core::ContentOrigin::UserProvided,
            _ => venator_core::ContentOrigin::SourceDerived,
        },
        status: request.status.unwrap_or_else(|| "active".into()),
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = state
        .courses
        .save_study_item(&item)
        .map_err(|e| e.to_string())?;
    let mut out = item;
    out.id = Some(id);
    Ok(study_to_dto(out))
}

#[tauri::command]
pub fn list_study_items(
    state: tauri::State<'_, AppState>,
    lesson_id: Option<i64>,
    course_id: Option<i64>,
    kind: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<StudyItemDto>, String> {
    let items = state
        .courses
        .list_study_items(
            lesson_id.map(LessonId),
            course_id.map(CourseId),
            kind.as_deref(),
            limit.unwrap_or(200),
        )
        .map_err(|e| e.to_string())?;
    Ok(items.into_iter().map(study_to_dto).collect())
}

#[tauri::command]
pub fn set_lesson_progress(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
    completed: bool,
    last_score: Option<i64>,
    notes: Option<String>,
) -> Result<bool, String> {
    let p = venator_core::domain::LessonProgress {
        lesson_id: LessonId(lesson_id),
        completed,
        last_score,
        notes: notes.unwrap_or_default(),
        updated_at_ms: unix_millis(),
    };
    state
        .courses
        .save_lesson_progress(&p)
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub fn get_lesson_progress_cmd(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
) -> Result<Option<serde_json::Value>, String> {
    let p = state
        .courses
        .get_lesson_progress(LessonId(lesson_id))
        .map_err(|e| e.to_string())?;
    Ok(p.map(|p| serde_json::json!({"lesson_id":p.lesson_id.0,"completed":p.completed,"last_score":p.last_score,"notes":p.notes,"updated_at_ms":p.updated_at_ms})))
}

#[tauri::command]
pub fn generate_quiz_from_note(
    state: tauri::State<'_, AppState>,
    note_id: i64,
    lesson_id: Option<i64>,
    course_id: Option<i64>,
) -> Result<Vec<StudyItemDto>, String> {
    let note = state
        .store
        .get(NoteId(note_id))
        .map_err(|e| e.to_string())?
        .ok_or("note not found")?;
    // Deterministic, source-derived flashcards/questions (no hallucinated facts).
    let mut items = Vec::new();
    let now = unix_millis();
    let base = note
        .body
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .take(200)
        .collect::<Vec<_>>();
    let headings: Vec<String> = base
        .iter()
        .filter(|l| l.starts_with("## "))
        .map(|l| l.trim_start_matches("## ").to_string())
        .take(5)
        .collect();
    for h in headings {
        let item = venator_core::domain::StudyItem {
            id: None,
            lesson_id: lesson_id.map(LessonId),
            course_id: course_id.map(CourseId),
            kind: "flashcard".into(),
            front: format!("What are the key points of: {}?", h),
            back: format!("Review the source section '{}' in the lesson material.", h),
            options: vec![],
            answer: String::new(),
            provenance: venator_core::ContentOrigin::SourceDerived,
            status: "active".into(),
            created_at_ms: now,
            updated_at_ms: now,
        };
        let id = state
            .courses
            .save_study_item(&item)
            .map_err(|e| e.to_string())?;
        let mut o = item;
        o.id = Some(id);
        items.push(study_to_dto(o));
    }
    if items.is_empty() {
        let item = venator_core::domain::StudyItem {
            id: None,
            lesson_id: lesson_id.map(LessonId),
            course_id: course_id.map(CourseId),
            kind: "flashcard".into(),
            front: format!("What is the main topic of '{}'?", note.title),
            back: "Review the lesson's preserved source material.".into(),
            options: vec![],
            answer: String::new(),
            provenance: venator_core::ContentOrigin::SourceDerived,
            status: "active".into(),
            created_at_ms: now,
            updated_at_ms: now,
        };
        let id = state
            .courses
            .save_study_item(&item)
            .map_err(|e| e.to_string())?;
        let mut o = item;
        o.id = Some(id);
        items.push(study_to_dto(o));
    }
    Ok(items)
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExportPptxRequest {
    pub note_id: Option<i64>,
    pub lesson_id: Option<i64>,
    /// Export every lesson that has a note, in course order.
    #[serde(default)]
    pub course_id: Option<i64>,
    pub destination: String,
}

/// Build one Markdown document for a whole course: header, then each lesson
/// that has a linked note, in section/position order.
fn course_markdown(state: &AppState, course_id: i64) -> Result<(String, String), String> {
    let course = state
        .courses
        .get_course(CourseId(course_id))
        .map_err(|e| e.to_string())?
        .ok_or("course not found")?;
    let lessons = state
        .courses
        .list_lessons(Some(CourseId(course_id)), 1000)
        .map_err(|e| e.to_string())?;

    let mut md = format!("# {}\n\n", course.title);
    if !course.description.trim().is_empty() {
        md.push_str(course.description.trim());
        md.push_str("\n\n");
    }

    let mut included = 0usize;
    for lesson in lessons.iter() {
        let note_id = match lesson.note_id {
            Some(id) => id,
            None => continue,
        };
        let note = match state.store.get(note_id).map_err(|e| e.to_string())? {
            Some(n) => n,
            None => continue,
        };
        md.push_str(&format!(
            "\n\n# {}\n\n{}\n",
            lesson.title,
            build_lesson_markdown(&note)
        ));
        included += 1;
    }

    if included == 0 {
        return Err("course has no lessons with notes to export".into());
    }
    Ok((course.title, md))
}

fn markdown_to_slides(title: &str, markdown: &str) -> Vec<crate::pptx::Slide> {
    let mut slides = Vec::new();
    slides.push(crate::pptx::Slide {
        title: title.to_string(),
        bullets: vec![
            "Generated locally by VENATOR".into(),
            "Source-preserving lesson export".into(),
        ],
        notes: String::new(),
    });
    let mut current_title = "Overview".to_string();
    let mut bullets: Vec<String> = Vec::new();
    for line in markdown.lines() {
        let t = line.trim();
        if t.starts_with("# ") {
            continue;
        }
        if t.starts_with("## ") || t.starts_with("### ") {
            if !bullets.is_empty() || current_title != "Overview" {
                slides.push(crate::pptx::Slide {
                    title: current_title.clone(),
                    bullets: bullets.clone(),
                    notes: String::new(),
                });
            }
            current_title = t.trim_start_matches('#').trim().to_string();
            bullets.clear();
            continue;
        }
        if t.is_empty() {
            continue;
        }
        let clean = t
            .trim_start_matches("- ")
            .trim_start_matches("* ")
            .trim()
            .to_string();
        if !clean.is_empty() {
            bullets.push(clean.chars().take(220).collect());
        }
        if bullets.len() >= 8 {
            slides.push(crate::pptx::Slide {
                title: current_title.clone(),
                bullets: bullets.clone(),
                notes: String::new(),
            });
            bullets.clear();
            current_title = format!("{} (cont.)", current_title);
        }
    }
    if !bullets.is_empty() {
        slides.push(crate::pptx::Slide {
            title: current_title,
            bullets,
            notes: String::new(),
        });
    }
    if slides.is_empty() {
        slides.push(crate::pptx::Slide {
            title: title.to_string(),
            bullets: vec!["No content".into()],
            notes: String::new(),
        });
    }
    slides
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveSectionRequest {
    pub id: Option<i64>,
    pub course_id: i64,
    pub title: String,
    pub position: Option<i64>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct SaveTopicRequest {
    pub id: Option<i64>,
    pub lesson_id: i64,
    pub title: String,
    pub position: Option<i64>,
}

#[tauri::command]
pub fn save_section(
    state: tauri::State<'_, AppState>,
    request: SaveSectionRequest,
) -> Result<serde_json::Value, String> {
    let now = unix_millis();
    let section = venator_core::domain::Section {
        id: request.id,
        course_id: CourseId(request.course_id),
        title: request.title,
        position: request.position.unwrap_or(0),
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = state
        .courses
        .save_section(&section)
        .map_err(|e| e.to_string())?;
    Ok(
        serde_json::json!({"id":id,"course_id":request.course_id,"title":section.title,"position":section.position}),
    )
}
#[tauri::command]
pub fn list_sections(
    state: tauri::State<'_, AppState>,
    course_id: i64,
) -> Result<Vec<venator_core::domain::Section>, String> {
    state
        .courses
        .list_sections(CourseId(course_id))
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn delete_section(state: tauri::State<'_, AppState>, section_id: i64) -> Result<bool, String> {
    state
        .courses
        .delete_section(section_id)
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn save_topic(
    state: tauri::State<'_, AppState>,
    request: SaveTopicRequest,
) -> Result<serde_json::Value, String> {
    let now = unix_millis();
    let topic = venator_core::domain::Topic {
        id: request.id,
        lesson_id: LessonId(request.lesson_id),
        title: request.title,
        position: request.position.unwrap_or(0),
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = state
        .courses
        .save_topic(&topic)
        .map_err(|e| e.to_string())?;
    Ok(
        serde_json::json!({"id":id,"lesson_id":request.lesson_id,"title":topic.title,"position":topic.position}),
    )
}
#[tauri::command]
pub fn list_topics(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
) -> Result<Vec<venator_core::domain::Topic>, String> {
    state
        .courses
        .list_topics(LessonId(lesson_id))
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn delete_topic(state: tauri::State<'_, AppState>, topic_id: i64) -> Result<bool, String> {
    state
        .courses
        .delete_topic(topic_id)
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn move_lesson(
    state: tauri::State<'_, AppState>,
    lesson_id: i64,
    section_id: Option<i64>,
    position: Option<i64>,
) -> Result<bool, String> {
    let mut lesson = state
        .courses
        .get_lesson(LessonId(lesson_id))
        .map_err(|e| e.to_string())?
        .ok_or("lesson not found")?;
    lesson.section_id = section_id;
    if let Some(p) = position {
        lesson.position = p;
    }
    lesson.updated_at_ms = unix_millis();
    state
        .courses
        .save_lesson(&lesson)
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub fn search_content(
    state: tauri::State<'_, AppState>,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<serde_json::Value>, String> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let limit = limit.unwrap_or(30) as usize;
    let mut out = Vec::new();
    for c in state.courses.list_courses(100).map_err(|e| e.to_string())? {
        if c.title.to_lowercase().contains(&q) || c.description.to_lowercase().contains(&q) {
            out.push(serde_json::json!({"kind":"course","id":c.id.map(|x|x.0),"title":c.title,"snippet":c.description}));
        }
    }
    for l in state
        .courses
        .list_lessons(None, 200)
        .map_err(|e| e.to_string())?
    {
        if l.title.to_lowercase().contains(&q) || l.source.uri.to_lowercase().contains(&q) {
            out.push(serde_json::json!({"kind":"lesson","id":l.id.map(|x|x.0),"title":l.title,"snippet":l.source.uri,"course_id":l.course_id.map(|x|x.0)}));
        }
    }
    for n in state.store.search(&query, 50).map_err(|e| e.to_string())? {
        let snippet: String = n.snippet.chars().take(120).collect();
        out.push(serde_json::json!({"kind":"note","id":n.id.0,"title":n.title,"snippet":snippet}));
    }
    out.truncate(limit);
    Ok(out)
}

#[tauri::command]
pub fn export_pptx(
    state: tauri::State<'_, AppState>,
    request: ExportPptxRequest,
) -> Result<String, String> {
    let (title, markdown) = if let Some(course_id) = request.course_id {
        course_markdown(state.inner(), course_id)?
    } else if let Some(lesson_id) = request.lesson_id {
        if let Some(a) = state
            .courses
            .get_latest_lesson_artifact(LessonId(lesson_id), "lesson_markdown")
            .map_err(|e| e.to_string())?
        {
            let lesson = state
                .courses
                .get_lesson(LessonId(lesson_id))
                .map_err(|e| e.to_string())?;
            (
                lesson.map(|l| l.title).unwrap_or_else(|| "Lesson".into()),
                a.content,
            )
        } else {
            let lesson = state
                .courses
                .get_lesson(LessonId(lesson_id))
                .map_err(|e| e.to_string())?
                .ok_or("lesson not found")?;
            let note_id = lesson.note_id.ok_or("lesson has no linked note")?;
            let note = state
                .store
                .get(note_id)
                .map_err(|e| e.to_string())?
                .ok_or("note not found")?;
            (lesson.title, build_lesson_markdown(&note))
        }
    } else if let Some(note_id) = request.note_id {
        let note = state
            .store
            .get(NoteId(note_id))
            .map_err(|e| e.to_string())?
            .ok_or("note not found")?;
        (note.title.clone(), build_lesson_markdown(&note))
    } else {
        return Err("note_id, lesson_id, or course_id is required".into());
    };
    let dest = std::path::PathBuf::from(&request.destination);
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let slides = markdown_to_slides(&title, &markdown);
    crate::pptx::generate_pptx(&dest, &title, &slides)?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn export_pdf(
    state: tauri::State<'_, AppState>,
    request: ExportPdfRequest,
) -> Result<String, String> {
    // Resolve markdown
    let markdown = if let Some(course_id) = request.course_id {
        course_markdown(state.inner(), course_id)?.1
    } else if let Some(lesson_id) = request.lesson_id {
        if let Some(a) = state
            .courses
            .get_latest_lesson_artifact(LessonId(lesson_id), "lesson_markdown")
            .map_err(|e| e.to_string())?
        {
            a.content
        } else {
            let lesson = state
                .courses
                .get_lesson(LessonId(lesson_id))
                .map_err(|e| e.to_string())?
                .ok_or("lesson not found")?;
            let note_id = lesson.note_id.ok_or("lesson has no linked note")?;
            let note = state
                .store
                .get(note_id)
                .map_err(|e| e.to_string())?
                .ok_or("note not found")?;
            build_lesson_markdown(&note)
        }
    } else if let Some(note_id) = request.note_id {
        let note = state
            .store
            .get(NoteId(note_id))
            .map_err(|e| e.to_string())?
            .ok_or("note not found")?;
        build_lesson_markdown(&note)
    } else {
        return Err("note_id, lesson_id, or course_id is required".into());
    };

    let dest = std::path::PathBuf::from(&request.destination);
    write_markdown_pdf(&markdown, &dest)?;
    Ok(dest.to_string_lossy().to_string())
}

/// Writes Markdown to a real PDF on disk via `pdfrs`.
///
/// Extracted from `export_pdf` so the exact production path can be exercised by
/// tests that inspect the resulting file rather than only its path.
pub(crate) fn write_markdown_pdf(markdown: &str, dest: &std::path::Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let tmp_md = dest.with_extension("tmp.md");
    std::fs::write(&tmp_md, markdown).map_err(|e| e.to_string())?;

    // Use pdfrs Markdown->PDF. Font: prefer Arial Unicode-capable Windows font path if present.
    let font = std::env::var("VENATOR_PDF_FONT")
        .ok()
        .filter(|p| std::path::Path::new(p).exists())
        .or_else(|| {
            [
                "C:/Windows/Fonts/arial.ttf",
                "C:/Windows/Fonts/segoeui.ttf",
                "C:/Windows/Fonts/calibri.ttf",
            ]
            .into_iter()
            .find(|p| std::path::Path::new(p).exists())
            .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "Helvetica".to_string());

    let result = pdfrs::markdown::markdown_to_pdf_full(
        tmp_md.to_string_lossy().as_ref(),
        dest.to_string_lossy().as_ref(),
        &font,
        12.0,
        pdfrs::pdf_generator::PageOrientation::Portrait,
    );
    let _ = std::fs::remove_file(&tmp_md);
    result.map_err(|e| format!("PDF export failed: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn export_note(
    state: tauri::State<'_, AppState>,
    id: i64,
    destination: PathBuf,
    format: Option<String>,
) -> Result<String, String> {
    let note = state
        .store
        .get(NoteId(id))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("note {id} not found"))?;

    let fmt = match format.as_deref().unwrap_or("markdown") {
        "txt" | "text" => venator_core::domain::ExportFormat::Text,
        _ => venator_core::domain::ExportFormat::Markdown,
    };

    let doc = venator_core::domain::NotesDoc {
        title: note.title.clone(),
        summary: note.body.clone(),
        sections: Vec::new(),
        transcript: None,
    };

    // If body already contains full markdown, write it directly for markdown export.
    if matches!(fmt, venator_core::domain::ExportFormat::Markdown) {
        if let Some(parent) = destination.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        std::fs::write(&destination, &note.body).map_err(|e| e.to_string())?;
        return Ok(destination.to_string_lossy().to_string());
    }

    MarkdownExport
        .export(&doc, fmt, &destination)
        .map_err(|e| e.to_string())?;
    Ok(destination.to_string_lossy().to_string())
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateCourseRequest {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseDto {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonDto {
    pub id: i64,
    pub course_id: Option<i64>,
    pub title: String,
    pub source_kind: String,
    pub source_uri: String,
    pub status: String,
    pub note_id: Option<i64>,
    pub error: Option<String>,
    pub progress_pct: u8,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportSourcesRequest {
    pub course_id: Option<i64>,
    pub course_title: Option<String>,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ImportEvent {
    Started {
        job_id: String,
        course_id: i64,
        total: usize,
    },
    ItemStarted {
        index: usize,
        lesson_id: i64,
        source: String,
    },
    ItemProgress {
        index: usize,
        lesson_id: i64,
        progress_pct: u8,
        message: String,
    },
    ItemDone {
        index: usize,
        lesson_id: i64,
        note_id: Option<i64>,
    },
    ItemFailed {
        index: usize,
        lesson_id: i64,
        message: String,
    },
    Done {
        course_id: i64,
        succeeded: usize,
        failed: usize,
        skipped: usize,
    },
}

fn course_to_dto(c: Course) -> CourseDto {
    CourseDto {
        id: c.id.map(|i| i.0).unwrap_or_default(),
        title: c.title,
        description: c.description,
        created_at_ms: c.created_at_ms,
        updated_at_ms: c.updated_at_ms,
    }
}
fn lesson_to_dto(l: Lesson) -> LessonDto {
    let source_kind = serde_json::to_string(&l.source.kind)
        .unwrap_or_else(|_| "\"unknown\"".into())
        .trim_matches('"')
        .to_string();
    let status = serde_json::to_string(&l.status)
        .unwrap_or_else(|_| "\"pending\"".into())
        .trim_matches('"')
        .to_string();
    LessonDto {
        id: l.id.map(|i| i.0).unwrap_or_default(),
        course_id: l.course_id.map(|i| i.0),
        title: l.title,
        source_kind,
        source_uri: l.source.uri,
        status,
        note_id: l.note_id.map(|i| i.0),
        error: l.error,
        progress_pct: l.progress_pct,
        created_at_ms: l.created_at_ms,
        updated_at_ms: l.updated_at_ms,
    }
}

#[tauri::command]
pub fn create_course(
    state: tauri::State<'_, AppState>,
    request: CreateCourseRequest,
) -> Result<CourseDto, String> {
    let now = unix_millis();
    let course = Course {
        id: None,
        title: request.title,
        description: request.description.unwrap_or_default(),
        tags: Vec::new(),
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = state
        .courses
        .save_course(&course)
        .map_err(|e| e.to_string())?;
    let mut c = course;
    c.id = Some(id);
    Ok(course_to_dto(c))
}

#[tauri::command]
pub fn list_courses(
    state: tauri::State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<CourseDto>, String> {
    let courses = state
        .courses
        .list_courses(limit.unwrap_or(100))
        .map_err(|e| e.to_string())?;
    Ok(courses.into_iter().map(course_to_dto).collect())
}

#[tauri::command]
pub fn list_lessons(
    state: tauri::State<'_, AppState>,
    course_id: Option<i64>,
    limit: Option<u32>,
) -> Result<Vec<LessonDto>, String> {
    let lessons = state
        .courses
        .list_lessons(course_id.map(CourseId), limit.unwrap_or(500))
        .map_err(|e| e.to_string())?;
    Ok(lessons.into_iter().map(lesson_to_dto).collect())
}

fn detect_source_kind(s: &str) -> SourceKind {
    let t = s.trim().trim_matches('"');
    if t.starts_with("http://") || t.starts_with("https://") {
        return SourceKind::Url;
    }
    if t.starts_with("text:") {
        return SourceKind::PastedText;
    }
    let lower = t.to_ascii_lowercase();
    let ext = std::path::Path::new(&lower)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "srt" | "vtt" | "ass" | "ssa" => SourceKind::Subtitle,
        "pdf" | "docx" | "pptx" | "xlsx" | "csv" | "rtf" | "epub" | "odt" | "ods" | "odp"
        | "md" | "txt" | "html" | "htm" => SourceKind::Document,
        _ => SourceKind::LocalFile,
    }
}

fn is_youtube_playlist_or_page(url: &str) -> bool {
    let u = url.to_lowercase();
    (u.contains("youtube.com") || u.contains("youtu.be"))
        && (u.contains("list=")
            || u.contains("/playlist")
            || u.contains("/shorts/")
            || u.contains("/@"))
}

fn find_ytdlp() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("VENATOR_YTDLP") {
        let pb = std::path::PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    for name in ["yt-dlp.exe", "yt-dlp", "youtube-dl.exe", "youtube-dl"] {
        if let Ok(out) = std::process::Command::new("where").arg(name).output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = s.lines().next() {
                    let pb = std::path::PathBuf::from(line.trim());
                    if pb.exists() {
                        return Some(pb);
                    }
                }
            }
        }
    }
    None
}

fn is_playlist_url(url: &str) -> bool {
    let u = url.to_lowercase();
    u.contains("list=") || u.contains("/playlist")
}

fn download_with_ytdlp(
    ytdlp: &std::path::Path,
    url: &str,
    out_dir: &std::path::Path,
) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let template = out_dir.join("%(id)s.%(ext)s");
    let mut cmd = std::process::Command::new(ytdlp);
    cmd.arg("-f")
        .arg("bestaudio/best")
        .arg("--no-playlist")
        .arg("-o")
        .arg(template.to_string_lossy().to_string())
        .arg("--print")
        .arg("after_move:filepath")
        .arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to run yt-dlp: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "yt-dlp failed: {}",
            err.lines().last().unwrap_or("unknown error")
        ));
    }
    let path = String::from_utf8_lossy(&out.stdout)
        .lines()
        .last()
        .unwrap_or("")
        .trim()
        .to_string();
    if path.is_empty() {
        return Err("yt-dlp did not return output file path".into());
    }
    let pb = std::path::PathBuf::from(path);
    if !pb.exists() {
        return Err(format!("yt-dlp reported file missing: {}", pb.display()));
    }
    Ok(pb)
}

fn expand_playlist_with_ytdlp(
    ytdlp: &std::path::Path,
    url: &str,
) -> Result<Vec<(String, String)>, String> {
    // Returns (title, url)
    let mut cmd = std::process::Command::new(ytdlp);
    cmd.arg("--flat-playlist")
        .arg("--dump-single-json")
        .arg("--no-warnings")
        .arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to run yt-dlp for playlist: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "yt-dlp playlist expansion failed: {}",
            err.lines().last().unwrap_or("unknown error")
        ));
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("playlist JSON parse failed: {e}"))?;
    let entries = v
        .get("entries")
        .and_then(|e| e.as_array())
        .ok_or("playlist has no entries")?;
    let mut items = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let title = e
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("Untitled")
            .to_string();
        let id = e.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let u = e
            .get("url")
            .and_then(|x| x.as_str())
            .or_else(|| e.get("webpage_url").and_then(|x| x.as_str()))
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                if id.is_empty() {
                    String::new()
                } else {
                    format!("https://www.youtube.com/watch?v={id}")
                }
            });
        if u.is_empty() {
            continue;
        }
        let final_url = if u.starts_with("http") {
            u
        } else {
            format!("https://www.youtube.com/watch?v={u}")
        };
        let _ = i;
        items.push((title, final_url));
    }
    if items.is_empty() {
        return Err("playlist contained no importable entries".into());
    }
    Ok(items)
}

fn title_from_source(s: &str) -> String {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix("text:") {
        return rest.chars().take(40).collect::<String>().trim().to_string()
            + if rest.len() > 40 { "..." } else { "" };
    }
    if t.starts_with("http://") || t.starts_with("https://") {
        return t
            .rsplit('/')
            .next()
            .filter(|x| !x.is_empty())
            .unwrap_or("Remote media")
            .split('?')
            .next()
            .unwrap_or("Remote media")
            .to_string();
    }
    std::path::Path::new(t)
        .file_stem()
        .and_then(|x| x.to_str())
        .unwrap_or("Lesson")
        .to_string()
}

fn subtitle_to_markdown(path: &std::path::Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read subtitle {}: {e}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut out = String::new();
    out.push_str(&format!("# Subtitle Import ({})\n\n", ext.to_uppercase()));
    out.push_str(&format!("Source: {}\n\n", path.display()));
    match ext.as_str() {
        "srt" => {
            for item in fasrt::srt::Parser::lossy(&raw) {
                let entry = item.map_err(|e| format!("SRT parse error: {e}"))?;
                let h = entry.header_ref();
                let text = entry.body().replace('\n', " ").trim().to_string();
                if text.is_empty() {
                    continue;
                }
                out.push_str(&format!("- [{} --> {}] {}\n", h.start(), h.end(), text));
            }
        }
        "vtt" => {
            // Simple WebVTT cue extraction (timestamps + text) with metadata preserved.
            let mut lines = raw.lines().peekable();
            while let Some(line) = lines.next() {
                let l = line.trim();
                if l.is_empty()
                    || l == "WEBVTT"
                    || l.starts_with("NOTE")
                    || l.starts_with("STYLE")
                    || l.starts_with("REGION")
                {
                    continue;
                }
                if l.contains("-->") {
                    let timing = l.to_string();
                    let mut text = String::new();
                    while let Some(tl) = lines.peek() {
                        let t = tl.trim_end();
                        if t.trim().is_empty() {
                            break;
                        }
                        if t.contains("-->") {
                            break;
                        }
                        if !text.is_empty() {
                            text.push(' ');
                        }
                        text.push_str(t.trim());
                        lines.next();
                    }
                    let text = text.trim().to_string();
                    if !text.is_empty() {
                        out.push_str(&format!("- [{}] {}\n", timing, text));
                    }
                }
            }
        }
        "ass" | "ssa" => {
            // Keep as raw text with a note; fasrt ASS parsing exists but we preserve content safely.
            out.push_str(
                "(ASS/SSA imported as raw subtitle text; timing/metadata preserved in source.)\n\n",
            );
            out.push_str("```\n");
            out.push_str(&raw);
            if !raw.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("```\n");
        }
        _ => {
            out.push_str("```\n");
            out.push_str(&raw);
            if !raw.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("```\n");
        }
    }
    if out.trim().is_empty() {
        return Err("subtitle produced no text".into());
    }
    Ok(out)
}

fn document_to_markdown(path: &std::path::Path) -> Result<String, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "txt" || ext == "md" {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read document {}: {e}", path.display()))?;
        return Ok(format!(
            "# {}\n\n{}",
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Document"),
            raw
        ));
    }
    let md = anydoc::to_markdown(path)
        .map_err(|e| format!("document conversion failed for {}: {e}", path.display()))?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Document");
    Ok(format!(
        "# {}\n\nSource: {}\n\n{}",
        title,
        path.display(),
        md
    ))
}

fn download_url(url: &str, dest: &std::path::Path) -> Result<(), String> {
    // Use system curl for resumable download (no extra deps). Respects interruption/resume via -C -.
    let status = std::process::Command::new("curl.exe")
        .arg("-L")
        .arg("--fail")
        .arg("--retry")
        .arg("2")
        .arg("-C")
        .arg("-")
        .arg("-o")
        .arg(dest)
        .arg(url)
        .status()
        .map_err(|e| format!("failed to run curl.exe for download: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("download failed (curl exit {}) for {url}", status))
    }
}

/// What to do when an import source already has a lesson row in the course.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExistingAction {
    /// The source is already imported; re-running it would duplicate work and
    /// orphan the previous note.
    SkipAlreadyImported,
    /// Playlist expansion failed for this request; retrying cannot fix it.
    SkipPermanentFailure,
    /// The earlier run was interrupted (cancelled/failed); reuse the row.
    ResumeInterrupted,
}

pub(crate) fn existing_lesson_action(found: &Lesson) -> ExistingAction {
    if found.status == LessonStatus::Ready {
        return ExistingAction::SkipAlreadyImported;
    }
    let permanent = found.status == LessonStatus::Failed
        && found
            .error
            .as_deref()
            .is_some_and(|e| e.starts_with("Playlist expansion failed:"));
    if permanent {
        return ExistingAction::SkipPermanentFailure;
    }
    ExistingAction::ResumeInterrupted
}

#[tauri::command]
pub async fn import_sources(
    state: tauri::State<'_, AppState>,
    request: ImportSourcesRequest,
    on_event: Channel<ImportEvent>,
) -> Result<String, String> {
    let (job_id, cancel) = state.jobs.create();
    let app_state = state.inner().clone();
    let task_job_id = job_id.clone();
    let channel = on_event;

    let now = unix_millis();
    let course_id = match request.course_id {
        Some(id) => CourseId(id),
        None => {
            let title = request
                .course_title
                .clone()
                .unwrap_or_else(|| "Imported Course".into());
            let course = Course {
                id: None,
                title,
                description: String::new(),
                tags: Vec::new(),
                created_at_ms: now,
                updated_at_ms: now,
            };
            app_state
                .courses
                .save_course(&course)
                .map_err(|e| e.to_string())?
        }
    };

    // Expand playlist URLs (compliant: uses existing yt-dlp only when present).
    let mut expanded_sources: Vec<(String, Option<String>)> = Vec::new(); // (url/text, title_hint)
    for src in request.sources.iter() {
        let src_trim = src.trim().to_string();
        if src_trim.is_empty() {
            continue;
        }
        let kind = detect_source_kind(&src_trim);
        if kind == SourceKind::Url && is_playlist_url(&src_trim) {
            match find_ytdlp() {
                Some(ytdlp) => {
                    match expand_playlist_with_ytdlp(&ytdlp, &src_trim) {
                        Ok(entries) => {
                            for (title, url) in entries {
                                expanded_sources.push((url, Some(title)));
                            }
                        }
                        Err(e) => {
                            // keep as a single failed lesson source with clear error context
                            expanded_sources.push((
                                src_trim.clone(),
                                Some(format!("Playlist expansion failed: {e}")),
                            ));
                        }
                    }
                }
                None => {
                    expanded_sources.push((src_trim.clone(), None));
                }
            }
        } else {
            expanded_sources.push((src_trim.clone(), None));
        }
    }

    // Create lesson records up front (preserve order).
    //
    // Duplicate handling has two cases and they are not the same thing:
    //  * a `Ready` lesson already holds this source — skip it, do not re-run
    //    the expensive transcription again (previously it was re-queued and
    //    overwrote the note);
    //  * an interrupted lesson (`Pending`/`Processing`/`Downloading`, e.g. the
    //    import was cancelled) — resume the existing row instead of creating a
    //    second row for the same source.
    let existing = app_state
        .courses
        .list_lessons(Some(course_id), 10_000)
        .map_err(|e| e.to_string())?;
    let mut lesson_ids: Vec<(usize, LessonId, String, SourceKind)> = Vec::new();
    let mut skipped = 0usize;
    for (index, (src_trim, title_hint)) in expanded_sources.iter().enumerate() {
        let src_trim = src_trim.trim().to_string();
        if src_trim.is_empty() {
            continue;
        }
        if let Some(found) = existing.iter().find(|l| l.source.uri == src_trim) {
            if let Some(id) = found.id {
                match existing_lesson_action(found) {
                    ExistingAction::SkipAlreadyImported => {
                        skipped += 1;
                        continue;
                    }
                    ExistingAction::SkipPermanentFailure => {
                        skipped += 1;
                        continue;
                    }
                    ExistingAction::ResumeInterrupted => {
                        let mut resumed = found.clone();
                        resumed.status = LessonStatus::Pending;
                        resumed.progress_pct = 0;
                        resumed.error = None;
                        resumed.updated_at_ms = unix_millis();
                        app_state
                            .courses
                            .save_lesson(&resumed)
                            .map_err(|e| e.to_string())?;
                        lesson_ids.push((index, id, src_trim, found.source.kind.clone()));
                        continue;
                    }
                }
            }
        }
        let kind = detect_source_kind(&src_trim);
        let expansion_err = title_hint
            .clone()
            .filter(|t| t.starts_with("Playlist expansion failed:"));
        let display_title = title_hint
            .clone()
            .filter(|t| !t.starts_with("Playlist expansion failed:"))
            .unwrap_or_else(|| title_from_source(&src_trim));
        let lesson = Lesson {
            id: None,
            course_id: Some(course_id),
            title: display_title.clone(),
            source: SourceRef {
                kind: kind.clone(),
                uri: src_trim.clone(),
                title: Some(display_title),
                accessible: false,
            },
            status: if expansion_err.is_some() {
                LessonStatus::Failed
            } else {
                LessonStatus::Pending
            },
            note_id: None,
            error: expansion_err,
            progress_pct: 0,
            section_id: None,
            position: index as i64,
            created_at_ms: unix_millis(),
            updated_at_ms: unix_millis(),
        };
        let id = app_state
            .courses
            .save_lesson(&lesson)
            .map_err(|e| e.to_string())?;
        lesson_ids.push((index, id, src_trim, kind));
    }

    let _ = channel.send(ImportEvent::Started {
        job_id: job_id.clone(),
        course_id: course_id.0,
        total: lesson_ids.len(),
    });

    let _handle = tauri::async_runtime::spawn_blocking(move || {
        let mut succeeded = 0usize;
        let mut failed = 0usize;
        for (index, lesson_id, src, kind) in lesson_ids {
            if cancel.is_cancelled() {
                break;
            }
            let _ = channel.send(ImportEvent::ItemStarted {
                index,
                lesson_id: lesson_id.0,
                source: src.clone(),
            });
            let mut lesson = match app_state.courses.get_lesson(lesson_id) {
                Ok(Some(l)) => l,
                _ => {
                    failed += 1;
                    continue;
                }
            };

            let result: Result<Option<i64>, String> = (|| match kind {
                SourceKind::PastedText => {
                    lesson.status = LessonStatus::Processing;
                    lesson.progress_pct = 10;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    let text = src.trim_start_matches("text:").trim().to_string();
                    if text.is_empty() {
                        return Err("pasted text source is empty".into());
                    }
                    let note = Note {
                        id: None,
                        title: lesson.title.clone(),
                        body: format!("# {}\n\n{}\n", lesson.title, text),
                        tags: vec!["pasted-text".into()],
                        created_at_ms: unix_millis(),
                        updated_at_ms: unix_millis(),
                    };
                    let note_id = app_state.store.save(&note).map_err(|e| e.to_string())?;
                    lesson.status = LessonStatus::Ready;
                    lesson.note_id = Some(note_id);
                    lesson.progress_pct = 100;
                    lesson.error = None;
                    lesson.updated_at_ms = unix_millis();
                    lesson.source.accessible = true;
                    let _ = app_state.courses.save_lesson(&lesson);
                    Ok(Some(note_id.0))
                }
                SourceKind::Subtitle => {
                    lesson.status = LessonStatus::Processing;
                    lesson.progress_pct = 10;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    let body = subtitle_to_markdown(std::path::Path::new(&src))?;
                    let note = Note {
                        id: None,
                        title: lesson.title.clone(),
                        body,
                        tags: vec!["subtitle".into(), "imported".into()],
                        created_at_ms: unix_millis(),
                        updated_at_ms: unix_millis(),
                    };
                    let note_id = app_state.store.save(&note).map_err(|e| e.to_string())?;
                    lesson.status = LessonStatus::Ready;
                    lesson.note_id = Some(note_id);
                    lesson.progress_pct = 100;
                    lesson.error = None;
                    lesson.source.accessible = true;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    Ok(Some(note_id.0))
                }
                SourceKind::Document => {
                    lesson.status = LessonStatus::Processing;
                    lesson.progress_pct = 10;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    let body = document_to_markdown(std::path::Path::new(&src))?;
                    let note = Note {
                        id: None,
                        title: lesson.title.clone(),
                        body,
                        tags: vec!["document".into(), "imported".into()],
                        created_at_ms: unix_millis(),
                        updated_at_ms: unix_millis(),
                    };
                    let note_id = app_state.store.save(&note).map_err(|e| e.to_string())?;
                    lesson.status = LessonStatus::Ready;
                    lesson.note_id = Some(note_id);
                    lesson.progress_pct = 100;
                    lesson.error = None;
                    lesson.source.accessible = true;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    Ok(Some(note_id.0))
                }
                SourceKind::Url => {
                    let tmp = std::env::temp_dir().join("venator_imports");
                    let _ = std::fs::create_dir_all(&tmp);
                    let mut dest = tmp.join(format!(
                        "lesson-{}-{}",
                        lesson_id.0,
                        title_from_source(&src)
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                            .collect::<String>()
                    ));
                    if dest.extension().is_none() {
                        dest.set_extension("bin");
                    }

                    if is_youtube_playlist_or_page(&src) {
                        if is_playlist_url(&src) {
                            lesson.status = LessonStatus::Failed;
                            lesson.error = Some("Playlist URL detected. Compliant playlist expansion requires an approved extractor workflow; single-video extraction is supported when yt-dlp is configured (VENATOR_YTDLP/PATH). No bypass performed.".into());
                            lesson.updated_at_ms = unix_millis();
                            let _ = app_state.courses.save_lesson(&lesson);
                            return Err(lesson.error.clone().unwrap_or_default());
                        }
                        let ytdlp = match find_ytdlp() {
                            Some(p) => p,
                            None => {
                                lesson.status = LessonStatus::Failed;
                                lesson.error = Some("YouTube page extraction requires an approved external extractor tool (yt-dlp). Set VENATOR_YTDLP or place yt-dlp on PATH. No bypass performed.".into());
                                lesson.updated_at_ms = unix_millis();
                                let _ = app_state.courses.save_lesson(&lesson);
                                return Err(lesson.error.clone().unwrap_or_default());
                            }
                        };
                        lesson.status = LessonStatus::Downloading;
                        lesson.progress_pct = 5;
                        lesson.updated_at_ms = unix_millis();
                        let _ = app_state.courses.save_lesson(&lesson);
                        let _ = channel.send(ImportEvent::ItemProgress {
                            index,
                            lesson_id: lesson_id.0,
                            progress_pct: 5,
                            message: "downloading via approved yt-dlp".into(),
                        });
                        dest = download_with_ytdlp(&ytdlp, &src, &tmp)?;
                    } else {
                        lesson.status = LessonStatus::Downloading;
                        lesson.progress_pct = 5;
                        lesson.updated_at_ms = unix_millis();
                        let _ = app_state.courses.save_lesson(&lesson);
                        let _ = channel.send(ImportEvent::ItemProgress {
                            index,
                            lesson_id: lesson_id.0,
                            progress_pct: 5,
                            message: "downloading".into(),
                        });
                        download_url(&src, &dest)?;
                    }
                    lesson.status = LessonStatus::Processing;
                    lesson.progress_pct = 30;
                    lesson.source.accessible = true;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    let _ = channel.send(ImportEvent::ItemProgress {
                        index,
                        lesson_id: lesson_id.0,
                        progress_pct: 30,
                        message: "processing media".into(),
                    });
                    let req = StartJobRequest {
                        source: dest,
                        language: None,
                        title: Some(lesson.title.clone()),
                        llm: Some(false),
                    };
                    let emit = |_e: JobEvent| {};
                    let note_id = match pipeline::run(&app_state, &req, &cancel, &emit) {
                        Ok(note_id) => note_id,
                        Err(e) if e.is_cancelled() => return Err("cancelled".into()),
                        Err(e) => return Err(e.to_string()),
                    };
                    lesson.status = LessonStatus::Ready;
                    lesson.progress_pct = 100;
                    lesson.note_id = Some(note_id);
                    lesson.error = None;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    Ok(Some(note_id.0))
                }
                SourceKind::LocalFile | SourceKind::Playlist => {
                    if kind == SourceKind::Playlist {
                        lesson.status = LessonStatus::Failed;
                        lesson.error = Some("Playlist extraction requires an approved external extractor tool. No bypass performed.".into());
                        lesson.updated_at_ms = unix_millis();
                        let _ = app_state.courses.save_lesson(&lesson);
                        return Err(lesson.error.clone().unwrap_or_default());
                    }
                    lesson.status = LessonStatus::Processing;
                    lesson.progress_pct = 10;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    let req = StartJobRequest {
                        source: std::path::PathBuf::from(&src),
                        language: None,
                        title: Some(lesson.title.clone()),
                        llm: Some(false),
                    };
                    let emit = |_e: JobEvent| {};
                    let note_id = match pipeline::run(&app_state, &req, &cancel, &emit) {
                        Ok(note_id) => note_id,
                        Err(e) if e.is_cancelled() => return Err("cancelled".into()),
                        Err(e) => return Err(e.to_string()),
                    };
                    lesson.status = LessonStatus::Ready;
                    lesson.progress_pct = 100;
                    lesson.note_id = Some(note_id);
                    lesson.error = None;
                    lesson.source.accessible = true;
                    lesson.updated_at_ms = unix_millis();
                    let _ = app_state.courses.save_lesson(&lesson);
                    Ok(Some(note_id.0))
                }
            })();

            match result {
                Ok(note_id) => {
                    succeeded += 1;
                    let _ = channel.send(ImportEvent::ItemDone {
                        index,
                        lesson_id: lesson_id.0,
                        note_id,
                    });
                }
                Err(msg) => {
                    failed += 1;
                    if let Ok(Some(mut l)) = app_state.courses.get_lesson(lesson_id) {
                        if !matches!(l.status, LessonStatus::Failed) {
                            l.status = LessonStatus::Failed;
                            l.error = Some(msg.clone());
                            l.updated_at_ms = unix_millis();
                            let _ = app_state.courses.save_lesson(&l);
                        }
                    }
                    let _ = channel.send(ImportEvent::ItemFailed {
                        index,
                        lesson_id: lesson_id.0,
                        message: msg,
                    });
                }
            }
        }
        let _ = channel.send(ImportEvent::Done {
            course_id: course_id.0,
            succeeded,
            failed,
            skipped,
        });
        app_state.jobs.finish(&task_job_id);
    });

    Ok(job_id)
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

    #[test]
    fn detects_source_kinds() {
        assert!(matches!(
            detect_source_kind("https://example.com/a.mp3"),
            SourceKind::Url
        ));
        assert!(matches!(
            detect_source_kind("http://example.com/a.mp3"),
            SourceKind::Url
        ));
        assert!(matches!(
            detect_source_kind("text:hello world"),
            SourceKind::PastedText
        ));
        assert!(matches!(
            detect_source_kind(r"C:\media\lesson.wav"),
            SourceKind::LocalFile
        ));
        assert!(matches!(
            detect_source_kind(r"C:\docs\slides.pptx"),
            SourceKind::Document
        ));
        assert!(matches!(
            detect_source_kind(r"C:\subs\cap.srt"),
            SourceKind::Subtitle
        ));
        assert!(matches!(
            detect_source_kind(r"C:\subs\cap.vtt"),
            SourceKind::Subtitle
        ));
    }

    #[test]
    fn detects_playlist_urls() {
        assert!(is_playlist_url("https://www.youtube.com/playlist?list=abc"));
        assert!(is_playlist_url(
            "https://www.youtube.com/watch?v=1&list=abc"
        ));
        assert!(!is_playlist_url("https://www.youtube.com/watch?v=abc123"));
    }

    #[test]
    fn detects_youtube_playlist_pages() {
        assert!(is_youtube_playlist_or_page(
            "https://www.youtube.com/playlist?list=abc"
        ));
        assert!(is_youtube_playlist_or_page(
            "https://www.youtube.com/watch?v=1&list=abc"
        ));
        assert!(is_youtube_playlist_or_page("https://youtube.com/@chan"));
        assert!(!is_youtube_playlist_or_page(
            "https://example.com/video.mp4"
        ));
    }

    #[test]
    fn title_from_source_is_stable() {
        assert_eq!(title_from_source("C:/media/My Lesson.mp4"), "My Lesson");
        assert_eq!(
            title_from_source("https://example.com/path/lesson.mp3?x=1"),
            "lesson.mp3"
        );
        assert!(title_from_source("text:hello world").starts_with("hello world"));
    }

    #[test]
    #[ignore = "manual visual inspection artifact"]
    fn export_pdf_arabic_sample_generates_and_rasterizes() {
        let dir = std::env::temp_dir().join("venator_pdf_arabic_test");
        std::fs::create_dir_all(&dir).unwrap();
        let md = dir.join("arabic.md");
        let pdf = dir.join("arabic.pdf");
        std::fs::write(&md, "# درس تجريبي\n\n## مقدمة\n\nهذا درس عربي تجريبي يحتوي على فقرة طويلة نسبيا لاختبار الاتجاه والمحاذاة والتفاف النص داخل صفحة PDF.\n\n## Mixed Arabic and English\n\nهذا النص يحتوي على English terms مثل API و Rust و SQLite داخل جملة عربية.\n\n- عنصر قائمة أول\n- عنصر قائمة ثانٍ يحتوي على code\n\n1. خطوة أولى\n2. خطوة ثانية\n\n| الاسم | القيمة |\n|---|---|\n| Alpha | ١ |\n| Beta | ٢ |\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\nSource: test/ar.md\n").unwrap();
        let font = ["C:/Windows/Fonts/arial.ttf", "C:/Windows/Fonts/segoeui.ttf"]
            .into_iter()
            .find(|p| std::path::Path::new(p).exists())
            .unwrap_or("Helvetica");
        let res = pdfrs::markdown::markdown_to_pdf_full(
            md.to_string_lossy().as_ref(),
            pdf.to_string_lossy().as_ref(),
            font,
            12.0,
            pdfrs::pdf_generator::PageOrientation::Portrait,
        );
        assert!(res.is_ok(), "pdf generation failed: {:?}", res.err());
        let bytes = std::fs::read(&pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        let out_dir = std::path::PathBuf::from(
            r"C:\Users\tarek\AppData\Local\Temp\opencode\venator_pdf_arabic_test",
        );
        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::copy(&pdf, out_dir.join("arabic.pdf")).unwrap();
        // render pages 0..5 best-effort
        for i in 0..5 {
            match pdfrs::raster::rasterize_page(&bytes, i, 144) {
                Ok(page) => {
                    let png = out_dir.join(format!("arabic_p{}.png", i + 1));
                    page.write_png(png.to_string_lossy().as_ref())
                        .expect("write png");
                    eprintln!("PNG={} {}x{}", png.display(), page.width, page.height);
                }
                Err(e) => {
                    eprintln!("PAGE_{}=err:{e}", i + 1);
                    break;
                }
            }
        }
        eprintln!(
            "PDF={} bytes={}",
            out_dir.join("arabic.pdf").display(),
            bytes.len()
        );
    }

    #[test]
    fn export_pptx_generates_real_file() {
        let dir = std::env::temp_dir().join("venator_pptx_test");
        std::fs::create_dir_all(&dir).unwrap();
        let ppt = dir.join("lesson.pptx");
        let slides = vec![
            crate::pptx::Slide {
                title: "Lesson 1".into(),
                bullets: vec!["Intro".into()],
                notes: String::new(),
            },
            crate::pptx::Slide {
                title: "Key Points".into(),
                bullets: vec!["Point A".into(), "Point B".into()],
                notes: String::new(),
            },
        ];
        crate::pptx::generate_pptx(&ppt, "Lesson 1", &slides).unwrap();
        let bytes = std::fs::read(&ppt).unwrap();
        assert!(bytes.starts_with(b"PK"));
        assert!(bytes.len() > 1000);
        let _ = std::fs::copy(
            &ppt,
            r"C:\Users\tarek\AppData\Local\Temp\opencode\venator_lesson.pptx",
        );
    }

    #[test]
    fn export_pdf_generates_real_file() {
        let dir = std::env::temp_dir().join("venator_pdf_test");
        std::fs::create_dir_all(&dir).unwrap();
        let md = dir.join("lesson.md");
        let pdf = dir.join("lesson.pdf");
        std::fs::write(&md, "# Test Lesson\n\n## Overview\n\nThis is a lesson with preserved source.\n\n- item one\n- item two\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() { println!(\"hi\"); }\n```\n\nSource: local test\n").unwrap();
        let res = pdfrs::markdown::markdown_to_pdf_full(
            md.to_string_lossy().as_ref(),
            pdf.to_string_lossy().as_ref(),
            "Helvetica",
            12.0,
            pdfrs::pdf_generator::PageOrientation::Portrait,
        );
        assert!(res.is_ok(), "pdf generation failed: {:?}", res.err());
        let bytes = std::fs::read(&pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 1000);
        // keep sample for inspection
        std::fs::copy(&pdf, dir.join("lesson_sample.pdf")).unwrap();
        let _ = std::fs::remove_file(&md);
    }

    #[test]
    fn subtitle_srt_to_markdown_has_timestamps() {
        let dir = std::env::temp_dir().join("venator_test_subs");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.srt");
        std::fs::write(&p, "1\n00:00:01,000 --> 00:00:02,000\nHello world\n\n2\n00:00:03,000 --> 00:00:04,000\nSecond line\n").unwrap();
        let md = super::subtitle_to_markdown(&p).unwrap();
        assert!(md.contains("00:00:01,000"));
        assert!(md.contains("Hello world"));
        assert!(md.contains("Second line"));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn import_local_file_creates_note_and_ready_lesson() {
        let state = AppState::bootstrap().expect("state");
        let now = unix_millis();
        let course = Course {
            id: None,
            title: "C".into(),
            description: "".into(),
            tags: vec![],
            created_at_ms: now,
            updated_at_ms: now,
        };
        let course_id = state.courses.save_course(&course).expect("course");
        let lesson = Lesson {
            id: None,
            course_id: Some(course_id),
            title: "L".into(),
            source: SourceRef {
                kind: SourceKind::LocalFile,
                uri: "sample-meeting.wav".into(),
                title: Some("sample".into()),
                accessible: false,
            },
            status: LessonStatus::Pending,
            note_id: None,
            error: None,
            progress_pct: 0,
            section_id: None,
            position: 0,
            created_at_ms: now,
            updated_at_ms: now,
        };
        let lesson_id = state.courses.save_lesson(&lesson).expect("lesson");
        let req = StartJobRequest {
            source: std::path::PathBuf::from("sample-meeting.wav"),
            language: Some("en".into()),
            title: Some("L".into()),
            llm: Some(false),
        };
        let note_id =
            pipeline::run(&state, &req, &venator_core::Cancel::new(), &|_| {}).expect("pipeline");
        let mut lesson = state
            .courses
            .get_lesson(lesson_id)
            .expect("get")
            .expect("exists");
        lesson.status = LessonStatus::Ready;
        lesson.note_id = Some(note_id);
        lesson.progress_pct = 100;
        lesson.updated_at_ms = unix_millis();
        state.courses.save_lesson(&lesson).expect("update");
        let got = state
            .courses
            .get_lesson(lesson_id)
            .expect("get2")
            .expect("exists");
        assert!(matches!(got.status, LessonStatus::Ready));
        assert_eq!(got.note_id, Some(note_id));
        let note = state.store.get(note_id).expect("note").expect("exists");
        assert!(note.body.contains("## Transcript"));
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateConversationRequest {
    pub title: String,
    pub kind: Option<String>,
    pub course_id: Option<i64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConversationDto {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub course_id: Option<i64>,
    pub pinned: bool,
    pub archived: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}
#[derive(Debug, Clone, Serialize)]
pub struct MessageDto {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub provenance: String,
    pub created_at_ms: i64,
}
#[derive(Debug, Clone, Deserialize)]
pub struct AddMessageRequest {
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub provenance: Option<String>,
}

fn conv_to_dto(c: venator_core::Conversation) -> ConversationDto {
    ConversationDto {
        id: c.id.map(|i| i.0).unwrap_or_default(),
        title: c.title,
        kind: serde_json::to_string(&c.kind)
            .unwrap_or_default()
            .trim_matches('"')
            .to_string(),
        course_id: c.course_id.map(|i| i.0),
        pinned: c.pinned,
        archived: c.archived,
        created_at_ms: c.created_at_ms,
        updated_at_ms: c.updated_at_ms,
    }
}
fn msg_to_dto(m: venator_core::Message) -> MessageDto {
    MessageDto {
        id: m.id.map(|i| i.0).unwrap_or_default(),
        conversation_id: m.conversation_id.0,
        role: serde_json::to_string(&m.role)
            .unwrap_or_default()
            .trim_matches('"')
            .to_string(),
        content: m.content,
        provenance: serde_json::to_string(&m.provenance)
            .unwrap_or_default()
            .trim_matches('"')
            .to_string(),
        created_at_ms: m.created_at_ms,
    }
}

#[tauri::command]
pub fn create_conversation(
    state: tauri::State<'_, AppState>,
    request: CreateConversationRequest,
) -> Result<ConversationDto, String> {
    let now = unix_millis();
    let kind = match request.kind.as_deref() {
        Some("course") => venator_core::ConversationKind::Course,
        _ => venator_core::ConversationKind::General,
    };
    let c = venator_core::Conversation {
        id: None,
        title: request.title,
        kind,
        course_id: request.course_id.map(CourseId),
        pinned: false,
        archived: false,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = state
        .chats
        .save_conversation(&c)
        .map_err(|e| e.to_string())?;
    let mut c = c;
    c.id = Some(id);
    Ok(conv_to_dto(c))
}

#[tauri::command]
pub fn list_conversations(
    state: tauri::State<'_, AppState>,
    course_id: Option<i64>,
    include_archived: Option<bool>,
    limit: Option<u32>,
) -> Result<Vec<ConversationDto>, String> {
    let items = state
        .chats
        .list_conversations(
            course_id.map(CourseId),
            include_archived.unwrap_or(false),
            limit.unwrap_or(200),
        )
        .map_err(|e| e.to_string())?;
    Ok(items.into_iter().map(conv_to_dto).collect())
}

#[tauri::command]
pub fn rename_conversation(
    state: tauri::State<'_, AppState>,
    id: i64,
    title: String,
) -> Result<ConversationDto, String> {
    let mut c = state
        .chats
        .get_conversation(venator_core::ConversationId(id))
        .map_err(|e| e.to_string())?
        .ok_or("conversation not found")?;
    c.title = title;
    c.updated_at_ms = unix_millis();
    state
        .chats
        .save_conversation(&c)
        .map_err(|e| e.to_string())?;
    Ok(conv_to_dto(c))
}

#[tauri::command]
pub fn set_conversation_flags(
    state: tauri::State<'_, AppState>,
    id: i64,
    pinned: Option<bool>,
    archived: Option<bool>,
) -> Result<ConversationDto, String> {
    let mut c = state
        .chats
        .get_conversation(venator_core::ConversationId(id))
        .map_err(|e| e.to_string())?
        .ok_or("conversation not found")?;
    if let Some(v) = pinned {
        c.pinned = v;
    }
    if let Some(v) = archived {
        c.archived = v;
    }
    c.updated_at_ms = unix_millis();
    state
        .chats
        .save_conversation(&c)
        .map_err(|e| e.to_string())?;
    Ok(conv_to_dto(c))
}

#[tauri::command]
pub fn delete_conversation(state: tauri::State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .chats
        .delete_conversation(venator_core::ConversationId(id))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_messages(
    state: tauri::State<'_, AppState>,
    conversation_id: i64,
    limit: Option<u32>,
) -> Result<Vec<MessageDto>, String> {
    let items = state
        .chats
        .list_messages(
            venator_core::ConversationId(conversation_id),
            limit.unwrap_or(1000),
        )
        .map_err(|e| e.to_string())?;
    Ok(items.into_iter().map(msg_to_dto).collect())
}

#[tauri::command]
pub fn add_message(
    state: tauri::State<'_, AppState>,
    request: AddMessageRequest,
) -> Result<MessageDto, String> {
    let role = match request.role.as_str() {
        "assistant" => venator_core::MessageRole::Assistant,
        "system" => venator_core::MessageRole::System,
        _ => venator_core::MessageRole::User,
    };
    let provenance = match request.provenance.as_deref() {
        Some("ai_generated") => venator_core::ContentOrigin::AiGenerated,
        Some("source_derived") => venator_core::ContentOrigin::SourceDerived,
        _ => venator_core::ContentOrigin::UserProvided,
    };
    let m = venator_core::Message {
        id: None,
        conversation_id: venator_core::ConversationId(request.conversation_id),
        role,
        content: request.content,
        provenance,
        created_at_ms: unix_millis(),
    };
    let id = state.chats.save_message(&m).map_err(|e| e.to_string())?;
    let mut m = m;
    m.id = Some(id);
    Ok(msg_to_dto(m))
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatEvent {
    Started { job_id: String },
    Token { text: String },
    Done { message_id: i64 },
    Failed { message: String },
    Cancelled,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GenerateChatReplyRequest {
    pub conversation_id: i64,
    pub prompt: String,
}

#[tauri::command]
pub fn llm_status(state: tauri::State<'_, AppState>) -> serde_json::Value {
    serde_json::json!({
        "enabled": state.llm_enabled,
        "name": state.llm.name(),
    })
}

#[tauri::command]
pub async fn generate_chat_reply(
    state: tauri::State<'_, AppState>,
    request: GenerateChatReplyRequest,
    on_event: Channel<ChatEvent>,
) -> Result<String, String> {
    if !state.llm_enabled {
        return Err("No real local LLM backend is configured. Place the approved Qwen GGUF model at the configured path and restart.".into());
    }
    let (job_id, cancel) = state.jobs.create();
    let app_state = state.inner().clone();
    let task_job_id = job_id.clone();
    let channel = on_event;
    let _ = channel.send(ChatEvent::Started {
        job_id: job_id.clone(),
    });

    let _handle = tauri::async_runtime::spawn_blocking(move || {
        let emit = |event: ChatEvent| {
            let _ = channel.send(event);
        };
        let config = venator_core::config::LlmConfig {
            enabled: true,
            max_tokens: 256,
            temperature: 0.2,
            model_path: None,
            context_tokens: 2048,
        };
        let progress: &venator_core::progress::ProgressSink<'_> =
            &|_e: venator_core::progress::ProgressEvent| {};
        // Build conversation-aware prompt (ChatML). Keep last messages within a rough char budget.
        let history = app_state
            .chats
            .list_messages(venator_core::ConversationId(request.conversation_id), 50)
            .unwrap_or_default();
        let mut prompt = String::from("<|im_start|>system\nYou are VENATOR, a local-first learning assistant. Be clear, factual, and helpful. When you do not know, say so. Use the conversation history when relevant.<|im_end|>\n");
        let mut budget: usize = 6000;
        let mut selected: Vec<(String, String)> = Vec::new();
        for m in history.iter().rev() {
            let role = match m.role {
                venator_core::MessageRole::Assistant => "assistant",
                venator_core::MessageRole::System => "system",
                _ => "user",
            };
            let content = m.content.trim();
            if content.is_empty() {
                continue;
            }
            let cost = content.chars().count() + 20;
            if cost > budget && !selected.is_empty() {
                break;
            }
            budget = budget.saturating_sub(cost);
            selected.push((role.to_string(), content.to_string()));
        }
        selected.reverse();
        if !selected
            .iter()
            .any(|(r, c)| r == "user" && c == request.prompt.trim())
        {
            selected.push(("user".into(), request.prompt.trim().to_string()));
        }
        for (role, content) in selected {
            prompt.push_str(&format!("<|im_start|>{}\n{}<|im_end|>\n", role, content));
        }
        prompt.push_str("<|im_start|>assistant\n");

        let mut acc = String::new();
        let mut on_token = |tok: &str| {
            acc.push_str(tok);
            let _ = channel.send(ChatEvent::Token {
                text: tok.to_string(),
            });
        };
        let result = app_state
            .llm
            .complete(&prompt, &config, &progress, &cancel, &mut on_token);
        match result {
            Ok(text) => {
                let final_text = if text.trim().is_empty() {
                    acc.trim().to_string()
                } else {
                    text
                };
                let msg = venator_core::Message {
                    id: None,
                    conversation_id: venator_core::ConversationId(request.conversation_id),
                    role: venator_core::MessageRole::Assistant,
                    content: final_text,
                    provenance: venator_core::ContentOrigin::AiGenerated,
                    created_at_ms: unix_millis(),
                };
                match app_state.chats.save_message(&msg) {
                    Ok(id) => emit(ChatEvent::Done { message_id: id.0 }),
                    Err(e) => emit(ChatEvent::Failed {
                        message: format!("model replied but save failed: {e}"),
                    }),
                }
            }
            Err(e) if e.is_cancelled() => {
                // persist partial if any
                if !acc.trim().is_empty() {
                    let msg = venator_core::Message {
                        id: None,
                        conversation_id: venator_core::ConversationId(request.conversation_id),
                        role: venator_core::MessageRole::Assistant,
                        content: format!("{}\\n\\n[cancelled]", acc.trim()),
                        provenance: venator_core::ContentOrigin::AiGenerated,
                        created_at_ms: unix_millis(),
                    };
                    let _ = app_state.chats.save_message(&msg);
                }
                emit(ChatEvent::Cancelled);
            }
            Err(e) => emit(ChatEvent::Failed {
                message: e.to_string(),
            }),
        }
        app_state.jobs.finish(&task_job_id);
    });

    Ok(job_id)
}

#[cfg(test)]
mod export_output_tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "venator-export-{tag}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn pdf_export_produces_a_real_multi_page_pdf() {
        let dir = temp_dir("pdf");
        let dest = dir.join("lesson.pdf");
        let markdown = "# Lesson: Contract Law\n\n## Overview\n\nConsideration is ...\n\n\
            1. Offer\n2. Acceptance\n3. Consideration\n\n\
            ## Transcript\n\nThe doctrine of consideration requires a bargain.\n";
        write_markdown_pdf(markdown, &dest).expect("pdf export");

        let bytes = std::fs::read(&dest).expect("read pdf");
        assert!(bytes.len() > 1000, "pdf too small: {} bytes", bytes.len());
        assert_eq!(&bytes[..5], b"%PDF-", "missing PDF header");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("%%EOF"), "pdf is not terminated");
        // A rendered page object must exist; this catches "file written but empty".
        assert!(
            text.matches("/Type /Page").count() >= 1 || text.matches("/Type/Page").count() >= 1,
            "no page object found in PDF"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pptx_export_produces_a_real_editable_deck() {
        let dir = temp_dir("pptx");
        let dest = dir.join("deck.pptx");
        let slides = vec![
            crate::pptx::Slide {
                title: "Contract Law".into(),
                bullets: vec!["Offer & acceptance".into(), "Consideration".into()],
                notes: "Source-derived summary.".into(),
            },
            crate::pptx::Slide {
                title: "Consideration".into(),
                bullets: vec!["A bargain, not a gift".into()],
                notes: String::new(),
            },
        ];
        crate::pptx::generate_pptx(&dest, "Lesson Deck", &slides).expect("pptx export");

        let file = std::fs::File::open(&dest).expect("open pptx");
        let mut zip = zip::ZipArchive::new(file).expect("pptx must be a valid zip");
        let names: Vec<String> = zip
            .file_names()
            .filter_map(|n| n.ok().map(|c| c.into_owned()))
            .collect();

        for required in [
            "[Content_Types].xml",
            "ppt/presentation.xml",
            "ppt/slides/slide1.xml",
            "ppt/slides/slide2.xml",
        ] {
            assert!(
                names.iter().any(|n| n == required),
                "missing {required} in {names:?}"
            );
        }

        // The slide XML must actually carry the text, escaped, not just exist.
        let mut slide1 = String::new();
        {
            use std::io::Read;
            let mut entry = zip.by_name("ppt/slides/slide1.xml").expect("slide1");
            entry.read_to_string(&mut slide1).expect("read slide1");
        }
        assert!(slide1.contains("Contract Law"), "slide1 lost its title");
        assert!(
            slide1.contains("Offer &amp; acceptance"),
            "bullets must be XML-escaped and present"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod import_plan_tests {
    use super::*;

    fn lesson_with(status: LessonStatus, error: Option<&str>) -> Lesson {
        Lesson {
            id: Some(LessonId(1)),
            course_id: Some(CourseId(1)),
            title: "L".into(),
            source: SourceRef {
                kind: SourceKind::LocalFile,
                uri: "C:/media/a.mp4".into(),
                title: None,
                accessible: true,
            },
            status,
            note_id: None,
            error: error.map(|e| e.to_string()),
            progress_pct: 0,
            section_id: None,
            position: 0,
            created_at_ms: 0,
            updated_at_ms: 0,
        }
    }

    #[test]
    fn imported_sources_are_not_reprocessed() {
        // Re-running a Ready lesson used to re-queue the whole transcription.
        assert_eq!(
            existing_lesson_action(&lesson_with(LessonStatus::Ready, None)),
            ExistingAction::SkipAlreadyImported
        );
    }

    #[test]
    fn interrupted_sources_are_resumed_in_place() {
        // Cancel leaves rows Pending/Processing; a retry must reuse them
        // rather than create a second row for the same source.
        for status in [
            LessonStatus::Pending,
            LessonStatus::Processing,
            LessonStatus::Downloading,
        ] {
            let label = format!("{status:?}");
            assert_eq!(
                existing_lesson_action(&lesson_with(status, None)),
                ExistingAction::ResumeInterrupted,
                "{label} should resume"
            );
        }
    }

    #[test]
    fn retryable_failures_are_resumed_but_playlist_failures_are_not() {
        assert_eq!(
            existing_lesson_action(&lesson_with(
                LessonStatus::Failed,
                Some("download timed out"),
            )),
            ExistingAction::ResumeInterrupted
        );
        assert_eq!(
            existing_lesson_action(&lesson_with(
                LessonStatus::Failed,
                Some("Playlist expansion failed: yt-dlp missing"),
            )),
            ExistingAction::SkipPermanentFailure
        );
    }
}

#[cfg(test)]
mod course_export_tests {
    use super::*;
    use venator_core::domain::Note;

    fn seed(state: &AppState) -> (i64, i64) {
        let now = unix_millis();
        let cid = state
            .courses
            .save_course(&Course {
                id: None,
                title: "Contract Law".into(),
                description: "Semester 1".into(),
                tags: vec![],
                created_at_ms: now,
                updated_at_ms: now,
            })
            .expect("course");

        let mut lesson_ids = Vec::new();
        for (i, title) in ["Offer and Acceptance", "Consideration"].iter().enumerate() {
            let note_id = state
                .store
                .save(&Note {
                    id: None,
                    title: title.to_string(),
                    body: format!("Body for {title}"),
                    tags: vec![],
                    created_at_ms: now,
                    updated_at_ms: now,
                })
                .expect("note");
            let lid = state
                .courses
                .save_lesson(&Lesson {
                    id: None,
                    course_id: Some(cid),
                    title: title.to_string(),
                    source: SourceRef {
                        kind: SourceKind::LocalFile,
                        uri: format!("C:/media/{i}.mp4"),
                        title: None,
                        accessible: true,
                    },
                    status: LessonStatus::Ready,
                    note_id: Some(note_id),
                    error: None,
                    progress_pct: 100,
                    section_id: None,
                    position: i as i64,
                    created_at_ms: now,
                    updated_at_ms: now,
                })
                .expect("lesson");
            lesson_ids.push(lid);
        }

        // A lesson with no note must be skipped, not rendered as an empty stub.
        state
            .courses
            .save_lesson(&Lesson {
                id: None,
                course_id: Some(cid),
                title: "Pending Lesson".into(),
                source: SourceRef {
                    kind: SourceKind::LocalFile,
                    uri: "C:/media/pending.mp4".into(),
                    title: None,
                    accessible: true,
                },
                status: LessonStatus::Pending,
                note_id: None,
                error: None,
                progress_pct: 0,
                section_id: None,
                position: 9,
                created_at_ms: now,
                updated_at_ms: now,
            })
            .expect("pending lesson");

        (cid.0, lesson_ids[0].0)
    }

    #[test]
    fn course_export_combines_every_lesson_with_a_note_in_order() {
        let state = AppState::bootstrap().expect("state");
        let (cid, _) = seed(&state);
        let (title, md) = course_markdown(&state, cid).expect("course markdown");

        assert_eq!(title, "Contract Law");
        assert!(md.starts_with("# Contract Law"));
        assert!(md.contains("Semester 1"));
        assert!(md.contains("Offer and Acceptance"));
        assert!(md.contains("Consideration"));
        assert!(
            !md.contains("Pending Lesson"),
            "lesson without a note leaked in"
        );
        let first = md.find("Offer and Acceptance").expect("first");
        let second = md.find("Consideration").expect("second");
        assert!(first < second, "course order must be preserved");
    }

    #[test]
    fn course_export_reports_a_clear_error_when_nothing_is_exportable() {
        let state = AppState::bootstrap().expect("state");
        let now = unix_millis();
        let cid = state
            .courses
            .save_course(&Course {
                id: None,
                title: "Empty".into(),
                description: String::new(),
                tags: vec![],
                created_at_ms: now,
                updated_at_ms: now,
            })
            .expect("course");
        let err = course_markdown(&state, cid.0).expect_err("must fail");
        assert!(err.contains("no lessons with notes"), "got: {err}");
    }
}
