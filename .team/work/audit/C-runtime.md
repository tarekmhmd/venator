# C — C-runtime.md: Small LLM on a GTX 1650 4 GB

## Verdict

**Recommended: `llama-cpp-2` 0.1.161 in-process via the Rust binding, `cuda` feature for sm_75 (GTX 1650 Turing), CPU fallback.** Sidecar `llama-server` rejected.

| Runtime | Build on Win | CUDA vs CPU | Swap / stream / cancel | Size | License |
|---|---|---|---|---|---|
| llama-cpp-2 0.1.161 | CMake + MSVC + libclang | `cuda`/`vulkan`; sm_75 OK on CUDA 12.x | new Context / token callback / abort | MIT/Apache-2.0 | confirmed |
| mistral.rs | heavy build | CPU-first | — | Apache-2.0 | rejected |
| candle | none | CUDA via cudarc | no GGUF | MIT/Apache | rejected (GGUF unsupported) |
| ort/ONNX | RC API | DirectML/CUDA EP | — | MIT | not for GGUF |
| burn | experimental | — | — | Apache | rejected |

## Model footprint (ESTIMATES)

Weights + KV + graph. KV formula: `2 × n_layers × n_kv_heads × head_dim × ctx_tokens × 2 B (f16)`.

- `Qwen2.5-1.5B-Instruct` Q4_K_M ≈ 0.8–1.0 GB weights; Q5_K_M ≈ 1.0–1.2 GB. KV @ 4096 ctx ≈ 0.3–0.5 GB; graph ≈ 0.2–0.4 GB. **Total ≈ 1.3–1.9 GB (Q4) / ~2.3–2.9 GB (Q5).** **Fits 3616 MiB free with ~2 GB margin → Q4_K_M (HIGH conf. on weights, MEDIUM on KV/graph).**
- bartowski `Qwen3-4B` Q4_K_M (3.0 GB file): ≈2.8 GB + ≈0.9 GB KV → ≈3.7–3.9 GB → **does not fit** → rejected.

## Expected wall clock (THEORETICAL)

30-min meeting ≈ 4,500 words ≈ 6,000 tokens prompt; summary out ≈ 300–500 tokens.

llama.cpp Qwen2.5-1.5B-Q4 published figures: ~10–40 tok/s CPU; GTX 1650 ≈128 GB/s → ceiling ~60–90 tok/s, realistic 20–40 tok/s (Turing).

- 1.5B Q4, 30-min meeting: prompt ~6k tok ≈ 300 s + gen ~400 tok ≈ 20 s → **~5–6 min wall clock** (THEORETICAL, unmeasured on this GPU).
- 0.8B: ~2–3 min; 60-min meeting: ~10–12 min.

Map-reduce cuts prompt cost ~4×.

## Keeping the note stage fast

Single-model-at-a-time; explicit unload after job; `spawn_blocking` background thread; `Cancel` flag; token callback → channel; disable start during Llm stage; show load progress.

## 4 GB card risks

WDDM fallback (UNVERIFIED); driver overhead; compositor ≈0.3–0.5 GB (ASSUMED); other apps.

## Bottom line

- **Runtime + model footprint:** llama-cpp-2 0.1.161 + Qwen2.5-1.5B-Instruct **Q4_K_M** (~1.5 GB total est.) — **HIGH** confidence.
- **30-min-meeting wall clock:** ~5–6 min on 1.5B Q4 (theoretical) — **MEDIUM** confidence (unmeasured).
