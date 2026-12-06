# Agent 2 — Local Inference Stack (Whisper turbo q5_0 + Qwen2.5-1.5B Q4)

Evidence: Hugging Face API `api/models/...` and `/tree/main?recursive=true&expand=true` (LFS `oid` = SHA256). Fetched this session.

## Artifact 1 — ASR: whisper-large-v3-turbo q5_0

| Field | Value |
|---|---|
| Repo id | `ggerganov/whisper.cpp` |
| File | `ggml-large-v3-turbo-q5_0.bin` |
| Bytes | 574,041,195 (547.4 MiB) |
| SHA256 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` |
| License | MIT (per API `cardData.license`) |
| Gated | No; public, not private |
| Runtime | whisper-rs (Rust) → whisper.cpp ggml; CUDA via `whisper-rs` `cuda` feature, CPU fallback always available |
| CUDA sm_75 | Yes — whisper.cpp CUDA supports Pascal+ (sm_50+); GTX 1650 (sm_75) supported |
| VRAM (ESTIMATE) | ~900–1,200 MB with CUDA (weights + KV + mel buffers) |
| RAM fallback (ESTIMATE) | ~800 MB–1.0 GB, CPU-only |
| Speed (ESTIMATE) | GPU: ~5–9× real-time on 30-min audio; CPU: ~2–4× real-time (8-thread). Not a benchmark. |

**Alternatives (same repo, fetched):** `q8_0` 874,188,075 B (SHA `317eb69c…`) — better accuracy, still fits 4 GB; f16 `ggml-large-v3-turbo.bin` 1,624,555,275 B (SHA `1fc70f77…`) — ~1.6 GB VRAM, risky alongside LLM. Recommendation: keep q5_0 as primary; q8_0 as quality upgrade if VRAM allows.

## Artifact 2 — LLM: Qwen2.5-1.5B-Instruct Q4 GGUF

| Field | Value |
|---|---|
| Repo id | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` |
| File | `qwen2.5-1.5b-instruct-q4_0.gguf` |
| Bytes | 1,066,227,232 (1,016.9 MiB) |
| SHA256 | `dcd819ff094852c38faba6873d8ff0c9d51eadb2844539e52042ae5d647bbfdb` |
| License | Apache-2.0 |
| Gated | No |
| Runtime | llama-cpp-2 (Rust binding of llama.cpp); `llama-sys` with `cuda` feature, CPU fallback (`GGML` backend) |
| CUDA sm_75 | Yes — llama.cpp CUDA targets sm_50+; sm_75 native |
| VRAM (ESTIMATE) | ~1.4–1.8 GB (1.02 GB weights + KV cache @ 8k ctx + compute buffer) |
| RAM fallback (ESTIMATE) | ~2.0–2.5 GB system RAM, CPU-only |
| Speed (ESTIMATE) | GPU: ~60–110 tok/s; CPU (8-thread): ~30–55 tok/s. Label: ESTIMATE. |

**Alternatives (fetched):** `q4_k_m` 1,117,320,736 B (SHA `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e`) — +4.8% size, better perplexity; recommended as primary. `q4_0` is the literal "Q4" ask and stays in manifest. Smaller: Qwen2.5-0.5B-Instruct Q4 (~400 MB) if VRAM pressure.

## Combined fit (ESTIMATE)
Whisper q5_0 (~1.1 GB) + Qwen q4_0 (~1.6 GB) ≈ 2.7 GB of 4,096 MiB — fits, but do not run both simultaneously at full ctx; serialize inference or cap Qwen ctx to 4k.

## Risks
1. **Build toolchain absent:** no cargo/rustc/CUDA toolkit installed; whisper-rs `cuda` and llama-cpp-2 `cuda` features require building C/C++/CUDA. Approval required to install — blocked until then. CPU builds need only Rust + a C compiler.
2. **Binary availability:** no prebuilt Rust crates ship GPU binaries; consider prebuilt llama.cpp/whisper.cpp binaries (download, not install) as fallback.
3. **Speed numbers are estimates**, not measured on this machine.
4. HF files can be re-uploaded; re-verify SHA256 at download time (script does this).
5. GGUF q4_0 quality is slightly below k-quants; switch to q4_k_m if quality matters.
