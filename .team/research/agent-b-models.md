# Agent B — HF & Local Model Research (Venator)

**Evidence basis:** every repo below was fetched this session (HF model card page or HF API metadata incl. `cardData.license`, `gated`, exact file sizes from `siblings[].size`, `safetensors.parameters`). Anything else is marked `UNVERIFIED`. No weights were downloaded.

## Comparison table

| Task | Model id | License | Params | Q4 / quant size | Fits 4GB? | Runtime (Rust-reachable) | Verdict |
|---|---|---|---|---|---|---|---|
| ASR | `openai/whisper-small` (multilingual) | Apache-2.0 | 244M | q8_0 **264 MB**, q5_1 **190 MB** (ggerganov/whisper.cpp, exact) | Yes (~0.5–1GB VRAM) | whisper.cpp (whisper-rs / subprocess); CUDA OK on GTX 1650 | **Recommended** |
| ASR | `Systran/faster-whisper-small` | MIT | 244M | fp16 ≈488MB (repo ships fp16; int8 at load) | Yes | CTranslate2 → Python subprocess only | OK alt |
| ASR | `nvidia/parakeet-tdt-0.6b-v3` | CC-BY-4.0 | 627M | **q8_0 GGUF 714 MB (official, exact)**; Q4 ≈350–400MB est. | Yes (GGUF) / F32 2.51GB tight | GGUF arch=`asr` needs recent llama.cpp ASR support, else NeMo/ONNX subprocess; `efederici/parakeet-tdt-0.6b-v3-onnx-int4` ONNX (sizes UNVERIFIED) | Best accuracy, runtime risk |
| ASR | `moonshine-ai/moonshine-base` | MIT | 61.5M | fp32 235MB (exact safetensors); Q4 ≈60–70MB est. | Yes | transformers → Python subprocess (no GGUF/ONNX verified) | Fastest CPU, EN-only |
| VAD | `onnx-community/silero-vad` | MIT | — | **int8 639KB / fp16 1.15MB / fp32 2.24MB (exact)** | Trivial | ONNX Runtime (onnxruntime/tract crates), DirectML EP | **Recommended** |
| Diarization | `pyannote/speaker-diarization-3.1` | MIT | pipeline | n/a | Yes | Python pyannote subprocess | GATED (`auto`) — avoid |
| Diarization | `onnx-community/pyannote-segmentation-3.0` | MIT | — | **onnx 6.0MB / int8 1.54MB (exact)** | Trivial | ONNX Runtime | **Recommended** (not gated) |
| Speaker emb. | `nvidia/speakerverification_en_titanet_large` | CC-BY-4.0 | large | .nemo ≈196MB repo; ONNX conversion needed | Yes | sherpa-onnx/ONNX after conversion (conversion UNVERIFIED) | Secondary |
| Speaker emb. | `welcomyou/campplus-3dspeaker-200k-onnx`, `mpai-community/ecapa-tdnn-3dspeaker-onnx` | Apache-2.0 (search metadata only) | small | ONNX (sizes UNVERIFIED) | Yes | ONNX Runtime | Alt, verify before use |
| Summarizer LLM | `Qwen/Qwen2.5-1.5B-Instruct` | Apache-2.0 | 1.544B | Q4 ≈**1.0–1.1GB est.** (bf16 file 3.09GB exact) | Yes (~1.2GB VRAM) | llama.cpp GGUF (llama-cpp-rs / subprocess) | **Recommended** |
| Summarizer LLM | `Qwen/Qwen2.5-0.5B-Instruct` | Apache-2.0 | 494M | Q4 ≈350–400MB est. (bf16 988MB exact) | Yes (~0.5GB) | llama.cpp GGUF | Lighter alt |
| Vision/caption | `microsoft/Florence-2-base` | MIT | 231.6M | fp16 442MB (exact); Q4 est. ≈250MB | Yes | transformers subprocess (trust_remote_code); CPU OK | **Recommended** |
| OCR | `stepfun-ai/GOT-OCR2_0` | Apache-2.0 | 716M | BF16 ≈1.43GB (exact safetensors math) | Fits alone, but no GGUF/ONNX verified → Python-only | Fits memory, not Rust-native |
| Embeddings | `BAAI/bge-small-en-v1.5` | MIT | 33.4M | fp32 133MB; int8/ONNX ≈34MB est. | Trivial | ONNX Runtime (repo has ONNX) | **Recommended (EN)** |
| Embeddings | `nomic-ai/nomic-embed-text-v1.5` | Apache-2.0 | 136.7M | fp32 547MB / fp16 274MB (est.) | Yes | ONNX/transformers | Stronger, heavier |

