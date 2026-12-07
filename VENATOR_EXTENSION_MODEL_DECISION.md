# VENATOR — Extension Model Decision

Answers the ten questions directly. Evidence lives in
`VENATOR_EXTENSION_AI_REQUIREMENTS.md`, `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md`,
`VENATOR_EXTENSION_AI_ROADMAP.md`. **Research only — nothing implemented, nothing
downloaded, nothing replaced.**

---

## 0. The question as asked vs. the question that exists

The brief asks whether "Venator's extension/plugin" needs an AI model. There is no
extension or plugin in Venator (evidence table in the requirements doc §0). The AI
surface is one call inside the pipeline: `notes_prompt()` → Markdown note.

And there is a second correction that changes the answer: **the pipeline currently
destroys the information a good note needs.** `Transcript::text()`
(`crates/venator-core/src/domain.rs:97-107`) joins all segments and drops timestamps and
speakers. No model, at any size, can attribute an action item to a person it was never
shown. Fixing the input is worth more than doubling the parameters.

---

## 1. Does it genuinely need an AI model?

**No — not to ship a working product.**

It needs *a* model for transcription (whisper.cpp), which is a specialised acoustic
model, not a language model. For turning that transcript into notes, a deterministic
implementation covers every field the app actually stores: title, body, tags,
timestamps, transcript, and search.

**Yes — if the product promise is "notes that read like a person wrote them."**
That is a prose summary, and that is the only thing an LLM adds.

So the honest statement is: *the model is a quality upgrade, not a requirement.*

## 2. Which functions can be handled without AI?

Everything except the prose summary:

