# VENATOR — Lightweight Model Comparison

Scope: the **note-generation stage** (transcript → summary + action items). See
`VENATOR_EXTENSION_AI_REQUIREMENTS.md` for why that is the whole AI surface.

Hardware under test: **GTX 1650 4 GB** (4096 MiB, **3637 MiB free** measured
2026-12-07), **i7-9750H** (6C/12T, 2.6 GHz), **15.8 GB RAM**, Windows, driver 621.24,
compute 7.5. Runtime: `llama-cpp-2` 0.1.161 — the llama.cpp revision it pins (commit
`cd959bae`) already contains `qwen35`.

Legend: **M** = measured on this machine · **P** = published by the model author ·
**T** = theoretical estimate from memory bandwidth · **U** = unverified.

---

## 1. The no-model baseline comes first

| | Deterministic Rust |
|---|---|
| Model file | none |
| VRAM / RAM | 0 / a few MB |
| Latency (30-min meeting) | < 1 s after ASR |
| What it produces | extractive summary (sentence ranking), action items via cue phrases + speaker + timestamp, keyphrases via RAKE, sectioned Markdown |
| Failure mode | reads like a transcript digest; cannot paraphrase, cannot merge two statements into one decision |
| Hallucination | structurally impossible |
| Licence | `rake` 0.3.6 Apache-2.0; everything else is our code |

This is the baseline every model must beat, and the fallback that ships regardless.

---

## 2. Candidate table

Sizes are exact byte sizes from the Hugging Face tree API (2026-12-07), not estimates.

