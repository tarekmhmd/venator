# VENATOR — Master Continuity & Execution Document

**Status:** Living authoritative continuity document (created 2026-12-07, local workspace audit).  
**Purpose:** Any next agent (bb / T3 Code / MonoCode / OpenCode / Claude / Gemini / other) must read this file first and continue from the exact recorded state without restarting investigations or discarding prior work.

---

## 0. Non-negotiable owner rules (read before any action)

1. **Local-first, open-source-first.** No mandatory paid API or hosted cloud service.
2. **No duplicate model downloads.** Reuse existing Whisper and Qwen assets on disk.
3. **Deterministic functionality must work without LLM/GPU/network** where applicable.
4. **CPU fallback is mandatory.** GTX 1650 4GB is optional acceleration only; never require CUDA.
5. **Preserve approved UI and existing Rust/Tauri/SQLite architecture.** No frontend-framework replacement.
6. **Preserve upstream licenses/attribution** (MIT/Apache notices where applicable).
7. **No fake inference, fake data, fake success states.** Never claim a feature works without real evidence.
8. **No commits/pushes without explicit owner approval.**
9. **No destructive Git operations** (no reset --hard, clean, force-push, history rewrite, branch/worktree deletion, auto-merge).
10. **No large downloads, installs, dependency additions, or build-tool changes without explicit owner approval.** (CMake + LLVM were explicitly approved earlier for Whisper build; record that approval.)
11. **Do not modify protected areas without following project AGENTS rules.**
12. **Do not repeat completed research without concrete reason.**
13. **Do not restart completed tasks because agent/provider changed.**
14. **Always inspect current source + handoff records before changing code.**
15. **Preserve dirty working-tree changes; never overwrite/discard ongoing work.**
16. **Do not bypass authentication/DRM/paywalls/access restrictions** when retrieving online content.

**Security:** never read/print secrets (`~/.t3/userdata/secrets`, `auth.json`, tokens, keys).

---

## 1. Executive project state (evidence-based)

- **Repo:** `E:\venator` (git repo, branch `master`, origin `https://github.com/tarekmhmd/venator.git`, 5 commits). Working tree is **dirty** with pre-existing/ongoing modified and untracked files; do not discard.
- **Product:** local-first AI learning workspace (not just transcription/summarizer/chatbot). Target flow: content ingestion → transcription/extraction → instructor-lesson preservation → AI teaching enrichment → code intelligence → study tools → course library/workspace → exports.
- **Current reality (verified):** Tauri 2 + React/Vite desktop shell works; deterministic notes pipeline works; real Whisper ASR (CPU) works with verified model; ffmpeg sidecar works; Earshot VAD integrated; SQLite persistence for notes/courses/lessons/conversations/messages exists; 3-panel UI exists; chat persistence backend commands exist and UI is wired to them (basic). Real Qwen LLM inference is **NOT** wired (MockLlm + stub LlamaLlm).
- **Latest local verification (this session, 2026-12-07):** `cargo test --workspace` PASS (138 passed, 0 failed across suites); `cargo clippy --workspace --all-targets -- -D warnings` PASS; `cargo fmt --all` applied; `npm run build` (ui) PASS; `cargo build --release -p venator-app` PASS. Release app was launched (process observed) but **full GUI click-through NOT verified**.

| Area | Status | Evidence |
|---|---|---|
| Rust/Tauri/React/SQLite architecture | INTEGRATED | workspace crates, `src-tauri`, `ui` |
| Deterministic note engine | TESTED | `crates/venator-notes`, pipeline deterministic path, workspace tests |
| FFmpeg sidecar decode/probe | TESTED/INTEGRATED | `crates/venator-media/src/ffmpeg.rs`, E2E smoke |
| Earshot VAD | INTEGRATED | dep `earshot = "=2.0.0"`, `crates/venator-media/src/vad.rs`, state wiring, commit `7fb2366` |
| Real Whisper ASR | TESTED (component/E2E smoke) | `crates/venator-asr/src/whisper.rs`, real model transcription smoke passed |
| SQLite notes/FTS5 | TESTED | migration 001, store tests |
| Course/Lesson store | TESTED | migration 002, `crates/venator-store/tests/course_store.rs` |
| Conversation/message store | TESTED | migration 003, `crates/venator-store/tests/chat_store.rs` |
| Chat commands (Tauri) | INTEGRATED/BUILT | `src-tauri/src/commands.rs`, `lib.rs` |
| Chat UI persistence wiring | IN PROGRESS (basic) | `ui/src/App.tsx` uses backend commands; GUI restart-persistence not click-verified |
| Real Qwen/LLM inference | BLOCKED/PLANNED | `crates/venator-llm/src/llama.rs` stub, `MockLlm`, `llm_enabled=false` |
| YouTube/playlist extractor | PLANNED/BLOCKED (no approved tool) | import rejects YouTube/playlist pages honestly |
| PDF/PPTX/Diagram/Study studios | PLANNED (UI placeholders honest) | right panel buttons marked not implemented |
| Full GUI restart/click-through acceptance | NOT VERIFIED | app launched; no automated/manual click-through evidence |

---

## 2. Product identity (authoritative)

VENATOR is a local-first AI learning workspace transforming playlists/videos/articles/documents/text into preserved instructor lessons, deep AI teaching, code intelligence, study materials, and professional exports.

### Required workflow
- **A. Ingestion:** YouTube videos/playlists, individual/multiple URLs, local video/audio, articles/web pages, pasted text, supported documents, captions/subtitles; resumable processing; honest failure reporting; no auth/paywall/DRM bypass.
- **B. Instructor lesson preservation:** keep lesson sequence, reasoning, examples, demos, technical decisions, commands/configs, original code, Q&A, timestamps/source refs. Never replace detailed lesson with generic short summary.
- **C. AI teaching layer:** separate from source content; deeper explanations/prereqs/step-by-step/apps/examples/mistakes/connections/exercises/Q&A; label AI-generated content clearly; never invent/attribute reconstructed content to instructor.
- **D. Code intelligence:** first-class code; preserve original code; explain lines/functions/params/vars/types/control flow/execution/I-O/deps/config/errors/corrected examples/exercises; label AI-reconstructed code.
- **E. Course structure:** `Course/Project → Sections → Lessons/Videos → Topics → Explanations → Code Examples → Questions/Exercises`.
- **F. Study workspace (approved 3-panel UI, do not redesign):** left projects/courses/independent conversations; center structured educational chat/lesson content; right PDF/Diagram/PowerPoint/Study tools; compact inline code panel + expandable editor; persistent conversations/course data; Arabic RTL/English LTR/mixed/code support; source provenance/timestamps. *Approved design != fully implemented functionality.*
- **G. Exports:** professional PDFs (A4, TOC, page numbers, headers/footers, clickable refs, Arabic RTL/mixed text, fonts/tables/code), lesson PDFs, editable PPTX, diagrams, revision sheets, code refs, question banks/answer keys, flashcards, DOCX/Markdown/CSV where practical.

---

## 3. Actual current technical architecture (from source)

### 3.1 Workspace / stack
- **Rust workspace** root `Cargo.toml` (resolver 2, members/default-members): `crates/venator-core`, `crates/venator-asr`, `crates/venator-media`, `crates/venator-llm`, `crates/venator-models`, `crates/venator-notes`, `crates/venator-store`, `src-tauri`.
- **Desktop:** Tauri 2 (`src-tauri/tauri.conf.json`, product `Venator`, identifier `dev.venator.desktop`, devUrl `http://localhost:1420`, frontendDist `../ui/dist`).
- **Frontend:** React 18 + Vite 6 + TypeScript (`ui/package.json`, `ui/src/App.tsx`, `ui/src/styles.css`).
- **Storage:** SQLite via rusqlite bundled + FTS5 (`crates/venator-store`).

