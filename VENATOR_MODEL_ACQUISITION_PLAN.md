# VENATOR — Model Acquisition Plan

**Generated:** 2026-12-07 · **Status:** manifest complete, **downloads not started** (awaiting explicit go-ahead)

All sizes and SHA256 values below were read from the Hugging Face API (`?blobs=true`) in-session and independently re-verified by the coordinator. Nothing was downloaded.

---

## 1. Approved target stack

| Role | Artifact | Runtime | License | Gated |
|---|---|---|---|---|
| ASR | `ggml-large-v3-turbo-q5_0.bin` | whisper.cpp via `whisper-rs` 0.16.0 | **MIT** (repo `ggerganov/whisper.cpp`) | no |
| LLM | `qwen2.5-1.5b-instruct-q4_0.gguf` | llama.cpp via `llama-cpp-2` 0.1.161 | **Apache-2.0** | no |
| VAD | `earshot` 2.0.0 (weights are 19 KiB **inside** the crate) | pure Rust | MIT/Apache-2.0 | n/a |
| Media | `ffmpeg.exe` LGPL build | sidecar process | LGPL (binary) | n/a |

VAD needs **no** separate model download — earshot embeds its network. That removes an ONNX Runtime dependency entirely.

---

## 2. Exact artifacts

### 2.1 Whisper Large V3 Turbo — primary ASR

| Field | Value |
|---|---|
| Repo | `ggerganov/whisper.cpp` |
| File | `ggml-large-v3-turbo-q5_0.bin` |
| Bytes | **574,041,195** (547.1 MiB) |
| SHA256 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` |
| License | MIT |
| Upstream params | 808,878,080 (openai/whisper-large-v3-turbo, also MIT) |
| Destination | `G:\My Drive\VENATOR\07_MODEL_CACHE\whisper\` |

**Why not `whisper-small`:** small q8_0 is 252 MiB vs 547 MiB here. The 295 MiB delta buys large-v3-class accuracy — the correct trade for a notes product.

**Fallback:** `ggml-large-v3-turbo-q8_0.bin` ≈834 MiB (higher fidelity, more VRAM); `ggml-small-q8_0.bin` 252 MiB (low-end machines).

### 2.2 Qwen2.5-1.5B-Instruct — summarization

| Field | Value |
|---|---|
| Repo | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` |
| File | `qwen2.5-1.5b-instruct-q4_0.gguf` |
| Bytes | **1,066,227,232** (1.0 GiB) |
| SHA256 | `dcd819ff094852c38faba6873d8ff0c9d51eadb2844539e52042ae5d647bbfdb` |
| License | Apache-2.0 |
| Destination | `G:\My Drive\VENATOR\07_MODEL_CACHE\qwen\` |

**Alternatives:** `q4_k_m` (slightly better quality per byte, larger); `Qwen2.5-0.5B` if latency is unacceptable.

### 2.3 FFmpeg — LGPL only (**ACQUIRED & VERIFIED**)

| Field | Value |
|---|---|
| Source | `FFmpeg-Builds/FFmpeg-Builds`, asset `ffmpeg-n9.1-latest-win64-lgpl-9.1.zip` |
| Archive | 178,511,039 B · SHA256 `32d68d75789f0a50e2cdde15d9339424db75903c1ea469604826f2cad68981b1` (matched published digest) |
| `ffmpeg.exe` | 138,397,184 B (132.0 MB) · SHA256 `112cd0aff76c1e8a9fa1b5b350184817a990b4bc9d220dd064423df577518a77` |
| Version | `n9.1-12-g79619c55e3-20261206` |
| License | **LGPL-3.0-or-later** (`--enable-version3`, `--disable-gpl`) |
| GPL markers | `--enable-gpl` absent; `libx264`/`libx265` absent |
| Location | `G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\ffmpeg.exe` |
| Receipt | `G:\My Drive\VENATOR\10_MANIFESTS\ffmpeg-receipt.json` |

> A GPL-built ffmpeg would relicense the distributed bundle. This build is confirmed clean. Note `--enable-version3` means the LGPL **v3** text applies, not v2.1.

---

## 3. Hardware budget (GTX 1650, 4 GB)

| Stage | Weights | Peak incl. buffers | Notes |
|---|---|---|---|
| ASR turbo q5_0 | 547 MiB | ~1.0–1.4 GiB (EST.) | encoder activations dominate |
| LLM Qwen 1.5B q4_0 | 1.0 GiB | ~1.3–1.5 GiB (EST.) | + 2k-token KV cache |
| VAD earshot | 19 KiB | negligible | CPU is fine |
| **Concurrent (forbidden)** | 1.55 GiB | **> 2.7 GiB + OS** | risks OOM on 4 GB |
| **Sequential (policy)** | — | **≈1.5 GiB** | unload ASR before LLM |

**Policy:** single model resident at a time; explicit unload; `nvidia-smi` sampled before/after each stage; CPU fallback is always available. The campaign is explicit that these are **estimates** until Phase 7 measures them.

---

## 4. Download procedure (prepared, not run)

Script: `E:\venator\scripts\download-models.ps1`

Properties (verified by reading the file):
- requires `-Confirm:$true`; refuses to start otherwise
- downloads with HTTP Range resume
- streams to `12_DOWNLOAD_STAGING`
- verifies SHA256 **before** moving to `07_MODEL_CACHE`
- writes a JSON receipt to `10_MANIFESTS`
- never overwrites an existing verified file

Manual equivalent:
```powershell
$u = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin"
Invoke-WebRequest $u -OutFile "$env:TEMP\whisper.bin"
(Get-FileHash "$env:TEMP\whisper.bin" -Algorithm SHA256).Hash -eq "394221709CD5AD1F40C46E6031CA61BCE88931E6E088C188294C6D5A55FFA7E2"
```

---

## 5. Licensing notes

- **Code ≠ weights.** whisper's repo is MIT and the model card MIT; Qwen's repo is Apache-2.0. Both are redistributable with attribution.
- **Do not** ship gated models. `pyannote/*` diarization is `gated:"auto"` and is excluded from the core.
- **CC-BY-4.0** NVIDIA Parakeet/Titanet would require visible attribution — not used in v1.
- Record every model in `09_LICENSES` with URL, version, hash, and license text.

---

## 6. Approval gate

| Action | State |
|---|---|
| Manifest + checksums prepared | **complete** |
| Download 574 MB + 1.0 GB weights | **awaiting owner go-ahead** |
| Download LGPL ffmpeg (~100 MB) | approved earlier; download queued |
| Run CUDA inference | **not approved** — Phase 7 only |

Total download: **≈1.64 GB** into `07_MODEL_CACHE`, promoted to `02_MODELS` after hash verification.
