# Venator

Venator is a local-first Windows desktop app (Tauri 2 + Rust) for turning local audio/video into structured, searchable notes.

## What works now

- **Deterministic notes (default, no model/GPU/network):** builds a Markdown note with Summary, Action items, Decisions, Topics, and a Transcript section (timestamps + speaker labels when available).
- **Local media decode (ffmpeg sidecar):** uses a local `ffmpeg` executable to decode supported media to 16 kHz mono audio for processing.
- **Persistent local storage:** notes are saved in a local SQLite database (FTS5) under `%LOCALAPPDATA%\Venator\venator.db`.
- **Desktop workflow:** select a local media file path, run processing, view progress/errors, browse/search/delete notes, and export a note to Markdown/text.
- **Optional LLM path:** disabled by default. If explicitly requested but no real LLM backend is configured, the app returns a clear error (it does not present mock output as real inference).

## Current limitation (ASR)

Real local transcription requires a configured Whisper runtime/backend. The workspace includes media decode and ASR interfaces, but a real Whisper runtime is not bundled in this build (no CMake/whisper runtime wired). The app reports a clear error when ASR is unavailable. The deterministic notes engine itself is fully local and does not require a model.

## Build (Windows)

Prerequisites:
- Rust toolchain (`cargo`, `rustc`) with MSVC target
- Node.js (for the UI build)
- WebView2 runtime (normally present on Windows)
- FFmpeg executable (LGPL build). Set `VENATOR_FFMPEG` or place ffmpeg at `G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\ffmpeg.exe`.

Commands (PowerShell):
```powershell
cd ui
npm install
npm run build
cd ..
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release -p venator-app
```

The release binary is `target\release\venator.exe`.

## Workspace

- `crates/venator-core` — domain types, config, traits, errors
- `crates/venator-media` — ffmpeg sidecar decode/probe, export, VAD
- `crates/venator-asr` — ASR trait implementations (mock/stub)
- `crates/venator-llm` — optional LLM trait implementations (mock/stub)
- `crates/venator-store` — SQLite + FTS5 persistence
- `crates/venator-models` — model manifest/verification/registry primitives
- `crates/venator-notes` — deterministic note engine (no model/GPU/network)
- `src-tauri` — Tauri desktop shell and pipeline
- `ui` — minimal React UI

## Licenses

Venator is licensed under `MIT OR Apache-2.0` (see `LICENSE-MIT`, `LICENSE-APACHE`).
Third-party notices/assets (FFmpeg LGPL, model licenses) are kept in `G:\My Drive\VENATOR\09_LICENSES` and manifests.
