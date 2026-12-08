//! Tauri desktop shell for Project Venator.

pub mod commands;
pub mod jobs;
pub mod pipeline;
pub mod pptx;
pub mod state;

use tauri::Manager;

/// Build and run the desktop application.
pub fn run() {
    venator_core::telemetry::init_tracing();

    tauri::Builder::default()
        .setup(|app| {
            let state = state::AppState::bootstrap_persistent()?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_job,
            commands::cancel_job,
            commands::list_notes,
            commands::get_note,
            commands::search_notes,
            commands::delete_note,
            commands::export_note,
            commands::create_course,
            commands::list_courses,
            commands::list_lessons,
            commands::import_sources,
            commands::create_conversation,
            commands::list_conversations,
            commands::rename_conversation,
            commands::set_conversation_flags,
            commands::delete_conversation,
            commands::list_messages,
            commands::add_message,
            commands::llm_status,
            commands::generate_chat_reply,
            commands::get_lesson_markdown,
            commands::generate_lesson_artifact,
            commands::get_latest_lesson_artifact,
            commands::enrich_lesson_with_ai,
            commands::export_pdf,
            commands::export_pptx,
            commands::save_section,
            commands::list_sections,
            commands::delete_section,
            commands::save_topic,
            commands::list_topics,
            commands::delete_topic,
            commands::move_lesson,
            commands::search_content,
            commands::save_study_item,
            commands::list_study_items,
            commands::set_lesson_progress,
            commands::get_lesson_progress_cmd,
            commands::generate_quiz_from_note
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Venator desktop shell");
}
