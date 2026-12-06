# Cross-Review of Agent B's HF Research

## Claim | Verified? | Evidence | Correction

| Claim | Status | Evidence | Correction |
|------|--------|----------|------------|
| `openai/whisper-large-v3-turbo` exists | ✅ Verified | HF page exists; meta "0.8B parameters"; license MIT (cardData) | Param count 0.8B confirmed; exact config unfetched |
| `whisper-large-v3-turbo` q5_0/q8_0 ggml fits GTX 1650 4GB | ⚠️ UNVERIFIED | 0.8B params → q8_0 ≈0.8GB, q5_0 ≈0.5GB (math). B's q5_0 1.08GB refers to 3B ggml-large-v3.bin. Quant sizes scale linearly. | q5_0/q8_0 should fit 4GB for 0.8B turbo, but B recommended whisper-small as safer alt |
| `onnx-community/silero-vad` is MIT + ungated | ✅ Verified | API: gated=false, cardData license=mit | — |
| `onnx-community/pyannote-segmentation-3.0` is MIT + ungated | ✅ Verified | API: gated=false, cardData license=mit | — |
| Original `pyannote/segmentation-3.0` is gated | ✅ Verified | API: gated="auto" | — |
| `moonshine-ai/moonshine-base` has no Rust-reachable path | ✅ Verified | No GGUF/GGML/ONNX files in siblings; only transformers | — |
| `microsoft/Florence-2-base` has no Rust-reachable path | ✅ Verified | No GGUF/ONNX in siblings; transformers subprocess only | — |
| `stepfun-ai/GOT-OCR2_0` has no Rust-reachable path | ✅ Verified | No GGUF/ONNX in siblings; BF16 1.43GB, Python-only | — |
| "sequential peak ≈1.2GB VRAM" for whisper+VAD+1.5B LLM on 4GB | ⚠️ UNVERIFIED | whisper-small q5_1≈190MB + VAD≈0.6MB + Qwen 1.5B Q4≈1.0-1.1GB ≈1.2GB sequential. KV cache + encoder buffers add ~50-100MB. | Plausible for sequential run; concurrent would exceed 1.2GB, may OOM on 4GB without careful scheduling |
| All recommended models obey Venator hard constraints | ❌ FLAGGED | Florence-2, GOT-OCR2, Moonshine require Python workers; no verified Rust-native paths. Venator constraint: "Python not primary backend" | Must rerun non-Rust models in isolated Python worker or replace with ONNX/Candle alternatives |

## "MUST CHANGE" bullets
- B must re-evaluate `openai/whisper-large-v3-turbo` quant sizes for GTX 1650 4GB; current recommendation of `whisper-small` is prudent given unverified quant fit.
- B must mark `pyannote/segmentation-3.0` as gated "auto" — the onnx-community fork is safe, but the original is not.
- B must flag that `moonshine`, `Florence-2`, and `GOT-OCR2_0` have no verified Rust-native path; Venator's "Python not primary backend" constraint is violated if these run as primary ASR/OCR/VAD.

## "AGREE" bullets
- `openai/whisper-small` (Apache-2.0, 0.2B) is a solid, verified ASR choice with q5_1 190MB ggml quant fitting GTX 1650 4GB comfortably.
- `onnx-community/silero-vad` (MIT, ungated, int8 639KB) is correctly recommended as the VAD component.
- `onnx-community/pyannote-segmentation-3.0` (MIT, ungated, int8 1.54MB) correctly avoids the gated `pyannote/segmentation-3.0`.
- `Qwen/Qwen2.5-1.5B-Instruct` Q4 GGUF (~1.0-1.1GB VRAM) is a valid summarizer for 4GB systems when run sequentially with ASR/VAD.
- `BAAI/bge-small-en-v1.5` (MIT, ONNX, ~34-133MB) is correctly recommended for embeddings.
- License risks (gated pyannote diarization, CC-BY-4.0 attribution for NVIDIA models) are correctly surfaced.

## "CANNOT VERIFY" bullets
- Exact parameter count for `openai/whisper-large-v3-turbo` from HF config (could not fetch raw config.json).
- Exact GGUF/ggml quant file sizes for `whisper-large-v3-turbo` from the Hugling Face siblings API (404/sparse).
- Whether `moonshine`, `Florence-2`, or `GOT-OCR2_0` have unofficial ONNX/Candle/Rust paths not listed in HF metadata.
- Real-world VRAM measurement on GTX 1650 4GB with whisper + VAD + 1.5B LLM concurrently loaded; all estimates are math-derived from param×bits.
- Whether `stepfun-ai/GOT-OCR2_0` 0.7B params at BF16 exactly equals 1.43GB; math (716M×2) confirms, but actual safetensors overhead may vary.