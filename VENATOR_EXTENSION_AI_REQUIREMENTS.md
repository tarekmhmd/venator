# VENATOR — Extension AI Requirements (derived from evidence)

Status: **research only.** No model weights were downloaded for this audit, no source
was changed, no architecture decision is enacted. Owner approval is required before
implementation (see `VENATOR_EXTENSION_MODEL_DECISION.md` §9).

Date: 2026-12-07 · Coordinator: `opencode/deepseek-v4.1-flash-free`
Contributors: Agent A (`nemotron-3.5-lightning-free`), Agent C (`flint-40b-free`),
Agent D (`iceman-free`), Agent B (`mimo-v2.6-flash-free`).

---

## 0. Premise correction: there is no "extension" or "plugin"

The brief asks about "Venator's own extension/plugin". **No such component exists,
and none is specified anywhere in the repository.** Checked:

| Looked for | Where | Result |
|---|---|---|
| Extension/plugin manifest (`manifest.json`, `plugin.toml`, `tauri.conf.json → plugins`) | repo root, `src-tauri/`, `ui/` | none; the only "plugin" strings in the docs are Tauri framework plugins (`tauri-plugin-fs`, `-dialog`, `-shell`, `-notification`, `-updater`, `-store`) — ordinary dependencies |
| Plugin/extension trait | `crates/venator-core/src/traits.rs` | 5 traits only: `Media`, `Vad`, `Asr`, `Llm`, `Store` |
| Extension host, JS bridge, sandbox | `src-tauri/src/` | 5 modules: `commands`, `jobs`, `pipeline`, `state`, `main` |
| Any doc section on extensions | all 15 `*.md` | only `tauri-plugin-*` dependency discussion |

So the correct object of this audit is **Venator's in-app AI stage**: the transcript →
notes step inside the one pipeline. Everything below is about that. If the owner did
mean a separable extension (a thing users install), that is a *new product decision*,
not something recoverable from the repo, and it is not assumed here.

---

## 1. What the AI stage is actually asked to do

The whole application is one linear job (`src-tauri/src/pipeline.rs:21-112`):

```
probe ─→ decode 16 kHz mono ─→ VAD ─→ ASR ─→ LLM ─→ store ─→ export
 media      ffmpeg             earshot  whisper  notes   sqlite   markdown
```

The AI stage is exactly one call (`pipeline.rs:63-75`):

```rust
let prompt = notes_prompt(&transcript);
let answer = state.llm.complete(&prompt, &LlmConfig::default(), &progress, cancel, &mut |t| …)?;
```

and the prompt is a single sentence (`pipeline.rs:114-122`):

> "You are a meeting-notes assistant. Summarise the transcript into concise notes
> with a summary and action items. Reply in Markdown."

The answer is then **stored verbatim twice** — as `NotesDoc.summary` and as the body of
one `NoteSection` (`pipeline.rs:85-93`), and its text becomes the note `body`
(`pipeline.rs:95-102`).

### Input

`Transcript` (`crates/venator-core/src/domain.rs:87-95`):

| Field | Type | Populated today |
|---|---|---|
| `segments[]` | `{start_ms, end_ms, text, speaker: Option<String>}` | yes, except `speaker` |
| `language` | `Option<String>` | by ASR |
| `duration_ms` | `u64` | by ASR |

`Transcript::text()` (`domain.rs:97-107`) **flattens every segment into one
whitespace-joined string and drops all timestamps and speaker identity.**
That single design fact drives most of the recommendations below: the model cannot
cite timestamps and cannot attribute statements, because it never sees them.

### Output

`Note` (`domain.rs:145-156`): `title`, `body`, `tags[]`, `created_at_ms`,
`updated_at_ms`. `title` is the file stem (`pipeline.rs:124-130`), `tags` is the
literal `vec!["auto"]` (`pipeline.rs:99`).

So the *contracted* output of the AI stage is **one Markdown blob** that must contain
a summary and action items. Nothing else is consumed by anything downstream.

---

## 2. Which operations need intelligence