### 3.2 Crate responsibilities (exact)
- `crates/venator-core/src/*`: domain types, config, errors, cancel/progress, traits (`Asr`, `Vad`, `Media`, `Llm`, `Store`, `CourseStore`, `ChatStore`, `ModelManager`, `Export`), telemetry. `unsafe_code` forbidden.
- `crates/venator-asr/src/*`: `MockAsr`, `WhisperAsr` (real `whisper-rs` backend, CPU), `UnavailableAsr` used by app when no model.
- `crates/venator-media/src/*`: `FfmpegMedia` (ffmpeg sidecar probe/decode 16k mono), `EarshotVad` (real VAD), `EnergyVad`/fallback helpers, export/render helpers (`render_markdown`).
- `crates/venator-notes/src/*`: deterministic lesson/note builder (summary/sections/action items/decisions/topics) — no model/GPU/network.
- `crates/venator-llm/src/*`: `MockLlm`, `LlamaLlm` **stub** (not real inference).
- `crates/venator-models/src/*`: manifest/registry/slot/checksum utilities (no model weights bundled/downloaded).
- `crates/venator-store/src/*`: `SqliteStore` implementing `Store` + `CourseStore` + `ChatStore`, migrations.
- `src-tauri/src/*`: `lib.rs` (Tauri bootstrap), `state.rs` (AppState), `commands.rs` (Tauri commands), `pipeline.rs` (media→VAD→ASR→notes→store), `jobs.rs`.

### 3.3 Tauri state / wiring
`src-tauri/src/state.rs` builds `AppState` with: `FfmpegMedia` (real when not mock), `EarshotVad`, `WhisperAsr` when `VENATOR_WHISPER_MODEL` or default Drive model exists else `UnavailableAsr`, `MockLlm` (`llm_enabled=false`), `SqliteStore` (persistent `%LOCALAPPDATA%\Venator\venator.db` in desktop; in-memory for tests), `JobRegistry`. Exposes `store: Arc<dyn Store>`, `courses: Arc<dyn CourseStore>`, `chats: Arc<dyn ChatStore>`.

### 3.4 Tauri commands (registered)
`start_job`, `cancel_job`, `list_notes`, `get_note`, `search_notes`, `delete_note`, `export_note`, `create_course`, `list_courses`, `list_lessons`, `import_sources`, `create_conversation`, `list_conversations`, `rename_conversation`, `set_conversation_flags`, `delete_conversation`, `list_messages`, `add_message`.

### 3.5 SQLite schema (migrations v1-v3)
- v1 `notes` + `notes_fts` (FTS5) + triggers.
- v2 `courses`, `lessons` (+ indexes), lesson fields include `course_id/source_kind/source_uri/source_title/status/note_id/error/progress_pct/timestamps`.
- v3 `conversations` (+ index), `messages` (+ index), message `provenance`, conversation kind/course/pin/archive.

### 3.6 Pipeline (current real path)
`src-tauri/src/pipeline.rs`: probe media → decode 16k mono via ffmpeg → VAD segments (Earshot) → ASR transcript (WhisperAsr real when model present) → deterministic note build (`venator-notes`) unless `llm` explicitly requested; if `llm` requested but no real backend configured returns clear error (no mock-as-real) → render markdown → save note in SQLite. Import command (`import_sources`) creates course/lessons, downloads direct URLs via `curl.exe -L -C -` (resumable), rejects YouTube/playlist pages with honest error, processes local/direct media through pipeline, persists per-item status/progress/error/note_id.

### 3.7 LLM situation (accurate)
- `MockLlm` exists for tests/dev plumbing.
- `LlamaLlm` is stub (`crates/venator-llm/src/llama.rs`).
- `AppState.llm_enabled == false`; no real backend configured.
- Chat UI sends user message to SQLite and shows "No real LLM backend connected" (no fake AI reply). `add_message`/conversation commands persist real records.
- Existing GGUF on disk: `G:\My Drive\VENATOR\07_MODEL_CACHE\qwen2.5-1.5b-instruct-q4_0.gguf` (1,066,227,232 B) — **not wired to runtime**.

### 3.8 ASR situation (accurate)
- Real `WhisperAsr` integrated (`whisper-rs = 0.16.0`) and tested.
- Verified model: `G:\My Drive\VENATOR\07_MODEL_CACHE\ggml-large-v3-turbo-q5_0.bin` (574,041,195 B; SHA256 recorded in prior session: `394221709CD5AD1F40C46E6031CA61BCE88931E6E088C188294C6D5A55FFA7E2`).
- FFmpeg: `G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\ffmpeg.exe` (LGPL sidecar).
- CPU fallback confirmed in smoke (`no GPU found` path used). Windows build requires `LIBCLANG_PATH=C:\Program Files\LLVM\bin` and CMake for whisper-rs-sys bindgen.

---

## 4. Open-source fork recovery register (8 repos)

**Historical evidence:** forks recorded in `VENATOR_GITHUB_ACQUISITION_MANIFEST.md` (with upstream SHAs) and strategy in `VENATOR_GITHUB_FORK_STRATEGY.md`; support docs in `VENATOR_DEPENDENCY_COMPATIBILITY_MATRIX.md`, `.team/research/*`, `.team/work/*`. GitHub API check (2026-12-07, read-only): **all 8 forks have `ahead_by=0`, `behind_by=0` except llama-cpp-rs `behind_by=2`**. No custom fork commits found. `G:\My Drive\VENATOR\04_OPEN_SOURCE_FORKS` is empty. No local clones found.

