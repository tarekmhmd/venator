# A-requirements.md — Venator AI Requirements Audit

## Pipeline in one line
Media → VAD → ASR → **LLM `notes_prompt`** → Markdown summary+action-items → `Note` → SQLite + export.

## Deterministic vs Model‑driven split

| Sub-task                | Classification                     | Justification (data shape)                                                                                                                                        |
|------------------------|--------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Summary**            | **Model** (LLM)                     | `notes_prompt` explicitly hands the entire transcript to the LLM; no deterministic pass consumes the `Transcript` fields before the LLM call.                  |
| **Action items**       | **Model** (LLM)                      | Prompt requests "action items"; cue‑phrase detection could be added later but today the LLM is the sole producer.                                                  |
| **Decisions**         | **Not in scope**                     | No stage or prompt extracts decisions from the transcript.                                                                                                          |
| **Titles**             | **Deterministic**                    | `default_title()` uses `file_stem()`; `request.title` overrides. No LLM involvement.                                                                             |
| **Tags**               | **Deterministic**                    | Hard‑coded `vec!["auto"]` at `pipeline.rs:99`.                                                                                                                    |
| **Search**             | **Deterministic**                    | SQLite FTS5 inverted index; no model needed.                                                                                                                      |
| **Q&A**                | **Not in scope**                     | No question‑answering stage exists.                                                                                                                                |
| **Translation**        | **Not in scope** (ASR `translate` flag only) | ASR config has `translate: bool` but it routes to Whisper for EN translation, not to the LLM.                                                                    |
| **Diarization**        | **Excluded from v1**                 | Blocker B8; `TranscriptSegment.speaker` is `Option` but never populated by the pipeline.                                                                          |

### Deterministic‑only deliverables
- **Extractive summarisation**: sentence‑score by position/frequency (custom Rust or `rake-rs`/`-textrank` crates).
- **Cue‑phrase action‑item detection**: regex for "we should/need to/must", "ought to", etc.
- **Keyphrase extraction**: RAKE (`rake-rs` crate) or TextRank for candidate importance.
- **Speaker‑turn templating**: `TranscriptSegment { start_ms, end_ms, text, speaker: Option<String> }` already provides the shape; a deterministic pass could tag segments from VAD overlap or user‑selected speakers.

### Memory & context
- **One‑transcript per note**: the pipeline processes a single audio file → one `Note`. No conversation memory across sessions is required by the current design; each stored `Note` is an independent record (`title`, `body`, `tags`, `created_at_ms`).
- Context beyond one transcript is not modelled; the `NotesDoc` aggregates sections but each note is self‑contained.

### Top 3 findings
1. **The LLM is the only AI component** — the pipeline’s entire "intelligence" resides in `notes_prompt` + `LlamaLlm::complete`. All other stages (VAD, ASR, title, tags, search, export) are purely deterministic Rust.
2. **No conversation or cross‑session memory** is designed in; each transcript produces a standalone note. Any future multi‑session context would require a new trait or extension to `ModelManager`/`Store`.
3. **Diarization and translation are explicitly excluded from v1** (blockers B8 and the ASR `translate` flag routing to Whisper, not the LLM). The `speaker` field on `TranscriptSegment` exists but is never populated, and the `translate` config option feeds Whisper, not the LLM.

*All claims are traceable to source files: `pipeline.rs`, `domain.rs`, `config.rs`, `traits.rs`, `llama.rs`, `mock.rs`, `export.rs`, `VENATOR_ENGINEERING_PROGRESS.md` (blocker B8).*