| Function | How, without an LLM |
|---|---|
| probe / decode / resample | `ffmpeg` sidecar |
| speech detection | `earshot` 2.0.0 (already wired; 4 of the crate's 21 tests cover it) |
| transcription | whisper.cpp (specialised model, unavoidable) |
| note title | file stem now; later first-line or top keyphrase |
| tags | RAKE (`rake` 0.3.6, Apache-2.0) |
| summary | extractive sentence ranking (position + TF + MMR) |
| action items | cue phrases + `speaker` + `start_ms`, so each item is attributable and clickable |
| decisions | cue phrases ("we agreed", "we'll go with") — if the owner wants them; not in scope today |
| search | SQLite FTS5 (already, 15 passing tests) |
| export | Markdown/text writers (already) |

## 3. Is Qwen 2.5 1.5B overkill?

**In size, no. In generation, yes — it is superseded, not oversized.**

1,017 MiB of weights fits a 4 GB card with room to spare (~1.5 GB total at 8k context).
The problem is that it is a 2024-era dense transformer, and Qwen's own published table
shows the 2026 Qwen3.5-2B beating it on knowledge and long-context while costing only
205 MiB more — with a hybrid attention stack that makes its KV cache 12 KiB/token
instead of 28 KiB/token.

It is not "too big". It is "no longer the best thing that fits". Keeping the file
already on disk is fine — it becomes the third contestant in the bake-off.

## 4. Is Qwen 2.5 0.5B sufficient?

**No.** A 0.5B dense model is where format-following collapses: it will drop the
"Summary / Action items" structure, merge speakers, or emit the prompt back. If the
choice is 0.5B or deterministic code, **deterministic code wins** — it is faster,
cannot hallucinate, and produces a better-structured note.

The smallest candidate worth testing is **Qwen3.5-0.8B** (508 MiB), and even that has a
known weakness: IFEval 52.1, ~16 points below Qwen3.5-2B.

## 5. Is there a smaller or better alternative?

Better at the same size class: **Qwen3.5-2B** (1,222 MiB, Apache-2.0) and
**Qwen3.5-0.8B** (508 MiB, Apache-2.0). Both are supported by the runtime already
pinned in the plan (`llama-cpp-2` 0.1.161 pins a llama.cpp revision — commit `cd959bae` —
that ships `models/qwen35.cpp`, verified in the published crate source, not assumed).

Rejected alternatives, with reasons:

| Rejected | Reason |
|---|---|
| `gemma-3-270m-it` | licence is Google's Gemma Terms, not OSI; not a safe shipped default |
| `SmolLM2-360M` | too small for structured output |
| `SmolLM3-3B` | 1,827 MiB for a 3B dense model; no advantage over Qwen3.5-2B here |
| `keyword_extraction` crate | LGPL-3.0 — copyleft; `rake` is Apache-2.0 and does the job |
| `mistral.rs` | a second inference engine to maintain, for the same GGUF |
| Qwen3.5-4B | **does not fit** 4 GB with usable context (see comparison §2) |

## 6. Would a specialised model outperform a general LLM?

**Yes for the parts that are already specialised, no for the note itself.**

- Speech → specialised (whisper). A general LLM cannot transcribe.
- Voice activity → specialised (`earshot`). An LLM is the wrong tool entirely.
- "Who spoke" → a specialised diarization model. That is the real gap (blocker B8) and
  no LLM fixes it.
- Keyphrases → a specialised statistical extractor (RAKE) is cheaper and more
  predictable than asking an LLM for tags.
- **Summary and action items → no specialised model exists that beats a small instruct
  LLM.** Extractive algorithms are specialised and are our baseline, but they cannot
  paraphrase.

## 7. Should we reuse an existing project?

**Reuse libraries, not applications.**

| Reuse | Why | Licence |
|---|---|---|
| `llama-cpp-2` 0.1.161 | active, in-process, CUDA/CPU features, `qwen35` support in the pinned llama.cpp revision | MIT OR Apache-2.0 |
| `whisper-rs` 0.16.0 | replaces the ASR stub; same whisper.cpp the plan already assumes | Unlicense |
| `rake` 0.3.6 | deterministic keyphrases for the no-model path | Apache-2.0 |

Do **not** adopt whole note-taking apps: their licences are frequently GPL-3.0
(e.g. `pretyflaco/millet`), they bring their own UI and storage, and they solve a
different product. Mine them for prompt/schema ideas only.

## 8. Lightest architecture that meets the quality bar

```
whisper (specialised, already planned)
        ↓
deterministic notes  ── always ──→  Note      (0 MB, instant, no hallucination)
        ↓ optional
Qwen3.5-2B Q4_K_M    ── if enabled ──→  prose summary appended
```

No agent framework. No RAG. No vector DB. No conversation memory. No routing model. One
GGUF, loaded only when the note stage runs, unloaded after. If the owner turns it off,
the app still works.

## 9. Recommended configuration for the GTX 1650 4 GB

| Setting | Value | Why |
|---|---|---|
| Model | **Qwen3.5-2B Q4_K_M**, 1,222 MiB | best published quality that fits with ~2 GB headroom |
| Minimum tier | Qwen3.5-0.8B Q4_K_M, 508 MiB | if latency or RAM becomes the constraint |
| Context | 8,192 tokens | 96 MiB of KV; map-reduce handles longer meetings |
| KV cache type | f16 | hybrid stack makes it cheap; quantising KV saves little here |
| Thinking mode | **off** (`enable_thinking=false`) | published data: thinking *lowers* 0.8B IFEval and costs tokens |
| GPU layers | all, with VRAM pre-check | refuse above 85 % of free VRAM, else CPU |
| Residency | single model at a time | whisper unloads before the LLM loads |
| Threads (CPU fallback) | 6 physical cores | i7-9750H, 6C/12T |
| Expected cost | ~25 s for a 30-min meeting (**theoretical**) | must be measured |

## 10. What to download, and what not to

**Download (only after approval, only for the bake-off):**

| File | Size | Purpose |
|---|---|---|
| `Qwen3.5-2B-Q4_K_M.gguf` (unsloth) | 1,222 MiB | candidate default |
| `Qwen3.5-0.8B-Q4_K_M.gguf` (unsloth) | 508 MiB | minimum tier |

**Do NOT download:**

| Not this | Why |
|---|---|
| Qwen3.5-4B at any quant ≥ Q4 | 2.8 GiB of weights will not fit this GPU (already on the owner's Drive if ever needed) |
| Qwen3.5-4B `mmproj` | vision projector; Venator never sends images |
| Qwen3.5-4B/2B bf16 or fp16 | 4–8 GiB, no use on a 4 GB card |
| Gemma / Llama-family GGUFs | licence friction for a shipped default |
| SmolLM 3B, embedding models, rerankers | not needed for note generation; search is FTS5 |

**Keep, do not delete:** `qwen2.5-1.5b-instruct-q4_0.gguf` (bake-off baseline) and
`ggml-large-v3-turbo-q5_0.bin` (the ASR model — unrelated to this decision).

## Independent audit (Agent E)

All four documents were re-checked by `nemotron-3.5-super-vl-free` against the Hugging
Face API, Qwen's model card, crates.io metadata, docs.rs source, and the repository
itself (`.team/work/audit/E-audit.md`). **Verdict: no blocker or major findings; safe to
approve.** It reproduced the exact file sizes and SHA256 values, the VRAM arithmetic, and
every `file:line` citation.

Three minor corrections were applied as a result:

1. **LongBench v2 is published in the card's *thinking* section**, not the non-thinking
   block. Numbers were right, the label was not — now marked in both the table and the
   manifest.
2. **`qwen35` support is in the llama.cpp revision the crate pins** (commit `cd959bae`),
   fetched at build time — not stored in-crate, as earlier wording implied.
3. Free-VRAM figures differed between agent reports (3,616 vs 3,637 MiB); the docs now
   use the later measurement, 3,637 MiB, and the arithmetic is unchanged.

Separately, at the time of writing: `ggml-large-v3-turbo-q5_0.bin` (574,041,195 B) and
`qwen2.5-1.5b-instruct-q4_0.gguf` (1,066,227,232 B) both finished downloading and their
SHA256 values match the published LFS hashes.

---



## Bottom line for the owner

- **Do not add more small models. Add one, or none.** Every extra model costs disk, a
  separate eval, and a reload on a card that can only hold one at a time.
- The 4B on your Drive is **too big for this GPU** — keep it, don't build around it.
- Build the deterministic path **first**: it works today, needs no download, and it
  tells us whether a model is worth 1.2 GB at all.
- If a model is added: **Qwen3.5-2B Q4_K_M**, thinking off, 8k context. Not the 1.5B,
  not the 4B.

**Awaiting approval for:** LLVM/libclang install (build prerequisite), the two bake-off
downloads, and the `venator-notes` crate. Nothing has been changed.
