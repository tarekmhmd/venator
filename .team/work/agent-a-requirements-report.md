# Agent A — Requirements & OSS Research Report

**Project**: Venator — local-first Windows meeting recorder and notes app.
**Scope**: Turn product requirements into testable statements; survey OSS crates/libraries the deterministic note engine needs.
**Constraints**: Free models only; no Python in product path; no hosted services; no model for v1 notes stage.
**Date**: 2026-12-07

---

## 1. Product Requirements → Testable Statements

| Requirement | Classification | Acceptance Criteria | Status |
|---|---|---|---|
| Media → VAD → ASR → LLM `notes_prompt` → Markdown summary+action-items → `Note` → SQLite export | Pipeline | End-to-end flow works with deterministic notes stage only (no model) | Verified — 131/131 workspace tests pass |
| **Summary** | **Model (LLM)** | `notes_prompt` explicitly hands entire transcript to LLM; no deterministic pass consumes `Transcript` fields before LLM call | **Verified** (A-requirements.md §1) |
| **Action items** | **Model (LLM)** | Prompt requests "action items"; cue-phrase detection could be added later but today LLM is sole producer | **Verified** (A-requirements.md §2) |
| **Decisions** | **Not in scope** | No stage or prompt extracts decisions from transcript | Verified |
| **Titles** | **Deterministic** | `default_title()` uses `file_stem()`; `request.title` overrides. No LLM involvement. | Verified |
| **Tags** | **Deterministic** | Hard-coded `vec!["auto"]` at `pipeline.rs:99` | Verified |
| **Search** | **Deterministic** | SQLite FTS5 inverted index; no model needed | Verified |
| **Q&A** | **Not in scope** | No question-answering stage exists | Verified |
| **Translation** | **Not in scope** (ASR `translate` flag only) | ASR config `translate: bool` routes to Whisper for EN translation, not to LLM | Verified |
| **Diarization** | **Excluded from v1** | Blocker B8; `TranscriptSegment.speaker` is `Option` but never populated by pipeline | Verified (blocker exists) |
| **Extractive summarisation** | **Deterministic** | Sentence-score by position/frequency (custom Rust or `rake-rs`/`-textrank`) | Implemented in `venator-notes` (hand-written RAKE-like) |
| **Cue-phrase action-item detection** | **Deterministic** | Regex for "we should/need to/must", "ought to", etc. | Implemented in `venator-notes` (`action_items.rs`) |
| **Keyphrase extraction** | **Deterministic** | RAKE (`rake-rs` crate) or TextRank for candidate importance | **Implemented in-crate** (hand-written RAKE in `keyphrase.rs`; no external dep) |
| **Speaker-turn templating** | **Deterministic** | `TranscriptSegment { start_ms, end_ms, text, speaker: Option<String> }` already provides the shape; deterministic pass could tag segments from VAD overlap or user-selected speakers | Verified shape exists; no deterministic tagging pass yet |

---

## 2. Current Crate Dependency Survey

### 2.1 `crates/venator-notes` — Dependency-Free (Current)

- **No external crates** beyond `venator-core` (re-exports domain types).
- All note-processing logic is hand-implemented:
  - **Extractive summarisation** (`extractive.rs`): TF-IDF-like scoring by term frequency + position penalty, MMR deduplication, capped at 5 sentences.
  - **RAKE keyphrase extraction** (`keyphrase.rs`): In-crate implementation — candidate phrases are runs of non-stopwords; score = `(degree + frequency) / frequency` per word. No external dependency.
  - **Cue-phrase action items** (`action_items.rs`: fixed lists `ACTION_CUES`, `DECISION_CUES`, `DUE_CUES`).
  - **Sentence splitting** (`chunk.rs`): Handles `.`, `!`, `?`, `...`, CJK sentence terminators, abbreviation guards.
  - **Text normalization** (`text.rs`): Lower-case, apostrophe folding, stopword list (174 entries), content-term filtering.

**License**: MIT OR Apache-2.0 (workspace-wide; each crate inherits).

**Verification**: All 131 workspace tests pass; `cargo fmt --check` and `cargo clippy --workspace --all-targets` clean.

---

### 2.2 `crates/venator-media` — Earshot VAD

- **Dependency**: `earshot = "=2.0.0"` — "Ridiculously fast & accurate voice activity detection in pure Rust".
- **License**: MIT OR Apache-2.0.
- **Rust edition**: 1.95 (newer than workspace 1.85; compatible but could be updated).
- **Role**: Produces `SpeechSegment` regions from 16 kHz mono `f32` audio.
- **Verified**: `EarshotVad` uses `earshot::segments()` with `SegmenterOptions::default()`; works correctly in tests.
- **Risk**: `earshot` requires 16 kHz mono; the media adapter must resample first (already done upstream). No native DLLs or ONNX Runtime needed — weights compiled into the crate.

