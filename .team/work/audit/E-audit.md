# E-audit — Independent audit of Venator extension-AI decision documents

**Auditor:** Agent E (independent; did not write these documents).  
**Files audited:** `VENATOR_EXTENSION_AI_REQUIREMENTS.md`, `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md`, `VENATOR_EXTENSION_MODEL_DECISION.md`, `VENATOR_EXTENSION_AI_ROADMAP.md`, plus `.team/work/audit/{A-requirements,C-runtime,D-reuse}.md`, verified against `crates/venator-core/src/domain.rs`, `crates/venator-core/src/traits.rs`, `src-tauri/src/pipeline.rs`, `crates/venator-llm/src/llama.rs`.

**Verification sources used:** HF tree API (`/api/models/<id>/tree/main`), `Qwen/Qwen3.5-0.8B/raw/main/README.md`, `crates.io/api/v1/crates/llama-cpp-sys-2/0.1.161 (+ /dependencies)`, docs.rs `llama-cpp-sys-2/0.1.161`, `github.com/utilityai/llama-cpp-rs` tag 0.1.161 (`.gitmodules` → ggml-org/llama.cpp@cd959bae), `github.com/ggml-org/llama.cpp` at that commit (`src/models/qwen35.cpp`, `Qwen/Qwen3.5-4B/raw/main/config.json`), `bartowski/Qwen_Qwen3.5-4B-GGUF` tree. No models downloaded.

---

## Verified clean (no issue found)

| Item | Result |
|---|---|
| Every file:line citation (pipeline.rs:21-130, domain.rs:87-107/145-156, traits.rs:61-75, llama.rs stub) | Real; says what is claimed |
| Qwen3.5-0.8B-Q4_K_M (unsloth) size | 532,517,120 B = 508 MiB ✓ matches doc |
| Qwen3.5-2B-Q4_K_M (unsloth) size | 1,280,835,840 B = 1,222 MiB ✓ matches doc |
| Qwen3.5-4B-Q4_K_M (bartowski) size | 3,013,027,808 B = 2,873 MiB ✓ matches doc |
| Licences | Qwen3.5 card header: apache-2.0 ✓; bartowski tag: apache-2.0 ✓ |
| Benchmark numbers + column mapping (Qwen3-4B-2507 · Qwen3-1.7B · Qwen3.5-2B · Qwen3.5-0.8B; MMLU-Pro 40.2/55.3/29.7, IFEval 68.2/61.2/52.1, LongBench-v2 26.5/38.7/26.1) | All six cells match Qwen's card exactly ✓ |
| KV arithmetic (hybrid Qwen3.5) | 6 full-attn layers × 2 × 2 heads × 256 × 2 B = 12 KiB/token ✓; 96 MiB @ 8k ✓; 384 MiB @ 32k ✓ |
| Qwen3.5-4B KV (config.json: 32 layers, 8 full-attn, 4 KV heads, head_dim 256) | 8 × 2 × 4 × 256 × 2 × 8192 = 256 MiB @ 8k ✓; total 2,873+256+350–450 = 3,479–3,579 MiB ✓ "~3.5 GB" stands |
| llama-cpp-2 0.1.161 qwen35 support | qwen35.cpp is real at the release's pinned llama.cpp submodule commit cd959bae; `full_attention_interval = 4` default ✓ |
| bindgen ^0.72.1 as build dep | crates.io metadata: bindgen, optional:false, kind:build ✓ (libclang blocker is real) |
| "No extension/plugin exists" | Established locally (traits.rs has 5 traits; pipeline has 5 modules; no manifest) ✓ |

---

## Findings table

| SEVERITY | File | Claim | Finding | Evidence | Suggested correction |
|---|---|---|---|---|---|
| minor | `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` §3 | "MMLU-Pro 55.3 / IFEval 61.2 / LongBench-v2 38.7 ... non-thinking mode" | MMLU-Pro and IFEval are card-correct under Non-Thinking; LongBench-v2 values are right but the card lists it under **Long Context (Thinking)**, not non-thinking | huggingface.co/Qwen/Qwen3.5-0.8B/raw/main/README.md | Relabel LongBench-v2 as thinking-mode; numbers stand |
| minor | `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` §5 / `VENATOR_EXTENSION_MODEL_DECISION.md` §5 | "vendored llama.cpp contains `models/qwen35.cpp`" / "docs.rs source ... `llama.cpp/src/models/qwen35.cpp`" | qwen35.cpp exists in the llama.cpp **git submodule** pinned at release 0.1.161 (commit cd959bae) — it is fetched at build time, not in-crate vendored; path inside the submodule is `src/models/qwen35.cpp` | utilityai/llama-cpp-rs tag 0.1.161 `.gitmodules`; ggml-org/llama.cpp@cd959bae/src/models/qwen35.cpp | Reword: "llama.cpp submodule pinned at 0.1.161 contains src/models/qwen35.cpp" |
| minor | `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` §1 / `.team/work/audit/C-runtime.md` §4 | "3,637 MiB free measured" vs C-runtime "3,616 MiB free" | Two agent reports state different free-VRAM figures; neither is evidenced in the documents | Local measurement (unverifiable from here) | Use one sourced figure or mark both as unverified local measurements |
| nit | `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` §2 | 4B total "~3.5–3.6 GB ... does not fit" | Arithmetic verified (3,479–3,579 MiB vs 3,637 MiB free); it fits **on paper** with only ~58–158 MiB headroom — no usable margin given WDDM/compositor, so the "do not default" call is sound judgement, not an error | HF tree bartowski/Qwen_Qwen3.5-4B-GGUF; Qwen/Qwen3.5-4B/config.json | Keep conclusion; optionally note "<5% headroom on paper" |

**No blocker and no major findings.** Every checkable number reproduces; every citation is real; the theoretical estimates are honestly labelled (T); "no extension" is correctly established; the recommendation (deterministic first, then Qwen3.5-2B Q4_K_M, thinking off, 8k ctx) follows from the evidence — no cheaper or better option is dismissed without reason (0.8B retained as minimum tier; 4B rejected on fit; gemma/SmolLM/keyword_extraction rejected on licence/size with stated reasons).

Missing entirely: nothing decision-critical. The eval harness (roadmap §4), approval items (A1 libclang, A2 CUDA, A3 downloads, A4 crate/flag), and single-model-at-a-time residency are all correctly specified.

---

**Verdict for the owner:** Safe to approve. The decision is evidence-supported; proceed with approval items A1–A4, and apply the three minor corrections above when the docs are next revised.