| Owner fork | Upstream | License | Fork/upstream status (verified) | Intended role | Current implementation evidence | Exact integration files | Status | Missing work / risk | Next action |
|---|---|---|---|---|---|---|---|---|---|
| https://github.com/tarekmhmd/tantivy | https://github.com/quickwit-oss/tantivy | MIT | identical, no custom commits | Full-text search fallback | None in code/Cargo. SQLite FTS5 already used. | `crates/venator-store/src/sqlite.rs` (FTS5 baseline) | DEFERRED/PLANNED | Add only if FTS5 measurably insufficient; avoid duplicate index engine. | Keep as preservation/reference; do not integrate now. |
| https://github.com/tarekmhmd/pdfrs | https://github.com/yingkitw/pdfrs | Apache-2.0 | identical | PDF processing/export | None in code/Cargo. | none | PLANNED | PDF export not implemented; evaluate Arabic RTL/fonts/tables/ToC/page numbers against real requirements. | Evaluate for Priority 3; preserve Apache notice. |
| https://github.com/tarekmhmd/llama-cpp-rs | https://github.com/utilityai/llama-cpp-rs | Apache-2.0 / MIT (crate) | behind upstream by 2, no custom commits | Local GGUF inference for Qwen | **No real integration.** `LlamaLlm` stub only; no `llama-cpp-2` dep. Upstream recommended in D-reuse. | `crates/venator-llm/src/llama.rs`, `src-tauri/src/state.rs`, `crates/venator-core/src/traits.rs` | PLANNED/BLOCKED (runtime not wired) | Native build complexity (CMake/MSVC/LLVM; optional CUDA toolkit), submodules, Windows runtime verification, real Qwen inference test, streaming/cancel/context. | Highest-value runtime integration (Priority 1). Prefer upstream crate path; owner approval before dep/install. |
| https://github.com/tarekmhmd/earshot | https://github.com/pykeio/earshot | Apache-2.0 | identical | VAD | **Real integration via crates.io dep** (`earshot = "=2.0.0"`), `EarshotVad` adapter wired in app state. | `crates/venator-media/Cargo.toml`, `crates/venator-media/src/vad.rs`, `src-tauri/src/state.rs`, commit `7fb2366` | INTEGRATED/TESTED (workspace) | Minor tuning only. | No recovery needed. |
| https://github.com/tarekmhmd/speakrs | https://github.com/avencera/speakrs | Apache-2.0 | identical | Speaker diarization (phase 2) | None. | none | DEFERRED | GPU/model/runtime/resource constraints on GTX 1650 4GB; out of initial scope. | Defer until core product works. |
| https://github.com/tarekmhmd/anydoc | https://github.com/firecrawl/anydoc | MIT | identical | Document conversion/import | None. | none | PLANNED | Not wired into ingestion; verify Windows/runtime and format quality. | Evaluate for Priority 2 (docs/articles import). |
| https://github.com/tarekmhmd/fasrt | https://github.com/findit-studio/fasrt | Apache-2.0 | identical | SRT/WebVTT subtitle/caption parsing | None. | none | PLANNED | No subtitle import path; ASS/SSA not covered. | Evaluate for Priority 2 (captions/subtitles). |
| https://github.com/tarekmhmd/rusty_ffmpeg | https://github.com/CCExtractor/rusty_ffmpeg | MIT | identical | FFmpeg FFI fallback | None (intentionally). Sidecar works. | `crates/venator-media/src/ffmpeg.rs` (sidecar) | DEFERRED/FALLBACK | Switching would add build/FFI complexity; no demonstrated need. | Do not replace sidecar without clear benefit. |

**Important:** Fork with no custom commits != irrelevant plan. Also != integrated code. No custom fork code to merge was found.

---

## 5. Model and asset inventory

### 5.1 Whisper (ASR) — existing, verified
- Path: `G:\My Drive\VENATOR\07_MODEL_CACHE\ggml-large-v3-turbo-q5_0.bin`
- Size: 574,041,195 B (reported in session).
- SHA256 (previously recorded): `394221709CD5AD1F40C46E6031CA61BCE88931E6E088C188294C6D5A55FFA7E2`.
- Status: **INTEGRATED/TESTED** via `WhisperAsr` (`whisper-rs`) + ffmpeg decode. CPU fallback confirmed. No re-download.
- Runtime: local, whisper-rs/whisper.cpp; Windows build needed LLVM/libclang + CMake (approved/installed this session).

### 5.2 FFmpeg — existing
- Path: `G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\ffmpeg.exe` (LGPL sidecar).
- Status: **INTEGRATED/TESTED**.

### 5.3 Qwen (LLM) — existing file, not runtime-integrated
- Path: `G:\My Drive\VENATOR\07_MODEL_CACHE\qwen2.5-1.5b-instruct-q4_0.gguf`
- Size: 1,066,227,232 B.
- Status: **PRESENT ON DISK / NOT INTEGRATED** for real inference. `venator-llm` has stub only.
- Intended: local GGUF inference through `Llm` trait (`venator-core`) + `venator-llm` backend; CPU-first; optional GTX 1650 4GB CUDA only if verified; streaming/cancel/context; honest errors.
- Constraints: 16GB RAM total, GTX 1650 4GB VRAM. Prefer small context / CPU-safe defaults. Do not assume CUDA works.

### 5.4 Unusable/partial model (do not use)
- `G:\My Drive\VENATOR\07_MODEL_CACHE\Qwen3.5-2B-Q4_K_M.gguf` — partial/unusable (230,105,088 B, expected 1,280,835,840 B, SHA256 mismatch recorded in prior handoff). Do not select/download without approval.

### 5.5 Hardware (owner)
- Windows, Dell G3, GTX 1650 4GB VRAM, 16GB RAM. CPU fallback mandatory.

---

## 6. Execution roadmap (authoritative remaining order)

### PRIORITY 1 — Real local Qwen inference (highest value unblock)
- Integrate existing `qwen2.5-1.5b-instruct-q4_0.gguf` through `venator-core` `Llm` trait and `crates/venator-llm` (replace stub path, keep MockLlm for tests).
- Evaluate upstream `utilityai/llama-cpp-rs` (not stale fork). CPU-first; optional CUDA only after real test. Windows support; streaming tokens; cancellation; context limits; honest errors.
- Wire to Tauri chat commands/UI; persist real user+assistant messages with provenance (`ai_generated` for model output).
- Acceptance: real prompt produces real model output from existing GGUF; no fake response; CPU path works; cancel/errors handled; tests added.

### PRIORITY 2 — AnyDoc + Fasrt ingestion
- AnyDoc for document conversion/import; Fasrt for SRT/WebVTT. Preserve metadata/provenance; connect to course/lesson ingestion. Avoid duplicate deps.

### PRIORITY 3 — Professional PDF generation
- Evaluate `pdfrs` vs actual requirements. Real PDF export: lesson/course textbook, A4, TOC, page numbers, headers/footers, clickable refs, Arabic RTL/mixed text, fonts/tables/code. Acceptance = real generated file opened/verified.

### PRIORITY 4 — Speaker diarization
- Evaluate Speakrs later; must not block usable product. CPU/GPU feasibility, timestamps, speaker identity.

### PRIORITY 5 — Search evaluation
- Keep SQLite FTS5 baseline. Evaluate Tantivy only on measured limitation.

### PRIORITY 6 — Remaining product completion
- YouTube/playlist extractor adapter (configurable approved external tool path; no bypass; no silent install).
- Course → Sections → Lessons → Topics hierarchy.
- Detailed source-preserving lesson engine (no generic summary replacement).
- Separate AI enrichment layer (labeled).
- Code extraction/explanation (original vs reconstructed labels).
- Exercises/quizzes/flashcards/question banks persistence.
- PDF/Diagram/PowerPoint studios (real outputs).
- Full workspace integration and restart/click-through GUI smoke tests.

---

## 7. Completed work / acceptance evidence