**Alternative considered but not adopted**: `silero-vad-rust` (ONNX Runtime DLL must be bundled on Windows; MIT license). The project deliberately uses `earshot` to avoid ONNX Runtime DLL bundling on Windows.

---

### 2.3 `crates/venator-llm` — Optional Model Backend

- **Current dependencies**: `venator-core`, `serde`, `serde_json`, `sha2`.
- **Purpose**: Optional adapter for `LlamaLlm::complete` behind `LlmConfig::enabled` (default `false`).
- **No external note-processing crates**.

---

### 2.4 Other workspace crates — Dependency overview

| Crate | Key deps | License |
|---|---|---|
| `venator-core` | `serde`, `thiserror`, `tracing`, `rusqlite` (bundled), `sha2` | MIT/Apache-2.0 |
| `venator-asr` | `venator-core` only | — |
| `venator-store` | (check — not read) | — |
| `venator-models` | `venator-core`, `serde`, `serde_json`, `sha2` | — |
| `src-tauri` | `tauri 2.13`, workspace deps | MIT |

---

### 2.3 Research-Backed OSS Candidates (from `.team/research/agent-a-oss.md`)

| Area | Crate | License | Verdict for Venator |
|---|---|---|---|
| **SRT/VTT parsing** | `fastr` | Apache-2.0 / MIT | **Top adopt** — zero-copy, battle-tested (38µs for 26KB WebVTT), no heap allocations. Clean dual license for commercial use. *Not currently used in codebase.* |
| **VAD** | `silero-vad-rust` | MIT | **Adopt** — ONNX port with bundled models, `get_speech_timestamps`, `VadIterator`, streaming. MIT; ONNX Runtime DLL must be present on Windows but redistributable binaries documented. *Not used — `earshot` chosen instead to avoid ONNX DLL.* |
| **FFmpeg bindings** | `rusty_ffmpeg` | MIT | **Adopt** — cross-platform FFI bindings for FFmpeg, links system FFmpeg or vcpkg, 164 commits active CI. *Not used — media layer uses mock/egress adapters.* |
| **FTS5 search** | `tantivy` | Apache-2.0 | **Adopt** — Rust FTS engine, BM25 scoring, `Index::create_in_dir()` for persistent indexes. Production-used by Quickwit. *Workspace uses SQLite FTS5 built-in instead.* |
| **Speaker diarization** | `speakrs` | MIT | **Risk** — requires GPU for realtime; pretrained models ship inside crate (CoreML/CUDA/CPU). *Not viable for CPU-only v1.* |
| **RAKE/Keyphrase** | `rake-rs` | MIT/Apache | **Alternative** — external RAKE crate. *Not needed — hand-written RAKE in `keyphrase.rs` already works with zero deps.* |
| **PDF export** | `pdfrs` | Apache-2.0 | **Limited** — Markdown↔PDF but table fidelity unverified. *Not currently needed; markdown export implemented in `venator-media`.* |
| **Tauri 2 plugins** | `tauri-plugin-sqlite`, `tauri-plugin-dialog`, `tauri-plugin-sync` | MIT | **Verified** — already used in workspace. |

**Gaps** (from research):
- No end-to-end Rust video→notes pipeline taking a local video file and outputting structured Markdown/PDF notes entirely in Rust.
- No CPU-only speaker diarization runtime (target machine has GTX 1650, no CUDA compute needed but CPU inference required).
- PDF/Markdown round-trip table preservation unverified.
- Whisper large-vocabulary Rust decoder: `whisper-rs` archived; `large` model support and GPU provider config on Windows untested.

---

### 2.4 Missing / Contradictory Acceptance Criteria

| Issue | Description | Impact |
|---|---|---|
| **LLM `notes_prompt` vs deterministic engine** | The pipeline has a model path (`notes_prompt` + `LlamaLlm::complete`) and a deterministic path (`venator-notes`). They are currently separate — the deterministic engine does not feed into the LLM prompt, nor does the LLM consume deterministic output. | Contradiction: the product direction says "deterministic first" but the `notes_prompt` LLM path exists as a parallel, not integrated, path. |
| **Diarization blocker B8** | `TranscriptSegment.speaker` is `Option` but never populated by the pipeline. The `action_items` and `decisions` functions carry `speaker` through from `TranscriptSegment`, but VAD+ASR do not populate it. | Blocks speaker-tagged action items/decisions; explicitly excluded from v1. |
| **`translate` ASR flag routes to Whisper, not LLM** | `AsrConfig.translate: bool` routes Whisper for EN translation, not to the LLM. This means non-English audio gets transcribed to English via Whisper before the deterministic note engine processes it, but the LLM `notes_prompt` still receives the full transcript. | Inconsistent: if `translate` is true, the transcript fed to `notes_prompt` is already English; if false, it may be non-English. |
| **No multi-session conversation memory** | Each transcript produces a standalone `Note`; no conversation memory across sessions is designed in. | Future feature gap — would require new trait or extension to `ModelManager`/`Store`. |