## RECOMMENDED STACK
- **ASR:** `openai/whisper-small` via **ggerganov/whisper.cpp** ggml files (`ggml-small-q8_0.bin` 264MB / `q5_1` 190MB — exact sizes, MIT repo, not gated). Rust: whisper-rs or sidecar exe. ~0.5–1GB VRAM, ~0.7GB RAM. Timestamps + 99 languages; Windows CUDA backend well-trodden.
- **VAD:** `onnx-community/silero-vad` int8 639KB via ONNX Runtime — <50MB RAM, milliseconds per window, MIT, not gated.
- **Diarization:** `onnx-community/pyannote-segmentation-3.0` (int8 1.54MB, MIT, **not gated**) + a speaker embedding ONNX (campplus/ecapa, Apache-2.0 metadata) via ONNX Runtime. Avoids pyannote's gated pipelines. Expect ~200–400MB RAM CPU.
- **Summarization:** `Qwen/Qwen2.5-1.5B-Instruct` Q4 GGUF via llama.cpp — ~1.0–1.1GB VRAM (fits 4GB alongside whisper-small if run sequentially), Apache-2.0, no gating. Fall back to 0.5B if latency hurts.
- **Vision:** `microsoft/Florence-2-base` (MIT, 442MB fp16) for captions/grounding/OCR-lite in a Python worker; swap in GOT-OCR2_0 only if hard OCR needed.
- **Embeddings:** `BAAI/bge-small-en-v1.5` (MIT, ONNX, ~34–133MB) for SQLite semantic search.
- **Budget check:** sequential peak ≈ 1.0GB (ASR) → 0.1GB (VAD/diar) → 1.2GB (LLM) → 0.3GB (embed/vision); all fit 4GB VRAM / 16GB RAM.

## DOES NOT FIT
- `Qwen/Qwen2.5-7B-Instruct`: 7,615,616,512 params (exact) → Q4 ≈4.3–4.5GB **estimated** > 4GB VRAM; bf16 storage 15.3GB. CPU-only would be ~2–4 tok/s — impractical.
- `ggml-large-v3.bin` (ggerganov/whisper.cpp): **3,095,033,483 bytes exact** — weights alone ≈78% of 4GB; encoder buffer + KV will OOM on GTX 1650. q5_0 (1.08GB) is the largest comfortable whisper.
- `nvidia/parakeet-tdt-0.6b-v3` full F32 safetensors **2,508,311,120 bytes exact**: fits alone but leaves ~1.5GB — do not co-reside with an LLM; use the 714MB q8 GGUF.
- `stepfun-ai/GOT-OCR2_0` 1.43GB BF16: memory-fits, but custom `GOTQwenForCausalLM` code has no verified GGUF/ONNX/Candle path → effectively Python-subprocess-only.
- `nvidia/parakeet-tdt_ctc-0.6b-v2` and `csukuangfj/sherpa-onnx-pyannote-segmentation-3.0`: API returned **401 — UNVERIFIED** (likely renamed or gated); do not plan on them.

## LICENSE RISKS
- **Gated (HF token/account required):** `pyannote/speaker-diarization-3.1` and `pyannote/segmentation-3.0` — `gated:"auto"`, MIT but terms acceptance + token needed for downloads (breaks unattended first-run installs).
- **Gated + community license:** `meta-llama/Llama-3.2-1B-Instruct` — `gated:"manual"`, `license:llama3.2`: accepts-terms gate, "Built with Llama" attribution, 700M-MAU clause. Avoid for a distributed desktop app.
- **Attribution licenses:** NVIDIA Parakeet & Titanet are **CC-BY-4.0** (not Apache/MIT) — require credit; fine for local app but must be disclosed in about/licenses UI.
- Non-commercial: none of the recommended picks; all recommended are MIT/Apache-2.0.

## LIMITATIONS
- Sizes marked "est." are param×bits math, not fetched GGUF files; verify on the quant repo before shipping. Official whisper.cpp repo uses legacy `.bin` ggml format, not `.gguf`.
- GTX 1650 (Turing, sm_75): no BF16 hardware — Qwen/GOT BF16 weights must go through GGUF conversion; use fp16/int8 paths elsewhere.
- Parakeet GGUF arch `asr` requires a very recent llama.cpp; if unsupported at build time, fall back to whisper-small or ONNX int4 (`efederici/...`, UNVERIFIED).
- Moonshine, Florence, GOT-OCR, pyannote Python: require the optional isolated Python worker; no verified Rust-native path.
- bge-small is English-only; for multilingual notes consider `BAAI/bge-m3` (not fetched — `UNVERIFIED`).
- Windows: ONNX Runtime and llama.cpp both ship x64 Windows binaries; CUDA EP for 4GB cards and DirectML EP both viable. No HTTP server needed — all run in-process or as child processes.