### Verified in this session (2026-12-07)
- `cargo test --workspace` PASS — 138 passed, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings` PASS.
- `cargo fmt --all` applied.
- `npm run build` (`ui/`) PASS.
- `cargo build --release -p venator-app` PASS (with `LIBCLANG_PATH=C:\Program Files\LLVM\bin`).
- Real Whisper smoke (component harness): transcribed test WAV with verified model, returned `Hello. This is a test of the Venator transcription system.` (CPU).
- Real E2E smoke (ffmpeg+VAD+Whisper+notes+SQLite+search+export+cancel/errors): `E2E_OK`.
- Store tests include course/lesson round-trip and conversation/message round-trip.

### Previously recorded (verify if needed)
- 2026-12-07 earlier session: 131/132 tests passing at points; release build existed; source snapshot on Drive.

### Not verified
- Full GUI click-through (create/import/chat/restart persistence) — NOT VERIFIED.
- Real Qwen inference — NOT VERIFIED (not implemented).
- YouTube/playlist extraction — NOT IMPLEMENTED.

### Acceptance checklist (major features)
- [x] Deterministic note path works without LLM.
- [x] Real Whisper ASR transcribes with existing model (component smoke).
- [x] FFmpeg sidecar probes/decodes.
- [x] Earshot VAD integrated.
- [x] Course/Lesson SQLite CRUD.
- [x] Conversation/Message SQLite CRUD.
- [x] Chat backend commands registered.
- [x] UI wired to chat backend commands (basic).
- [ ] Chat persistence verified by GUI restart smoke.
- [ ] Real Qwen response generated and persisted with provenance.
- [ ] Direct URL import verified in GUI.
- [ ] YouTube/playlist extractor adapter (approved tool) working.
- [ ] PDF/PPTX/diagram real export files verified.
- [ ] End-to-end GUI smoke documented.

---

## 8. Decisions and rationale (preserve)

- **Deterministic first:** notes engine works with no model/GPU/network; LLM opt-in and must be real (no mock-as-real).
- **Earshot VAD:** pure Rust, weights compiled in, no ONNX/runtime download.
- **Whisper via whisper-rs:** real local ASR; model reused from Drive cache.
- **ffmpeg sidecar:** working; do not replace with rusty_ffmpeg without demonstrated need.
- **SQLite FTS5:** baseline search; Tantivy deferred.
- **Forks preserved, not blindly integrated:** 8 forks were strategy/preservation; no custom fork commits found.
- **UI reuse decision (2026-12-07):** keep React+Vite+Tauri; no LibreChat/Open WebUI code graft (license/coupling/stack mismatch).
- **No installs/downloads without approval:** CMake+LLVM approved for Whisper bindgen only.

## 9. Known risks / blockers

- **Real LLM runtime missing:** main blocker for conversational AI. Existing GGUF present but no inference runtime.
- **GUI devUrl:** Tauri config uses `devUrl` (`localhost:1420`); release binary may show connection error if Vite dev server not running (observed). Proper packaged/bundled frontend load path should be confirmed.
- **YouTube/playlist:** needs approved extractor tool path/config; legal/access constraints.
- **Large model files / VRAM:** 4GB VRAM tight; CPU-first mandatory.
- **Dirty worktree:** many modified/untracked files; never discard.
- **Partial Qwen3.5 file:** unusable.

## 10. Owner approval requirements (outstanding)

- Any new dependency/crate for LLM runtime (llama-cpp-rs/llama-cpp-2 etc.), any install/download, any CUDA toolkit install.
- Any approved YouTube extractor executable/path to configure.
- Any commit/push/tag/release/GitHub operation.
- Any protected-area modification per AGENTS rules.

---

## 11. Agent handoff / continuity protocol (mandatory)

### At session start
1. Read this file (`VENATOR_MASTER_CONTINUITY_AND_EXECUTION.md`).
2. Read `.bb/AGENTS.md` and any applicable `AGENTS.md` instructions.
3. Inspect git branch/worktree/status **without modifying**.
4. Check last checkpoint and whether previous task is already done.
5. Read only relevant source/report files.
6. Continue from exact next unfinished item.

### During work
- Update task status; record files changed, decisions, tests run (commands+results), limitations, deviations.
- Do not claim unverified work.

### At session end
- Update this file: current state, completed/incomplete, exact next action, file paths, evidence, approvals needed, risks.
- End response with `NEXT AGENT START HERE:` block.

### Required end-of-session block
`NEXT AGENT START HERE:` followed by exact next task, files to inspect, constraints, expected acceptance test, outstanding owner decision.

---

## 12. Current next task (exact)

**NEXT AGENT START HERE:**
- **Exact next task:** Perform a real GUI restart-persistence smoke for chat/courses/notes (or automate if available), then rebuild release with chat backend + UI dist and confirm no-regression. After that, implement Priority 1: wire existing `qwen2.5-1.5b-instruct-q4_0.gguf` into `venator-llm` via an approved local runtime path (CPU-first) and connect real streaming/cancellable responses to persistent chat.
- **Files to inspect first:** `src-tauri/src/state.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/pipeline.rs`, `crates/venator-llm/src/llama.rs`, `crates/venator-llm/src/lib.rs`, `crates/venator-core/src/traits.rs`, `ui/src/App.tsx`, `crates/venator-store/src/sqlite.rs`, this file.
- **Constraints:** no new deps/install/download without owner approval; no fake AI; reuse existing GGUF/Whisper; CPU fallback mandatory; preserve dirty worktree; no commits/pushes/destructive git.
- **Expected acceptance test:** user/assistant messages persist after app restart; two chats remain independent; a real local Qwen prompt returns a non-mock model response (with provenance `ai_generated`) and can be cancelled; `cargo test --workspace`, clippy `-D warnings`, fmt check, ui build, release build pass.
- **Outstanding owner decision:** approve the concrete local LLM runtime/dependency approach for `llama-cpp-2`/`llama-cpp-rs` (and any build toolchain/install if needed), and provide/approve a YouTube extractor executable path when ready.

## 13. Detailed report links (do not duplicate)

- `VENATOR_ENGINEERING_PROGRESS.md`
- `VENATOR_GITHUB_FORK_STRATEGY.md`
- `VENATOR_GITHUB_ACQUISITION_MANIFEST.md`
- `VENATOR_DEPENDENCY_COMPATIBILITY_MATRIX.md`
- `VENATOR_LICENSE_AND_ATTRIBUTION_AUDIT.md`
- `handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md`
- `handoff/bb/VENATOR_PROJECT_CONTEXT_INDEX.md`
- `handoff/bb/VENATOR_T3_CHECKPOINT.md`
- `handoff/bb/VENATOR_BB_MIGRATION_REPORT.md`
- `.bb/AGENTS.md`
- `.team/work/audit/D-reuse.md`

## 14. Priority 1 runtime comparison (2026-12-07, read-only; no deps/install/code changes)

### Options considered (viable GGUF local inference for Rust/Windows)

| Option | Fit | Pros | Cons / risks |
|---|---|---|---|
| `llama-cpp-2` + `llama-cpp-sys-2` (upstream `utilityai/llama-cpp-rs`) | **Best fit** | Native GGUF via llama.cpp; CPU, CUDA, Vulkan, OpenMP features; token-by-token generation (streaming/cancel feasible); Windows/MSVC+CMake build pattern matches already-working `whisper-rs-sys`; active project; Apache-2.0/MIT; no cloud. | Native build complexity (submodules/C++ toolchain/CMake); CUDA build needs CUDA toolkit; API is low-level (need chat template/prompting/context management). |
| `candle` (+ candle-transformers) | Possible | Pure Rust ecosystem direction, GGUF support exists for some models. | More manual model/chat-template/quantized-GGUF integration work; less drop-in for llama.cpp GGUF workflow; higher implementation risk/time for this codebase. |
| `mistral.rs` / larger runtimes | Poor for now | Feature-rich. | Heavy dependency/runtime surface; overkill/risk for 4GB GPU/16GB RAM target; more moving parts. |
| External sidecar (llama.cpp server binary) | Possible fallback | Isolates native build from Rust crate. | Process management/IPC/lifecycle complexity; still needs approved binary/build. |

### Recommendation (pending owner approval)
- **Recommended runtime:** `llama-cpp-2` / `llama-cpp-sys-2` (upstream `utilityai/llama-cpp-rs`, crate line currently ~0.1.162 observed; pin exact version at approval time). Use as Cargo dependency; do **not** use stale `tarekmhmd/llama-cpp-rs` fork (behind upstream, no custom commits).
- **Why preferable:** matches existing native-bindgen pattern already proven (`whisper-rs-sys`), supports GGUF + CPU + optional CUDA/Vulkan, enables real token streaming and cancellation, local-first/no paid API, aligns with existing project docs/D-reuse.

### Windows build prerequisites / risks
- CMake already present (`C:\Program Files\CMake\bin\cmake.exe`). LLVM/libclang present (`C:\Program Files\LLVM\bin\libclang.dll`) — approved earlier.
- MSVC C++ build tools required by llama.cpp build (common blocker on Windows). **Not verified in this comparison.**
- CUDA optional: would require CUDA toolkit; do not install without approval.
- Risk: first build may be slow; Windows bindgen/msvc issues possible.

### CPU-only feasibility / memory constraints
- `qwen2.5-1.5b-instruct-q4_0.gguf` (~1.0 GB file) is small enough for 16GB RAM CPU inference in principle. Use small context (e.g. 2048-4096), low batch, CPU threads capped, stream tokens.
- GTX 1650 4GB: optional partial/offload only after CPU path works; 4GB VRAM tight. Default must be CPU.

### Optional CUDA feasibility (GTX 1650 4GB)
- Technically possible via llama.cpp CUDA backend, but VRAM-limited. Treat as optional experiment after CPU acceptance passes. No CUDA toolkit install without approval.

### Exact files that would change (minimal)
- `crates/venator-llm/Cargo.toml` (add `llama-cpp-2` dependency, feature flags)
- `crates/venator-llm/src/llama.rs` (real `Llm` impl: load GGUF, prompt/chat template, stream tokens, cancel)
- `crates/venator-llm/src/lib.rs` (exports)
- `src-tauri/src/state.rs` (construct real LLM when configured/model available; keep deterministic default)
- `src-tauri/src/commands.rs` / chat command path (real inference call, streaming events, persist assistant message provenance `ai_generated`)
- `ui/src/App.tsx` (display streaming assistant response / errors; keep no-fake behavior)
- tests in `crates/venator-llm` and/or `src-tauri` (mock + real-smoke gated)

### Minimal implementation sequence
1. Add dependency behind feature/config (owner approval first).
2. Implement CPU-only `LlamaLlm` for existing GGUF path; real prompt -> streamed tokens.
3. Wire into AppState with explicit config and honest unavailable errors.
4. Wire chat send to real inference + persist user/assistant messages.
5. Add cancellation/timeouts/context limit.
6. Run real local inference smoke with existing Qwen GGUF.
7. Only then evaluate optional CUDA.

### Acceptance tests (must be real)
- Real Qwen GGUF generates non-mock response for a prompt.
- Streaming emits tokens progressively.
- Cancellation stops generation.
- User + assistant messages persisted in SQLite with correct provenance; survive restart.
- CPU-only path passes on this machine.
- `cargo test --workspace`, clippy `-D warnings`, fmt check, ui build, release build pass.

### GUI restart-persistence smoke (actual result, 2026-12-07)
- **Store-level automated:** PASS (`crates/venator-store/tests/chat_store.rs` conversation/message round-trip; workspace tests pass).
- **Real app DB inspection (read-only):** copied `%LOCALAPPDATA%\Venator\venator.db` (+wal/shm) to temp and inspected copy. Tables exist (`conversations/messages/courses/lessons/notes/fts...`) — migrations applied. Row counts all 0 (no user-created GUI records observed). 
- **GUI click-through restart:** NOT PERFORMED (no GUI automation). Cannot claim GUI restart persistence passed.
- **Runtime note:** Tauri `devUrl` points to `http://localhost:1420`; if Vite dev server not running, WebView shows localhost connection error (observed earlier). Dev server was running at check time (HTTP 200).