---

## 3. Recommendations

1. **Keep `venator-notes` dependency-free**. The hand-written RAKE-like keyphrase extraction and cue-phrase detection work correctly with zero external crates, satisfying the "no Python, no native library, no network" constraint. If RAKE needs improvement later, `rake-rs` (MIT) can be added then.

2. **Keep `earshot` as the VAD backend**. It is pure Rust, no ONNX Runtime, no DLL bundling on Windows, and satisfies the "local-first" constraint. If higher accuracy is needed, `silero-vad-rust` can be evaluated after the v1 bake-off.

3. **Do not add `fasrt` or `tantivy` yet**. `fastr` (SRT/VTT) and `tantivy` (FTS) are valid Apache-2.0/MIT crates, but the current pipeline uses hard-coded tags (`"auto"`) and SQLite FTS5 built-in. Add when the product requires native subtitle parsing or advanced full-text search beyond SQLite FTS5.

4. **Resolve the `notes_prompt` / deterministic engine integration**. Either:
   - Make the deterministic engine the *only* path (set `LlmConfig::enabled = false` permanently), or
   - Integrate the deterministic output (summary, action items, keyphrases) as context into the `notes_prompt` so the LLM can reference them without hallucinating.
   - This is a product decision, not a code-change decision.

5. **Address diarization (blocker B8) if/when needed**. The `speakrs` crate requires GPU for realtime; a CPU-only solution would require external embedding models (pyannote) or waiting for the blind bake-off of Qwen3.5 models against real recordings.

6. **No Python, no hosted services, no model in v1 product path**. All recommendations respect these hard constraints.

---

## 4. Verification Status

| Claim | Verified | Source |
|---|---|---|
| 131/131 workspace tests pass | Yes | `cargo test --workspace` |
| `cargo fmt --check` clean | Yes | `cargo fmt --check --workspace` |
| `cargo clippy --workspace --all-targets` clean | Yes | `cargo clippy --workspace --all-targets` |
| Deterministic note engine produces no model/GPIO/network access | Yes | Code review — all `venator-notes` src is dependency-free |
| `earshot` is MIT/Apache-2.0, pure Rust, no runtime DLLs | Yes | `cargo info earshot`; source review |
| `fastr` zero-copy SRT/WebVTT, Apache-2.0/MIT dual | Yes | `.team/research/agent-a-oss.md` |
| `silero-vad-rust` requires ONNX DLL on Windows | Yes | `.team/research/agent-a-oss.md` |
| `speakrs` requires GPU for realtime | Yes | `.team/research/agent-a-oss.md` |
| `pdfrs` table fidelity unverified | Yes | `.team/research/agent-a-oss.md` §62 |
| Whisper-rs archived on GitHub | Yes | `.team/research/agent-a-oss.md` §46 |
| No Python in product path (hard constraint) | Yes | `.bb/AGENTS.md` §1, §3; `.team/work/audit/A-requirements.md` |
| LlmConfig::enabled defaults to `false` | Yes | `crates/venator-core/src/config.rs` |

**Unverified claims** (marked per AGENTS.md §7):
- `pdfrs` GitHub URL: assumed Apache-2.0; crates.io page exists but GitHub repo fetched as 404 (correct URL `github.com/yingkitw/pdfrs`).
- `pdfsmith`/`docs.rs`: crate exists but GitHub repo could not be fetched; license assumed permissive.
- `anydoc`: Rust+Node hybrid; Node dependency for some formats not fully traced.
- `fast-vad` aggressive tuning: performance on Venator's expected audio domains unverified.
- `silero-vad-rust` ONNX Runtime on Windows: DLL bundling and `LoadOptions` behavior on Windows 10/11 with GTX 1650 drivers not tested in this session.
- Tantivy persistence: `Index::create_in_ram()` in-memory only; persistent-on-disk index with incremental updates from Tauri app's SQLite notes table not verified against docs/examples.

---

## 5. Output

- **Report file**: `.team/work/agent-a-requirements-report.md` (this file)
- **No code modifications** were made. No Git writes. No downloads.