//! Tauri desktop shell for Project Venator.

pub mod commands;
pub mod jobs;
pub mod pipeline;
pub mod state;

use tauri::Manager;

/// Build and run the desktop application.
pub fn run() {
    venator_core::telemetry::init_tracing();

    tauri::Builder::default()
        .setup(|app| {
            let state = state::AppState::bootstrap()?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_job,
            commands::cancel_job
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Venator desktop shell");
}
