# VENATOR — Extension AI Roadmap

Status: **proposal, not started.** Owner approval required before any code or download
(§6). Nothing here changes the current architecture, the forks, or the model that is
already on disk.

---

## 1. Ordering principle

Cheapest thing that could possibly work, then measure, then spend GPU:

```
deterministic notes  →  measure  →  add a model only for what fails  →  measure again
```

Every phase is independently useful and independently shippable. No phase depends on a
download.

---

## 2. Phases

### Phase 0 — Deterministic notes (no model, no VRAM, no download)

**Goal:** a complete, useful note with the LLM stage switched off.

Work:

1. New crate `venator-notes` (pure Rust, `#![forbid(unsafe_code)]`, no new native deps):
   - `chunk.rs` — split `Transcript` into overlapping chunks on sentence and pause
     boundaries using `start_ms`/`end_ms`.
   - `extractive.rs` — sentence scoring (position + term frequency + length penalty),
     MMR de-duplication, Thai/Unicode-safe via `unicode-segmentation`.
   - `keyphrase.rs` — RAKE via `rake` 0.3.6 (Apache-2.0, verified on crates.io);
     `keyword_extraction` 1.5.0 is **rejected** — it is LGPL-3.0.
   - `action_items.rs` — cue-phrase detection ("I'll", "we should", "can you",
     "need to", "by <weekday>"), speaker attribution from `TranscriptSegment.speaker`,
     and timestamp carry-through so each item is clickable.
   - `render.rs` — produce `NotesDoc` with sections: Summary, Action items,
     Decisions, Topics, Transcript. Reuse `venator-media::render_markdown`.
2. Fix the input loss: stop passing `transcript.text()`. Add
   `Transcript::prompt_view()` that keeps timestamps (`[00:12:03]`) and speaker labels.
   This is a prerequisite for *any* model, including the current one.
3. Pipeline: change `Stage::Llm` to run `notes::deterministic()` when
   `LlmConfig::enabled == false` (new field, default `false`).

Acceptance:

| Check | Target |
|---|---|
| `cargo test --workspace` | all existing tests still pass, ≥15 new tests |
| note produced with no model file present | yes |
| end-to-end latency on a 30-min file | < 1 s over ASR time |
| every action item links to a timestamp in the transcript | 100% |
| hallucination | structurally impossible (text is copied, never generated) |

**This phase alone answers "do we need an LLM?" with data**, because the owner can
read a real note and say whether it is good enough.

### Phase 1 — Model plumbed in, CPU only

**Goal:** the same note, plus an optional prose summary, with no GPU work.

Work:

1. Replace the `LlamaLlm` stub (`crates/venator-llm/src/llama.rs`) with a real
   `llama-cpp-2` 0.1.161 adapter behind a `llm-llama` cargo feature.
2. **Build prerequisite (blocker):** `llama-cpp-sys-2` 0.1.161 declares `bindgen`
   ^0.72.1 and `cmake` as hard build dependencies (crates.io dependency metadata,
   verified 2026-12-07). CMake is present in VS Build Tools; **libclang is not
   installed on this machine**, so the crate cannot build until LLVM/libclang is
   installed. That is an install — owner approval item A1.
3. Map-reduce: chunk the transcript, summarise each chunk, then summarise the
   summaries. Keeps prompt length bounded and lets a 0.8B model see the whole meeting.
4. Keep `MockLlm` for tests; gate the native path so CI without LLVM still passes.

Acceptance: same note quality as Phase 0 plus a 3–5 sentence abstractive summary; no
network; cancellation honoured within 200 ms.

### Phase 2 — GPU, single model at a time

**Goal:** make it fast enough to feel instant on a 4 GB card.

Work:

1. `cuda` feature of `llama-cpp-2` + CUDA toolkit (install — approval item A2).
2. Enforce the existing policy in code: whisper unloads before the LLM loads
   (`venator-models` state machine already models `Unloaded → Loading → Loaded → Failed`).
3. VRAM guard: query free VRAM before load; below threshold → CPU, and say so in the UI.
4. Benchmarks recorded in the progress log with command, exit status, tokens/s.

### Phase 3 — Bake-off and default selection