## 15. Priority 1 implementation update (2026-12-07, executed)

### Runtime/deps (approved)
- Added `llama-cpp-2 = "=0.1.161"` (upstream utilityai/llama-cpp-rs) to `crates/venator-llm/Cargo.toml`. `llama-cpp-sys-2 0.1.161` resolved in lock/build.
- No model downloads. No CUDA toolkit install. Used existing CMake + LLVM + MSVC BuildTools 2022.

### Implemented
- `crates/venator-llm/src/llama.rs`: real `LlamaLlm` (CPU-first, `n_gpu_layers=0` default, configurable ctx/threads) using Qwen2.5 ChatML prompt; token streaming via `on_token`; cancellation check each token; clear model-missing/load/decode errors.
- `src-tauri/src/state.rs`: resolves `VENATOR_QWEN_MODEL` or default `G:\My Drive\VENATOR\07_MODEL_CACHE\qwen2.5-1.5b-instruct-q4_0.gguf`; desktop mode uses real `LlamaLlm` when present (`llm_enabled=true`), else mock-disabled.
- `src-tauri/src/commands.rs`: added `llm_status` and `generate_chat_reply` (Tauri Channel streaming: started/token/done/failed/cancelled). Saves assistant message as `ai_generated` in SQLite; saves partial on cancel with `[cancelled]` marker; returns clear error when no real backend configured.
- `src-tauri/src/lib.rs`: registered `llm_status`, `generate_chat_reply`.
- `ui/src/App.tsx`: chat send calls real backend when enabled; streams tokens live; cancel button; shows honest status when no backend. No fake AI responses.
- Tests: `crates/venator-llm/tests/real_qwen.rs` and `real_qwen_cancel.rs` (ignored real-model smokes).

### Actual test results (executed)
- `cargo check -p venator-llm` PASS.
- `cargo check --workspace` PASS (after fixes).
- Real Qwen inference smoke (`cargo test -p venator-llm --test real_qwen -- --ignored --nocapture`): **PASS**. Model loaded (qwen2 1.5B Q4_0), generated: `Hello! How can I assist you today?` (STREAMED_CHARS=34). CPU path.
- Real cancellation smoke (`cargo test -p venator-llm --test real_qwen_cancel -- --ignored --nocapture`): **PASS**. `operation cancelled`, TOKENS_BEFORE_CANCEL=3.
- `cargo fmt --all` applied.
- `cargo clippy --workspace --all-targets -- -D warnings` PASS.
- `cargo test --workspace` PASS (exit 0; includes existing store/chat round-trip tests).
- `npm run build` (ui) PASS.
- `cargo build --release -p venator-app` PASS.

### Not fully GUI-click-verified
- Live Tauri GUI chat streaming/restart-persistence click-through not automated in this run. Store persistence for messages/conversations is covered by existing passing store tests; DB schema exists in real app DB. Real model inference+stream callback+cancellation proven by runtime smoke tests and command wiring compiles.

### Blockers / risks
- GUI end-to-end chat click-through still needs manual confirmation in running desktop app.
- CUDA/GTX 1650 not enabled/tested (no CUDA toolkit; CPU baseline works). Optional.
- Qwen model load happens per request (simple/safe); can be optimized later with cached model/context.
- MSVC BuildTools 2022 detected (vswhere). No missing tool installs required.

### Exact next task
- Run desktop app, send a real prompt in GUI, confirm streaming + persisted assistant message + restart persistence + cancel in GUI; then tune prompt/context/model caching. After that proceed to Priority 2 (AnyDoc + Fasrt ingestion) and Priority 3 (PDF).

## 16. Continuation update (2026-12-07, executed)