| Operation | Needed by design? | Can plain code do it? | Evidence / note |
|---|---|---|---|
| Media probe, decode, resample | no | yes | shell out to `ffmpeg` (`crates/venator-media/src/ffmpeg.rs`) |
| Voice activity detection | no | yes — and already is | `earshot` 2.0.0, neural but not an LLM |
| Transcription | no (it is a model, but a *specialised* one) | no | whisper.cpp, `ggml-large-v3-turbo-q5_0.bin` |
| Note title | no | yes, already | `file_stem()` (`pipeline.rs:124`); could be improved deterministically |
| Tags | no | yes | hard-coded today; keyphrase extraction can replace it |
| Search over notes | no | yes, already | SQLite FTS5, 15 passing store tests |
| **Summary** | **questionable** | **yes, extractively** | extractive sentence ranking over `TranscriptSegment`s loses no facts and needs 0 MB of VRAM |
| **Action items** | **questionable** | **yes, by cue phrase** | "I'll / we should / can you / by Friday" patterns plus the speaker field hit the majority of real meeting action items; measured precision is the open question |
| **Decisions** | not in scope | — | no prompt, no field, no test asks for it |
| **Q&A over notes** | not in scope | — | no stage, no UI surface |
| **Cross-session memory** | **no** | — | a `Note` is self-contained; `transcript` is stored inside `NotesDoc` but never re-read by the pipeline |
| **Conversation** | **no** | — | `Llm::complete` is one-shot; there is no message list, no history parameter (`crates/venator-core/src/traits.rs:61-75`) |
| **Translation** | not needed | — | `AsrConfig.translate` routes to Whisper, not the LLM |
| **Diarization ("who said what")** | wanted, unsolved | specialised model | excluded from v1 (`VENATOR_ENGINEERING_PROGRESS.md`, blocker B8); `speaker` is `Option` and never filled |

### What this means

The only two things the LLM is doing are **summarising** and **listing action items**.
Both are *transformations of text that is already present*. Neither is conversation,
neither is reasoning over tools, neither needs memory. That is the strongest argument
in this audit: **the job is small enough that a deterministic implementation must be
tried first**, and a language model should be an optional polish, not a dependency.

---

## 3. Requirements, stated as testable statements

| # | Requirement | Test |
|---|---|---|
| R1 | A note must exist even with no model file present | run pipeline with `MockLlm` removed and LLM stage disabled → note saved |
| R2 | The AI stage must never block the UI thread | already true: `spawn_blocking` (`src-tauri/src/jobs.rs`) |
| R3 | Cancelling a job must stop generation promptly | `Cancel::check` inside the token callback |
| R4 | Only one model may be resident at a time (4 GB card) | load LLM only after ASR unloads whisper (see `venator-models` state machine) |
| R5 | Notes must not invent facts that are not in the transcript | every bullet must be traceable to ≥1 `TranscriptSegment`; add a grounding check |
| R6 | Action items must be attributable when the speaker is known | requires feeding `start_ms`/`speaker` to the model, not `transcript.text()` |
| R7 | Everything must work offline, from local files only | no network at runtime; models loaded from `02_MODELS` |
| R8 | Model choice must be swappable without recompiling | `Llm` trait already allows it; ship a manifest-driven selection |
| R9 | The chosen model must fit alongside the desktop in 4 GB VRAM, or fall back to CPU | VRAM probe + explicit fallback |
| R10 | Quality must be measured on real transcripts, not on MMLU | eval harness in `VENATOR_EXTENSION_AI_ROADMAP.md` §4 |

R5 and R6 are the two requirements the current design **fails** on its own terms:
`Transcript::text()` hides timestamps and speakers, so no model, however large, can
attribute or cite anything. Fixing the input matters more than changing the model.

---

## 4. Open questions for the owner

1. **Is an abstractive summary required, or is a faithful extractive one acceptable?**
   An extractive summary is free, instant, offline, and cannot hallucinate — but it
   reads like bullet points of the transcript, not like prose written by a person.
2. **Do notes need to say who said what?** If yes, the real work is diarization (a
   specialised model), not a bigger LLM.
3. **Is 20–40 seconds of extra latency per meeting acceptable** for a prose summary?
   If yes, the 0.8B path is viable. If the answer is "notes must appear instantly",
   the deterministic path wins by default.
4. **Must notes be in the meeting's language, or English?** (whisper can translate;
   the LLM would need to be multilingual.)

*Nothing in this document has been implemented.*
