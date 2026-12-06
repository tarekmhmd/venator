# QA Report — Project Venator Stack Audit (Agent 5, Integration/Security/QA)

**Scope:** intended stack — Tauri 2.x (+ fs/dialog/shell/notification/updater/store plugins), Rust, rusqlite bundled + FTS5, ffmpeg-sidecar (LGPL ffmpeg.exe), earshot 2.0.0, whisper-rs 0.16.0 + whisper-large-v3-turbo q5_0, llama-cpp-2 0.1.161 + Qwen2.5-1.5B Q4, anydoc, printpdf, docx-rs, pulldown-cmark; target GTX 1650 (4GB VRAM, sm_75) / 16GB RAM / Windows. Full matrix: `E:\venator\manifests\dependency-matrix.md`.

**Environment constraints honored:** cargo, rustc, node, ffmpeg NOT installed; nothing installed; no model weights downloaded; no git commits/pushes; writes only inside `E:\venator\.team\work\agent5\` plus the matrix copy under `manifests/`.

## 1. Dependency compatibility matrix (summary)

| crate | pin | license | native build | Rust/MSRV | Windows risk | CUDA risk | conflict | verdict |
|---|---|---|---|---|---|---|---|---|
| tauri | "2.13" | MIT/Apache | none (binds WebView2) | 1.79+ (Tauri 2) | **2.13 does not exist** | none | plugins | UNVERIFIED — likely version typo |
| tauri plugins (fs/dialog/shell/notification/updater/store) | floating | MIT/Apache | none | 1.79+ | low | none | tauri version | VERIFY against real Tauri 2.x |
| rusqlite | bundled + fts5 | ISC/Unlicense | build.rs compiles sqlite3 C amalgamation via MSVC | 1.56+ | medium (needs cl.exe/MSVC) | none | FTS5 needs `bundled`+`fts5` | OK if MSVC present |
| ffmpeg-sidecar | — | LGPL (ffmpeg.exe) | runtime **download** of ffmpeg.exe | n/a | **high** (internet at runtime) | none | LGPL vs GPL build flavor | RISK — vendor + verify license build |
| earshot | 2.0.0 | unknown | unknown | unknown | **high** (crate not confirmed) | none | possible typo/typosquat | BLOCK until crate confirmed |
| whisper-rs | 0.16.0 | MIT/Apache-2.0 (NOT Unlicense) | build.rs + CMake compiles whisper.cpp C++ | 1.79+ | medium (needs CMake + MSVC) | needs CUDA toolkit for GPU | claims "Unlicense" in stack are wrong | OK after license correction |
| whisper-large-v3-turbo q5_0 | — | model weights ≠ code | none | n/a | none | sm_75 OK, ~1.5GB | model license vs code license | DO NOT DOWNLOAD (constraint) |
| llama-cpp-2 | 0.1.161 | MIT | build.rs + CMake compiles llama.cpp C++ | 1.79+ | medium (CMake + MSVC) | **toolkit missing** (sm_75 supported) | CPU-only without CUDA | BLOCK for GPU path |
| Qwen2.5-1.5B Q4 | — | model weights ≠ code | none | n/a | none | sm_75 OK, ~0.8GB | model license vs code license | DO NOT DOWNLOAD (constraint) |
| anydoc | — | unknown | unknown | unknown | **high** (crate not confirmed) | none | possible typo/typosquat | BLOCK until crate confirmed |
| printpdf | — | MIT | pure Rust | 1.56+ | low | none | none | OK |
| docx-rs | — | MIT/Apache | pure Rust | 1.56+ | low | none | none | OK |
| pulldown-cmark | — | MIT/Apache | pure Rust | 1.56+ | low | none | none | OK |

## 2. Native toolchain for a clean Windows build (none currently installed)

1. **Rust toolchain 1.79+** (Tauri 2 MSRV; cargo/rustc absent — install blocked pending approval).
2. **MSVC Build Tools + Windows 10/11 SDK** (C++ workload) — required by rusqlite bundled, whisper-rs, llama-cpp-2 C++ compilation.
3. **CMake 3.25+** — required by whisper-rs and llama-cpp-2 build scripts.
4. **WebView2 bootstrapper + WebView2 SDK** — required by Tauri 2.
5. **CUDA Toolkit 12.x (nvcc)** — required for GTX 1650 sm_75 GPU offload in llama-cpp-2/whisper; sm_75 is supported by CUDA, but the toolkit is not installed and cannot be installed without approval; without it, CPU-only inference.
6. LLVM/libclang: not required by any listed crate under an MSVC toolchain.

MSRV claims could not be verified (`cargo --version` cannot run). No `Cargo.toml`/`Cargo.lock` exists — every crate is currently floating; a pinned lockfile is mandatory.

## 3. License/security findings

- **ffmpeg.exe shipping:** LGPL is ship-able if source is offered and the user can replace it; ffmpeg release builds may include GPL/non-free codecs (e.g. libfdk_aac), flipping it to GPL. ffmpeg-sidecar downloads the binary at runtime — supply-chain risk, no offline build, integrity must be pinned (sha256) and vendored.
- **whisper-rs license:** crate is MIT/Apache-2.0; stack claim of "Unlicense" is incorrect (whisper.cpp is MIT). Correct before integration.
- **Model weights vs code:** whisper-large-v3-turbo and Qwen2.5-1.5B Q4 carry separate model-weight licenses; verify before bundling. Downloads prohibited by current constraints.
- **build.rs / binary downloads:** rusqlite (build.rs, C), whisper-rs (build.rs + CMake), llama-cpp-2 (build.rs + CMake), ffmpeg-sidecar (runtime ffmpeg.exe download).
- **Typosquat/existence:** `earshot 2.0.0` and `anydoc` are not confirmed on crates.io — treat as potential typosquats/missing crates until verified.
- **Pinned vs floating:** no lockfile; all versions floating — pin everything.

## 4. Test strategy

- **Unit/mock:** mock ffmpeg binary paths, STT/LLM responses, sqlite (in-memory), Tauri plugin IPC; test in CI without native tools where possible.
- **Real hardware (mandatory):** GTX 1650 — measure peak VRAM (must stay ≤4GB shared), transcription real-time factor for whisper-large-v3-turbo q5_0, time-to-first-token for Qwen2.5-1.5B Q4 (CPU baseline and CUDA if approved), installer size, cold start.
- **Reproducibility:** pinned `Cargo.lock`, exact crate versions, vendored ffmpeg.exe with checksum, offline builds, zero runtime downloads.

## 5. Blockers (require owner approval — nothing installed yet)

1. Install Rust toolchain (cargo/rustc) — nothing compiles without it.
2. Install MSVC Build Tools + CMake.
3. Install CUDA Toolkit 12.x for sm_75, or accept CPU-only inference.
4. Confirm/fix Tauri version ("2.13" does not exist).
5. Verify `earshot 2.0.0` and `anydoc` exist on crates.io.
6. WebView2 runtime/SDK for Tauri dev builds.
No git commits/pushes and no model-weight downloads under current constraints.