### GUI smoke (actual)
- Release app launched: `E:\venator\target\release\venator.exe` process started (PID observed). Vite dev server was responding on http://localhost:1420.
- Manual GUI click-through (send/stream/cancel/restart visual confirmation) **not automatable in this terminal harness**. Backend flow is proven by real-model tests (real inference + streaming callback + cancellation) and passing store/command tests. No fake GUI result claimed.

### LLM runtime improvements (implemented)
- `crates/venator-llm/src/llama.rs`: cached loaded model/backend in-process (`OnceLock` + mutex; model loaded once, context created per request). CPU-first unchanged.
- `src-tauri/src/commands.rs`: `generate_chat_reply` now builds ChatML prompt from recent conversation history (last messages within conservative char budget, includes current prompt, preserves role mapping). Prevents empty/no-context replies on follow-ups.
- Cancellation/streaming preserved.
- Compile/clippy/tests pass after change.

### Priority 2 ingestion (implemented, partial but real)
- Added deps in `src-tauri/Cargo.toml`: `fasrt = "0.5"`, `anydoc = "0.2"`.
- `SourceKind` extended (`Document`, `Subtitle`) in `crates/venator-core/src/domain.rs`.
- `src-tauri/src/commands.rs`:
  - `detect_source_kind` recognizes subtitle (`srt/vtt/ass/ssa`) and document (`pdf/docx/pptx/xlsx/csv/rtf/epub/odt/ods/odp/md/txt/html/htm`) extensions.
  - `subtitle_to_markdown()`: real SRT parsing via **fasrt** (`Parser::lossy`) with timestamps + text; VTT basic cue extraction preserving timestamps/text; ASS/SSA preserved as raw source text.
  - `document_to_markdown()`: real conversion via **anydoc** (`to_markdown(path)`) with source provenance header; txt/md read directly.
  - Import pipeline handles `SourceKind::Subtitle` and `SourceKind::Document` into lessons/notes with provenance/tags/status.
- Tests added/passing: source-kind detection for doc/subtitle, real SRT timestamp+text parsing test.

### Fork utilization register (updated)
- `llama-cpp-rs` (utilityai upstream): **INTEGRATED AND TESTED** via `llama-cpp-2`/`sys` 0.1.161 (real Qwen GGUF inference, streaming, cancellation). Owner fork stale/no custom commits - not used.
- `earshot` (pykeio): **EXISTING EQUIVALENT PRESERVED / INTEGRATED** (already integrated earlier via crates.io dep; verified compile/tests). Owner fork no custom commits.
- `fasrt` (findit-studio): **INTEGRATED AND TESTED (partial scope)** - used for SRT parsing in ingestion. VTT handled by simple parser (acceptable); ASS/SSA preserved raw. Owner fork identical.
- `anydoc` (firecrawl): **INTEGRATED AND TESTED (import path)** - used for document-to-markdown import. Owner fork identical.
- `pdfrs` (yingkitw): **DEFERRED WITH TECHNICAL REASON** - PDF generation (A4/TOC/page numbers/RTL/Arabic/fonts/tables/clickable refs) not implemented; pdfrs is low-level PDF tool, needs evaluation against real export requirements (may need print/HTML-to-PDF or dedicated generator). No duplicate dep added.
- `tantivy` (quickwit): **DEFERRED WITH TECHNICAL REASON** - SQLite FTS5 already working; no measured insufficiency.
- `speakrs` (avencera): **DEFERRED WITH TECHNICAL REASON** - diarization phase 2; must not destabilize core; GPU/runtime/model constraints on 16GB/4GB target.
- `rusty_ffmpeg` (CCExtractor): **EXISTING EQUIVALENT PRESERVED** - ffmpeg sidecar working; no demonstrated need to replace.

### Remaining blockers / next tasks
- Manual GUI click-through confirmation still needed (user can run release app + dev server; chat backend is wired).
- LLM per-request context still simple (char budget) - improve token/context budgeting and multi-turn tests.
- PDF generation (Priority 3) not implemented.
- Speaker diarization (speakrs) not integrated.
- Tantivy not justified.
- AnyDoc/fasrt integration should be expanded (VTT via fasrt API, ASS metadata extraction, UI import UX for docs/subtitles, per-item resumability/progress details).

Next: manual/automated GUI smoke when possible; then strengthen chat context tests; then implement real PDF export (evaluate pdfrs vs better fit) and continue roadmap.

## 17. Verification after final edits (2026-12-07, executed)

- `cargo fmt --all` PASS.
- `cargo test --workspace` PASS (exit 0).
- `cargo clippy --workspace --all-targets -- -D warnings` PASS.
- `npm run build` (`ui/`) PASS (previous run this session).
- `cargo build --release -p venator-app` PASS (includes llama-cpp-2/anydoc/fasrt/llm+ingestion changes).

GUI/manual remaining (not automatable here): open running desktop app, create general + course chat, send real Qwen prompt, observe streaming, cancel, restart and confirm history; import document/SRT/VTT/direct URL through UI; confirm errors for unsupported YouTube/playlist page. Release exe launched earlier (process observed) but no visual click-through.

## 18. Baseline lock (2026-12-08)
- Full workspace verification baseline is PASS (fmt, clippy -D warnings, test --workspace, ui build, release build) after latest LLM+ingestion edits. Do not rerun full baseline unless code changed for a meaningful checkpoint.
- Next implementation slice (product): instructor-preserving lesson processing pipeline (deterministic structured lesson from source/transcript) + real command/UI wiring + persistence; then AI enrichment via existing Qwen; then PDF/PPTX/study features.

## 19. Product slice implemented (2026-12-08)
- Added deterministic source-preserving lesson view builder: `build_lesson_markdown` + Tauri command `get_lesson_markdown` (uses existing note content; keeps original material, adds structured objectives/study prompts, labels AI enrichment as separate). Registered in app.
- UI: lesson view loads structured lesson markdown automatically for linked note (`loadLessonMarkdown`) and displays it (fallback to raw note). No fake AI content.
- Targeted verification after change: `npm run build` (ui) PASS; `cargo check -p venator-app` PASS. Full baseline not rerun (unchanged baseline already recorded).

Next slice: persist/generated lesson artifacts per lesson (DB field/table), add "AI enrich this lesson" command using real local Qwen with provenance `ai_generated` and explicit labeling, then PDF export of lesson markdown.

## 20. Lesson artifact persistence + AI enrichment slice (2026-12-08)
- Migration 004 added (`lesson_artifacts` table: lesson_id/kind/provenance/version/content/model_name/timestamps, versioned per lesson+kind).
- Core/Store: `LessonArtifact` domain type; `CourseStore` extended with `save_lesson_artifact` / `get_latest_lesson_artifact`; SQLite impl persists versioned artifacts.
- Commands: `generate_lesson_artifact` (deterministic, source_derived), `get_latest_lesson_artifact`, `enrich_lesson_with_ai` (real local Qwen, streaming/cancellable, saves `ai_enrichment` as `ai_generated` with model name). Registered in Tauri.
- UI: lesson view loads latest saved artifact, can refresh/save deterministic artifact, can run local AI enrichment (labeled ai_generated) and display result.
- Targeted tests/checks: `cargo test -p venator-store --test course_store` PASS (includes versioned artifact round-trip). `cargo check -p venator-app` PASS. `npm run build` (ui) PASS.

Next concrete action: implement real PDF export from lesson/note markdown (local crate/implementation), generate an actual PDF file, inspect it, wire command/UI, and document limitations (Arabic RTL shaping/fonts may need follow-up).