| Candidate | Model required? | Size (quant file) | RAM/VRAM @8k ctx (**T**) | Speed, 30-min job (**T**) | Task quality | License |
|---|---|---|---|---|---|---|
| **Deterministic** | **no** | 0 | 0 | < 1 s | extractive only | own code |
| **Qwen3.5-0.8B** | yes | **508 MiB** (`Qwen3.5-0.8B-Q4_K_M.gguf`, unsloth) | **~0.9 GB** | **~20 s** GPU / ~2.7 min CPU | IFEval 52.1, MMLU-Pro 29.7 (non-thinking); LongBench-v2 26.1 (thinking) **P** | Apache-2.0 |
| **Qwen3.5-2B** | yes | **1,222 MiB** (`Qwen3.5-2B-Q4_K_M.gguf`, unsloth) | **~1.6 GB** | **~25 s** GPU / ~4 min CPU | IFEval 61.2, MMLU-Pro 55.3 (non-thinking); LongBench-v2 38.7 (thinking) **P** | Apache-2.0 |
| **Qwen2.5-1.5B-Instruct** (already on disk) | yes | **1,017 MiB** (`qwen2.5-1.5b-instruct-q4_0.gguf`) | **~1.5 GB** | ~22 s GPU / ~3.5 min CPU | no comparable published score; previous generation | Apache-2.0 |
| **Qwen3-1.7B** | yes | ~1.1 GiB (Q4_K_M) **U** | ~1.5 GB | ~22 s GPU | IFEval **68.2**, MMLU-Pro 40.2 **P** — best instruction-following of the small set | Apache-2.0 |
| **SmolLM3-3B** | yes | **1,827 MiB** (`SmolLM3-Q4_K_M.gguf`, ggml-org) | **~2.3 GB** | ~45 s GPU | 3B class; published evals are for the 3B base | Apache-2.0 |
| **SmolLM2-360M-Instruct** | yes | **258 MiB** (`…-Q4_K_M.gguf`) | ~0.5 GB | ~12 s GPU | 360M class; format compliance usually breaks first | Apache-2.0 |
| **gemma-3-270m-it** | yes | **278 MiB** (`…-Q8_0.gguf`, ggml-org) | ~0.6 GB | ~12 s GPU | small; **licence is Google's Gemma terms, not OSI** — rejected as a shipped default | Gemma Terms |
| **Qwen3.5-4B** (owner's Drive) | yes | **2,873 MiB** (`…-Q4_K_M.gguf`, bartowski) | **~3.5 GB** ❌ | n/a — does not fit | strongest of the set (vision-capable) | Apache-2.0 |
| **Qwen3-Embedding-0.6B** (owner's Drive) | not for notes | 609 MiB (`…-Q8_0.gguf`) | ~0.8 GB | n/a | embeddings only — cannot write notes | Apache-2.0 |
| **whisper large-v3-turbo q5_0** | yes, but not this job | 547 MiB (`ggml-large-v3-turbo-q5_0.bin`) | ~1.2 GB | — | ASR, not replaceable by an LLM | MIT |

### Why 4 GB rules out the 4B

| Item | Qwen3.5-4B Q4_K_M |
|---|---|
| Weights | 2,873 MiB |
| KV cache, 8 full-attention layers × 2 × 4 kv-heads × 256 × 2 B × 8,192 tok | 256 MiB |
| Compute/graph buffer | ~350–450 MiB |
| **Total** | **~3.5–3.6 GB** vs **3,637 MiB free** |

That is not "fits with margin", it is "fits if nothing else on the desktop ever touches
the GPU". Windows WDDM does not fail — it silently spills to system RAM and throughput
collapses, which looks like a hang to the user. **Verdict: do not default to 4B on this
machine.** Keep the file; use it only as an offload/quality reference.

### Why the KV cache is cheap on Qwen3.5

Qwen3.5 uses a hybrid stack: only every 4th layer is full attention
(`full_attention_interval: 4`), the rest are gated-delta linear-attention layers whose
state does not grow with context.

- 0.8B and 2B: 24 layers → **6 full-attention layers**, 2 KV heads, head_dim 256 →
  `6 × 2 × 2 × 256 × 2 B = 12 KiB/token` → 96 MiB at 8k, 384 MiB at 32k.
- Qwen2.5-1.5B (plain transformer, 28 layers × 2 × 2 × 128 × 2 B = 28 KiB/token)
  → 224 MiB at 8k.

That is why the 2B model is affordable at all: its context is nearly free compared with
a same-size dense transformer.

---

## 3. Quality: what the published numbers actually say

From Qwen's own comparison table on the Qwen3.5-0.8B model card (**P**), columns are
`Qwen3-4B-2507 · Qwen3-1.7B · Qwen3.5-2B · Qwen3.5-0.8B`. Rows are the card's
**Non-Thinking Mode** block, except LongBench v2, which the card publishes only under
*Thinking* — that is marked in the table.

| Benchmark | Qwen3-1.7B | Qwen3.5-2B | Qwen3.5-0.8B |
|---|---|---|---|
| MMLU-Pro | 40.2 | **55.3** | 29.7 |
| IFEval | **68.2** | 61.2 | 52.1 |
| C-Eval | 61.0 | 65.2 | 46.4 |
| MMMLU (multilingual) | 46.7 | **56.9** | 34.1 |
| LongBench v2 *(published in the card's **thinking** section, not non-thinking)* | 26.5 | **38.7** | 26.1 |

Three things follow, and none of them is "bigger is better":

1. **0.8B is not a free lunch.** It loses ~26 points of IFEval to a 1.7B model. Our task
   is format-following under a long prompt — exactly where small models break first.
2. **Qwen3.5-2B is the sweet spot on paper**: better than Qwen3-1.7B on knowledge and
   long context, close on instruction-following, and cheap to run thanks to hybrid
   attention.
3. **None of these numbers measure meeting summarisation.** LongBench v2 is the closest
   proxy and it is a *reading-comprehension* benchmark. The bake-off in
   `VENATOR_EXTENSION_AI_ROADMAP.md` §4 exists because this table cannot answer the
   actual question.

### Where "thinking" hurts

Qwen3.5 defaults to non-thinking when `enable_thinking` is not set (verified in the
published chat template: an empty `<think></think>` block is emitted). For 0.8B, thinking
mode *lowers* IFEval (52.1 → 44.0) while costing hundreds of extra tokens. **Ship with
thinking disabled.** Any note pipeline that lets a 0.8B model ruminate is both slower and
worse.

---

## 4. Speed, honestly labelled

Memory-bandwidth ceiling on a GTX 1650 is ~128 GB/s; real generation lands at 25–45 % of
that. Prompt processing is separate and slower per token.

| Model | Weights | Generation ceiling **T** | Realistic generation **T** | 6k-token prompt **T** | 30-min meeting total **T** |
|---|---|---|---|---|---|
| 0.8B Q4_K_M | 508 MiB | ~250 tok/s | 60–110 tok/s | 10–15 s | **~20 s** |
| 2B Q4_K_M | 1,222 MiB | ~105 tok/s | 30–50 tok/s | 13–18 s | **~25 s** |
| 1.5B q4_0 | 1,017 MiB | ~126 tok/s | 35–60 tok/s | 12–16 s | ~22 s |
| 0.8B CPU (i7-9750H) | 508 MiB | ~40 tok/s | 8–14 tok/s | 100–140 s | **~2.7 min** |
| 2B CPU | 1,222 MiB | ~17 tok/s | 4–7 tok/s | 150–200 s | **~4 min** |

These are **estimates**, not measurements: no GGUF model has been executed on this
machine yet. Agent C independently estimated **5–6 minutes for the same job on the 1.5B**
(`.team/work/audit/C-runtime.md`). Two reasons it lands an order of magnitude higher:

1. it applied the dense-transformer KV formula (`2 × n_layers × n_kv_heads × head_dim`),
   which over-counts Qwen3.5's memory by ~4× because only every 4th layer is full
   attention;
2. its prefill figure (~50 tok/s for 6k tokens) is CPU-class, while the row above assumes
   GPU prefill.

Both numbers are theoretical and **disagree by 10×**, which is precisely why the bake-off
in the roadmap exists: one measured run on this machine settles it, and neither agent's
estimate should be quoted as fact.

---

## 5. Runtime choice (why not something else)

| Runtime | Verdict | Reason |
|---|---|---|
| **`llama-cpp-2` 0.1.161** | **chosen** | in-process, MIT/Apache-2.0, CUDA + CPU features, the pinned llama.cpp revision (`cd959bae`) already ships `models/qwen35.cpp`, streaming callback maps onto `Llm::complete`'s token closure |
| `mistral.rs` | no | second inference engine; MIT but a parallel stack to maintain |
| `candle` | no | we would write the model graph ourselves; large effort |
| ONNX Runtime (`ort`) | no | excellent for fixed graphs, poor for GGUF LLMs; Python tooling to convert |
| sidecar `llama-server` | no | extra process, port, and lifecycle for no gain; the app already has `spawn_blocking` |
| `burn` | no | research framework, not a GGUF loader |

**Build prerequisite (blocker, measured):** `llama-cpp-sys-2` 0.1.161 lists `bindgen`
0.72 as a **hard, non-optional build dependency** (crates.io metadata), so building it
requires **libclang**. CMake is present in VS Build Tools; **libclang is not installed**.
Nothing in this audit can be built until that is approved and installed.

---

## 6. Summary judgement

1. The **deterministic baseline is not a consolation prize** — it satisfies every
   requirement in `VENATOR_EXTENSION_AI_REQUIREMENTS.md` except "reads like prose".
2. If one model is added, **Qwen3.5-2B Q4_K_M (1,222 MiB)** is the best fit for this
   hardware: it fits with ~2 GB of headroom, its context is nearly free, and it beats
   the 0.8B on every published metric that matters here.
3. **Qwen3.5-0.8B (508 MiB)** is the right *minimum* tier if latency or RAM ever forces
   the issue, but its IFEval (52.1) is a known weak point for format-heavy prompts.
4. **Qwen2.5-1.5B is not overkill in size** — at 1,017 MiB it fits comfortably. It is
   merely **superseded**: a 2B from a newer generation costs 205 MiB more and is
   measurably stronger.
5. **Qwen3.5-4B does not fit** this GPU at a usable context. Do not default to it.
6. **More models is the wrong direction.** One GGUF, one runtime, one code path. Extra
   candidates belong in the bake-off, not in the shipped app.