**Goal:** choose the shipped default with numbers instead of vibes.

Method (§4) over 5 real recordings, scored blind. Candidates:
`Qwen3.5-0.8B Q4_K_M` (508 MB), `Qwen2.5-1.5B q4_0` (1017 MB, already on disk),
`Qwen3.5-2B Q4_K_M` (1222 MB); `Qwen3.5-4B Q4_K_M` only as an offload reference —
it does not fit 4 GB with usable context (§3 of the decision doc).

### Phase 4 — Optional, only if search feels weak

`Qwen3-Embedding-0.6B` (609 MB, already on the owner's Drive) for semantic search over
notes. FTS5 covers v1; this is a later, separate decision.

---

## 3. Dependencies, verified

| Need | State | Note |
|---|---|---|
| CMake | present | `…\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe`, not on PATH |
| MSVC 14.44 + Windows SDK 10.0.26100 | present | `rustc hello.rs` links |
| libclang (LLVM) | **missing** | hard requirement of `llama-cpp-sys-2` (bindgen) |
| CUDA toolkit | missing | only needed for Phase 2 |
| `rake` 0.3.6 | not added | Apache-2.0, pure Rust |
| `llama-cpp-2` 0.1.161 | not added | MIT OR Apache-2.0; the llama.cpp revision it pins (commit `cd959bae`) contains `LLM_ARCH_QWEN35` and `models/qwen35.cpp` — verified in the published crate source, though it is fetched at build time, not stored in-crate |
| `keyword_extraction` 1.5.0 | **rejected** | LGPL-3.0 |

---

## 4. The eval harness (the part that decides everything)

Without this, every model argument is a guess about vibes.

1. **Corpus:** 5 recordings the owner already has — 2 short (< 10 min), 2 medium
   (20–40 min), 1 long (> 60 min), at least one with 3+ speakers, at least one
   non-English if that matters.
2. **Reference:** the owner writes, per recording, the 5 facts that must survive and
   the action items with owners. 30 minutes of work, total.
3. **Metrics, computed by code, not by a model:**
   - fact recall: fraction of the 5 must-keep facts present (string/number match
     plus one human check),
   - action-item recall and precision against the reference list,
   - unsupported-claim rate: sentences with no lexical support in the transcript
     (cheap n-gram overlap; catches invention),
   - latency and peak VRAM per run.
4. **Blind scoring:** the owner reads A/B notes without knowing which engine made them.
5. **Ship rule:** a model ships only if it beats Phase 0 on action-item recall and
   unsupported-claim rate, and stays under 60 s of added latency for a 30-min file.
   Otherwise the deterministic engine is the product, and the model stays opt-in.

---

## 5. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| 0.8B model writes plausible but wrong summaries | notes become untrustworthy | grounding check, timestamp-linked bullets, deterministic fallback always available |
| WDDM silently spills VRAM to system RAM | 10× slowdown, looks like a hang | hard VRAM check before load, refuse above 85% of free |
| Long transcripts exceed quality (not context) | truncated-feeling notes | map-reduce chunking, 4–8k chunk budget |
| libclang/CUDA installs | blocks build | Phase 1 CPU-only first; approval items |
| Model licence drift | legal exposure | Apache-2.0 only for the LLM; `rake` Apache-2.0; `keyword_extraction` LGPL rejected |
| Everyone assumes "AI" means bigger model | waste | this document + the eval rule in §4.5 |

---

## 6. Approval items (nothing proceeds without these)

| # | Ask | Why |
|---|---|---|
| A1 | Install LLVM/libclang (≈300 MB, no PATH change needed beyond `LIBCLANG_PATH`) | `llama-cpp-sys-2` build dependency |
| A2 | Install CUDA toolkit | Phase 2 only; CPU works without it |
| A3 | Download `Qwen3.5-0.8B-Q4_K_M.gguf` (508 MB) for the bake-off | Phase 3; nothing else is downloaded |
| A4 | Authority to add the `venator-notes` crate and the `LlmConfig::enabled` field | Phase 0 code change |

**Not requested:** any paid model, any provider change, any change to the forks, any
replacement of the 1.5B model already on disk, any deletion.
