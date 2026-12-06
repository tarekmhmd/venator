# VENATOR — Architecture Implementation Plan

**Generated:** 2026-12-07 · **Authority:** this doc defines the code layout. Phase status lives in `VENATOR_ENGINEERING_PROGRESS.md`.

---

## 1. Non-negotiables

1. **Rust core, Tauri 2.13 shell, React/TS UI, SQLite+FTS5.** No HTTP server, no hosted backend.
2. **Provider independence** — every engine sits behind a trait; swapping Whisper for Parakeet, or Qwen for another GGUF, must not touch the pipeline.
3. **One GPU model at a time.** Unload is explicit, not garbage-collected by hope.
4. **Pin Tauri 2.x explicitly** (`3.0.0-alpha` is `max_version` on crates.io).
5. **Python is never on the critical path.** Optional isolated worker only.

---

## 2. Workspace layout

```
E:\venator\
├─ Cargo.toml                 # [workspace] members = crates/*
├─ Cargo.lock                 # committed
├─ rust-toolchain.toml        # stable-x86_64-pc-windows-msvc
├─ docs/                      # decisions (ADR), this plan
├─ crates/
│  ├─ venator-core/           # domain types, traits, errors, logging — zero I/O
│  ├─ venator-media/          # ffmpeg-sidecar + probe + extract + resample
│  ├─ venator-asr/            # whisper-rs adapter + mock
│  ├─ venator-llm/            # llama-cpp-2 adapter + mock
│  ├─ venator-store/          # rusqlite + FTS5, migrations
│  ├─ venator-models/         # manifest, SHA256, lifecycle state machine
│  └─ venator-pipeline/       # orchestration: media→vad→asr→llm→store→export
├─ src-tauri/                 # Tauri app, commands, channel events
│  └─ src/lib.rs, main.rs
├─ ui/                        # React + Vite + TS
└─ scripts/                   # download-models.ps1, build helpers
```

**Dependency direction is strictly downward:** `core` depends on nothing local; adapters depend on `core`; `pipeline` depends on traits only; `src-tauri` wires concrete impls.

---

## 3. Core contracts (`venator-core`)

```rust
pub trait Vad: Send + Sync {
    fn speech_spans(&self, pcm_16k: &[f32]) -> Result<Vec<Span>, VadError>;
}
pub trait Asr: Send + Sync {
    fn model_id(&self) -> &str;
    fn transcribe(&self, audio: &[f32], cfg: &AsrCfg, p: &ProgressSink, c: &Cancel)
        -> Result<Transcript, AsrError>;
}
pub trait Llm: Send + Sync {
    fn complete(&self, req: &LlmRequest, p: &ProgressSink, c: &Cancel,
                on_token: &mut dyn FnMut(&str)) -> Result<String, LlmError>;
}
pub trait Media: Send + Sync {
    fn probe(&self, src: &Path) -> Result<MediaInfo, MediaError>;
    fn extract_audio_16k(&self, src: &Path, out: &Path, c: &Cancel) -> Result<(), MediaError>;
}
pub trait Store: Send + Sync {
    fn save_note(&self, note: &Note) -> Result<NoteId, StoreError>;
    fn search(&self, q: &str, limit: u32) -> Result<Vec<Hit>, StoreError>;
}
pub trait ModelManager: Send + Sync {
    fn load(&self, id: &ModelId) -> Result<(), ModelError>;
    fn unload(&self, id: &ModelId) -> Result<(), ModelError>;
    fn resident(&self) -> Vec<ModelId>;
}
pub trait Export: Send + Sync {
    fn export(&self, doc: &NotesDoc, fmt: Format, out: &Path) -> Result<(), ExportError>;
}
```

Shared primitives: `Cancel(Arc<AtomicBool>)`, `ProgressSink = dyn Fn(Progress)`, `Stage`, `JobId`, one `thiserror` enum per crate rolled into `VenatorError`.

**Rule:** no adapter crate exposes a third-party type in a public signature. `whisper_rs::WhisperContext` and `LlamaModel` stay private to their crates.

---

## 4. Process & IPC model