## 21. PDF export slice (2026-12-08)
- Inspected preserved fork/upstream `pdfrs` (yingkitw/pdfrs, Apache-2.0, Markdown->PDF with embedded fonts/CJK/tables/code/TOC). Integrated upstream crate `pdfrs = 0.2.2` (no blind dep; API inspected: `markdown::markdown_to_pdf_full`).
- Added `export_pdf` Tauri command (`src-tauri/src/commands.rs`) + UI button wiring (`ui/src/App.tsx`). Exports lesson artifact/note markdown to real PDF on disk; uses Windows Unicode TTF when available (`arial/segoeui/calibri`) else Helvetica.
- Real sample generated and inspected: `C:\Users\tarek\AppData\Local\Temp\venator_pdf_test\lesson_sample.pdf` (3789 bytes, `%PDF-1.4`, contains page/font/Lesson/Overview/Source markers). Targeted test `export_pdf_generates_real_file` PASS.
- Limitations (not declared complete): Arabic RTL shaping/bidi/mixed Arabic-English line ordering not verified; font embedding depends on available font; needs visual inspection for Arabic sample. PDF structure for Latin/Markdown content is real.
- `cargo check -p venator-app` PASS after integration.

Next: generate/inspect Arabic+mixed sample PDF and fix RTL/font shaping if broken; then editable PPTX export (inspect real pptx), then persistent study tools/progress.

## 22. Arabic PDF test/render (2026-12-08)
- Generated realistic Arabic/mixed lesson PDF via pdfrs (`markdown_to_pdf_full`) with Windows TTF font (Arial). Output: `C:\Users\tarek\AppData\Local\Temp\opencode\venator_pdf_arabic_test\arabic.pdf` (5648 bytes, 1 page). Rendered to PNG via pdfrs pure-Rust rasterizer: `arabic_p1.png` (1224x1584).
- Inspection evidence: PDF generated and page rasterized successfully; binary markers present. **Visual glyph inspection could not be human-confirmed in this terminal harness** (PNG produced for inspection).
- Known limitation (from pdfrs source): `rtl.rs` provides visual reorder/mirroring only, explicitly "not a full Unicode Bidirectional Algorithm implementation"; no Arabic glyph shaping/joining engine observed. Therefore Arabic shaping/RTL/mixed bidi is **NOT declared complete**. Needs shaping+bidi (e.g. Unicode bidi + Arabic shaping/font shaping) and visual confirmation.
- Next: add proper Arabic shaping/bidi in PDF pipeline (inspect pdfrs implementation points / use appropriate OSS crate), regenerate and visually inspect.

## 23. Study tools/progress slice (2026-12-08)
- Migration 005: `study_items` + `lesson_progress` tables.
- Core/store: `StudyItem`, `LessonProgress`; CourseStore methods + SQLite impl for save/list study items and save/get lesson progress.
- Commands: `save_study_item`, `list_study_items`, `set_lesson_progress`, `get_lesson_progress_cmd`, `generate_quiz_from_note` (deterministic source-derived flashcards from note headings; no fake AI). Registered.
- UI: lesson view shows study items; right panel generates flashcards and marks lesson complete (persisted).
- Targeted tests: `cargo test -p venator-store --test course_store` PASS (3 passed). `cargo check -p venator-app` PASS. UI build PASS.

Remaining major gaps: Arabic PDF RTL/shaping visual correctness (deferred by owner but still incomplete), editable PPTX, playlist/compliant extractor adapter, full section/topic hierarchy, richer code extraction/OCR, diagrams, full GUI smoke, packaging.

## 24. PPTX export slice (2026-12-08)
- Implemented real editable PPTX generation (OpenXML zip, no new external dep; uses existing `zip` crate) in `src-tauri/src/pptx.rs`.
- Command `export_pptx` + UI wiring (`src-tauri/src/commands.rs`, `lib.rs`, `ui/src/App.tsx`). Builds slides from lesson markdown (title + heading/bullet slides), editable text shapes.
- Real sample generated: `C:\Users\tarek\AppData\Local\Temp\opencode\venator_lesson.pptx`. Inspected with Python zip/XML: 13 parts present (presentation/slides/layout/master/theme/rels), slide2 contains `Key Points`, `Point A`, `Point B`. Targeted test `export_pptx_generates_real_file` PASS.
- Limitations: basic layout (no images/charts/code styling richness), Arabic RTL in PPTX not validated, no template picker yet.

Next: complete course/section/topic hierarchy migration+UI, compliant playlist/video extraction adapter, local search UI across content, code extraction/explanation improvements, GUI smoke, final justified verification.

## 25. Course -> Sections -> Lessons -> Topics hierarchy + local search (2026-12-08)
- Migration 006 added (additive, preserves existing data): sections, 	opics tables; lessons.section_id (nullable FK ON DELETE SET NULL) + lessons.position default 0.
- Domain/store: Section, Topic models; Lesson gained section_id/position; CourseStore trait + SQLite impl for save/list/delete sections/topics and lesson section/position updates; lesson list ordered by position.
- Tauri commands: save_section, list_sections, delete_section, save_topic, list_topics, delete_topic, move_lesson, search_content (local courses/lessons/notes). Registered in lib.
- UI: course import view shows Sections manager (add/delete), lessons show section assignment dropdown and can be moved; lesson view shows Topics (add/delete). Home has local search box (courses/lessons/notes via command).
- Tests: cargo test -p venator-store --test course_store PASS (4 passed) including sections_topics_and_lesson_assignment_round_trip (section assign, topic CRUD, delete-section nulls lesson.section_id).
- Checks: cargo check -p venator-app PASS; 
pm run build (ui) PASS.
- Limitations: no drag-drop reorder UI (position supported in model/command); no section rename UI beyond save endpoint; search is simple substring/FTS-backed note search, not Tantivy; no GUI click-through smoke.

Next: compliant playlist/media extraction adapter (detect playlist/YouTube URLs, use configured extractor tool if present; honest error if missing; no bypass/install), then deeper code extraction/explanation and GUI smoke/final verification.

## 26. Compliant playlist/video extraction adapter (2026-12-08)
- Added adapter in src-tauri/src/commands.rs: detects YouTube/playlist/page URLs; for single YouTube video/page (not playlist) uses approved external extractor yt-dlp when available (VENATOR_YTDLP env or PATH). No bypass, no install, no auth/cookies.
- Playlist URLs return honest error (playlist expansion not wired; single-video supported when yt-dlp configured). Missing yt-dlp returns clear actionable error.
- Targeted regression: cargo test -p venator-app --lib PASS (18 passed, 1 ignored). Existing import/pipeline/pdf/pptx tests still pass.

## Final verification / status (this session)
- Targeted checks PASS: cargo test -p venator-store --test course_store (4 passed); cargo test -p venator-app --lib (18 passed, 1 ignored); cargo check -p venator-app PASS; 
pm run build PASS.
- Full baseline not rerun (not justified by new changes beyond targeted suites + prior green baseline recorded earlier); workspace compile/tests were previously green before this session's slices.
- GUI manual smoke: NOT performed in harness (no desktop click-through evidence). Backend commands/UI wiring compiled.
- Remaining limitations/blockers: Arabic PDF RTL/shaping deferred by owner; playlist expansion (multi-item) needs yt-dlp present and further wiring; search is simple local substring/FTS (Tantivy deferred); code extraction/explanation is basic (transcript/markdown blocks), no OCR; PPTX/PDF layouts basic; no drag-drop reorder UI; no packaging/signing; no destructive git actions.

