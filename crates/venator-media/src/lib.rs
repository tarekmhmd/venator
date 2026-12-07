//! Media, VAD and export adapters.
//!
//! The real engines (ffmpeg sidecar, WebRTC/Silero VAD, PDF/DOCX writers) are
//! not linked yet. Every trait has a pure-Rust mock so the rest of the
//! workspace compiles and tests without native toolchains.

#![forbid(unsafe_code)]

pub mod export;
pub mod ffmpeg;
pub mod mock;
pub mod vad;

pub use export::{render_markdown, render_text, MarkdownExport, MockExport};
pub use ffmpeg::FfmpegMedia;
pub use mock::MockMedia;
pub use vad::{EarshotVad, EnergyVad, MockVad};