```
React: invoke("start_job", {req, onEvent}) ─┐
                                            ▼
#[tauri::command] async start_job ──► JobRegistry.insert(JobId, Cancel, child_handle)
                                            │
                              tauri::async_runtime::spawn_blocking
                                            ▼
        media.probe → media.extract_audio_16k → vad.speech_spans
          → asr.transcribe → llm.complete → store.save_note → export
                                            │
                     Channel<JobEvent> ◄────┘  (Stage, Progress, Partial, Done, Failed)
```

- **Channels, not events**, for progress — Tauri docs describe events as JSON/low-throughput.
- **Cancellation** sets `Cancel` *and* kills the sidecar child; native inference does not abort promptly.
- **No inference on the IPC thread.** One worker per engine. SQLite connection per worker. Progress throttled to ≥100 ms.
- **Model lifecycle:** pipeline asks `ModelManager` for the model it needs; manager unloads any other resident model first. On error, a `Drop`-guard unloads and the job reports `Failed`, so a crash cannot strand VRAM.

---

## 5. Storage schema (`venator-store`)

```sql
CREATE TABLE project(id INTEGER PRIMARY KEY, title TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE media(id INTEGER PRIMARY KEY, project_id INTEGER REFERENCES project(id),
                   path TEXT NOT NULL, duration_ms INTEGER, sha256 TEXT);
CREATE TABLE note(id INTEGER PRIMARY KEY, project_id INTEGER REFERENCES project(id),
                  media_id INTEGER, markdown TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE VIRTUAL TABLE note_fts USING fts5(markdown, content='note', content_rowid='id');
-- triggers keep note_fts in sync on insert/update/delete
```
Migrations run in a transaction with `PRAGMA user_version`. Tests use a temp file DB, never `:memory:` only, so FTS5 triggers are exercised.

---

## 6. Build phases and acceptance

| Phase | Deliverable | Acceptance (must run, not claim) |
|---|---|---|
| 1 Foundation | workspace, traits, mocks, errors, logging, Tauri shell | `cargo test --workspace` passes; `cargo clippy -D warnings` clean |
| 2 Media | ffmpeg-sidecar extract + probe + resample | test fixture → 16 kHz mono WAV, correct duration |
| 3 ASR | whisper-rs adapter, model loading, transcript types | mock test + real model test gated behind `--features real-models` |
| 4 LLM | llama-cpp-2 adapter, load/unload, CPU fallback | state-machine test: load→generate→unload→resident()==[] |
| 5 Storage/Docs | rusqlite+FTS5, anydoc import, export | save→search→export round-trip test |
| 6 Integration | full pipeline wiring, error recovery | end-to-end on a 30 s clip |
| 7 Hardware | measured VRAM/latency on GTX 1650 | real numbers recorded, replacing every EST. |

**Evidence rule:** a phase is not "done" because code exists. It is done when the command was executed, exit status was 0, and the test counts are recorded in the progress log.

---

## 7. Error, logging and observability

- `tracing` + `tracing-subscriber`, JSON layer optional; log file in app-data, rotated.
- Every job gets a `JobId`; all log lines carry it.
- Errors are typed at crate boundaries, stringified only at the UI edge.
- A failed stage emits `JobEvent::Failed { stage, code, message }` — never a silent `unwrap`.
- No `panic!` in adapters; `Result` everywhere.

---

## 8. Testing strategy

| Layer | Kind | Runs on |
|---|---|---|
| core | unit (pure) | any machine |
| store | integration with temp DB | any machine |
| models | checksum + state machine | any machine |
| media | integration, small fixture | needs ffmpeg binary |
| asr/llm | mock by default; real behind feature flag | real model only on approval |
| pipeline | full run with mocks | any machine |
| hardware | measured benchmarks | GTX 1650, Phase 7 |

---

## 9. Open technical risks

1. `llama-cpp-2` needs **libclang** for bindgen — may require an LLVM install.
2. `whisper-rs` + `llama-cpp-2` both build C/C++ — long first build, fragile on MSVC version drift.
3. `rusqlite bundled` compiles SQLite with MSVC; FTS5 must be asserted by a test, not assumed.
4. Tauri 2.13 + React requires Node; installed only with approval.
5. CUDA is **not** required for Phase 1–6 — CPU/mock paths first.