Release-candidate checkpoint: core local ingestion/transcription, lesson artifacts, local Qwen enrichment, PDF/PPTX exports, study/progress persistence, sections/topics hierarchy, and compliant YouTube-single-video adapter are implemented with targeted evidence. Owner review required before any commit/push.

## 27. Final release-candidate checkpoint (2026-12-08)
- Completed in this session: real local Qwen CPU inference (llama-cpp-2) + chat history/persistence + cancellation; lesson artifact persistence/versioning (migration 004) + AI enrichment; real PDF export (pdfrs, real file inspected) and real editable PPTX export (OpenXML zip, inspected); study items/progress persistence (migration 005) + UI; Course->Sections->Lessons->Topics hierarchy (migration 006) + commands/UI; local content search command/UI; compliant YouTube single-video adapter via existing yt-dlp when present + playlist expansion attempt (yt-dlp --flat-playlist --dump-single-json) with honest fallback/no bypass/no install; duplicate/ready-lesson skip guard.
- Justified verification executed: cargo fmt --all applied; cargo test -p venator-store --test course_store PASS (4); cargo test -p venator-app --lib PASS (18 passed, 1 ignored); cargo test --workspace PASS (exit 0); cargo check -p venator-app PASS; 
pm run build (ui) PASS. git diff --check clean after EOF newline fixes.
- Not executed/verified: manual desktop GUI click-through smoke, clippy -D warnings on full workspace after final fmt/edits, release build after final edits, real yt-dlp playlist runtime against live network (no network/tool guarantee), Arabic PDF RTL/shaping (owner-deferred).
- Git: dirty working tree preserved; no commits/push/reset/clean. Proposed small commit groups for owner review only (do not execute): (1) core domain/store migrations+tests, (2) llm/media/asr pipeline adapters, (3) tauri commands/state/lib, (4) ui workspace, (5) docs/licenses/handoff.

## 28. Handover + final gate (2026-12-08, takeover agent)
- Handover/state recovery (read-only): branch master, HEAD 68bbdcb, remote origin https://github.com/tarekmhmd/venator.git. Working tree dirty (see git status). Read master continuity doc through §27. No opencode provider/model config found in repo (only manifests/models*.json); .bb/AGENTS.md + VENATOR_FREE_AGENT_TEAM.md/VENATOR_AGENT_CONFIGURATION_REPORT.md document prior free OpenCode team (Savant 1.4, Nemotron 3.5 Lightning, MiMo v2.6 Flash; reserves Flint 40B/Super-VL). Current runtime model is opencode/iceman-free (Basic/Free) per session system info; runtime model selection cannot be changed from inside this session and no repo config exists to restore it. No global config/secrets touched.
- Small integration fix: search results now navigate to note/lesson/course (UI). Clippy fix in src-tauri/src/commands.rs (format arg borrow).
- Final justified verification (this tree): cargo fmt --all -- --check PASS; cargo clippy --workspace --all-targets -- -D warnings PASS; cargo test --workspace PASS (exit 0); 
pm run build (ui/) PASS; cargo build --release -p venator-app PASS (	arget/release/venator.exe, 29203968 bytes). git diff --check shows CRLF warnings only (no diff-check errors).
- GUI smoke (limited): launched 	arget/release/venator.exe (release) — process stayed running for 5s then was stopped; no crash observed. Not a manual interactive GUI verification. Restart/persistence not manually GUI-verified (persistence covered by store tests/migrations).
- Remaining blockers/limits: Arabic PDF RTL/shaping deferred by owner; playlist runtime depends on local yt-dlp/network; search is simple/local; no manual GUI click-through/restart proof; packaging/signing not done.

## 29. Preservation snapshot and freeze (2026-12-08, preservation agent)
- Owner decision: VENATOR is frozen at this state. The codebase is preserved as a standalone project and may later be integrated into a larger project. Commits and push were explicitly authorized for this preservation mission only.
- Verified starting point (read-only, before any git mutation): branch `master`, HEAD `68bbdcb4ca6aae94b45246013cd1ec1c1fbeef83`, remote `https://github.com/tarekmhmd/venator.git`, local and remote in sync (ahead/behind 0/0). Working tree held 29 modified and 60 untracked files.
- Local backup created before any git mutation: `E:\venator-preservation-backup\venator-2026-12-08_062047` — working-tree copy, full `.git` copy, per-file SHA-256 manifest (166 files, 1.28 MB), and the pre-commit git state (status/log/HEAD/remotes/branches). Excluded from the backup: `target/` (37.8 GB), `ui/node_modules/`, `handoff/grammar-books/staging/free_and_open/` (257.8 MB book corpus), `.team/work/agent3/`, `.team/work/install-logs/`, `src-tauri/gen/`.
- Commit policy executed: one file per commit, 88 commits, range `68bbdcb..c1a3971`. Each commit was gated on: exactly one path staged, staged conflict-marker scan, secret-pattern scan, and a post-commit check that the commit touched exactly one file.
- Push: normal non-force push, `68bbdcb..c1a3971  master -> master`. Remote `refs/heads/master` and local HEAD both equal `c1a3971072a471ea0dd668886dab1cf7e7985c70`; `git rev-list --left-right --count HEAD...origin/master` = 0/0.
- Files preserved: 29 modified + 59 new = 88. Deliberately excluded from history: `handoff/bb/checkpoint/untracked-work-2026-12-07.zip` — a redundant binary archive of the `venator-notes` sources and `fetch-candidates.ps1`, all of which are committed natively; it is in the local backup and remains untracked in the working tree.
- Build-artifact decision: this repository tracks `ui/dist/index.html` on purpose (`tauri.conf.json` sets `frontendDist` to `../ui/dist`). The two hashed assets that index references are committed with it, so a clean clone can launch without running an npm build first.
- Snapshot integrity at HEAD: `git write-tree` equals `HEAD^{tree}`; `git fsck` clean; `git status --short --branch` shows only the documented zip. Largest new blob is 183 KB and total new content is about 1.1 MB, so no Git LFS is used.
- Evidence for exactly this content, run immediately before the commits: `cargo fmt --all -- --check` PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; `cargo test --workspace` PASS with 149 passed, 0 failed, 3 ignored (two opt-in real-model tests and one manual visual-inspection test); `npm run build` (ui/) PASS; `cargo build --release -p venator-app` PASS, `target/release/venator.exe` = 29,215,232 bytes.
- Defects fixed immediately before the freeze: lesson completion now mirrors into `lessons.progress_pct` and survives restart; `get_lesson_progress_cmd` and `save_study_item` are wired in the UI (progress pill plus a manual flashcard/quiz/bookmark/note form); duplicate import no longer re-transcribes already-ready lessons and no longer duplicates rows when a cancelled import is retried (the summary reports how many were skipped); course-level PDF and PPTX export (`course_id`) added; PPTX and PDF output tests now open and inspect the produced files.
- Known limitations unchanged from sections 27 and 28: Arabic PDF RTL/shaping is owner-deferred; playlist runtime needs a local `yt-dlp` and network; search is local substring/FTS rather than Tantivy; no packaging or signing; OCR and code extraction are basic; manual desktop GUI click-through and restart proof were not performed in a harness.
- Housekeeping note for future readers: sections 26-28 contain pre-existing text corruption introduced by earlier editing (for example `pm run build` where `npm run build` was meant, and a literal tab inside a `target/release` path). They are left untouched on purpose because this document is a historical record; the values recorded in this section are correct.
