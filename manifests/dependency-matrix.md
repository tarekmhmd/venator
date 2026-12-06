# Dependency Compatibility Matrix — Project Venator

Target: GTX 1650 (4GB VRAM, sm_75) / 16GB RAM / Windows. Source: `E:\venator\.team\work\agent5\qa-report.md`.

|crate|version pin|license|native build needs|Rust version constraint|Windows risk|CUDA risk|conflict with another crate|verdict|
|---|---|---|---|---|---|---|---|---|
|tauri|"2.13"|MIT/Apache-2.0|none (binds WebView2)|1.79+ (Tauri 2 MSRV)|**2.13 does not exist — likely typo**|none|tauri plugins|UNVERIFIED — confirm real Tauri 2.x version|
|tauri plugins: fs, dialog, shell, notification, updater, store|floating|MIT/Apache-2.0|none|1.79+|low|none|tauri version|VERIFY against real Tauri 2.x|
|rusqlite (bundled + fts5)|floating|ISC|build.rs compiles sqlite3 C amalgamation via MSVC|1.56+|medium (needs cl.exe/MSVC Build Tools)|none|FTS5 requires `bundled`+`fts5` features|OK if MSVC present|
|ffmpeg-sidecar|floating|LGPL (ffmpeg.exe)|**runtime download** of ffmpeg.exe|n/a|high (internet at runtime, no offline build)|none|LGPL vs GPL build flavor (non-free codecs → GPL)|RISK — vendor ffmpeg.exe, pin sha256, verify build flavor|
|earshot|2.0.0|unknown|unknown|unknown|high (crate not confirmed on crates.io)|none|possible typo/typosquat|BLOCK until crate confirmed|
|whisper-rs|0.16.0|MIT/Apache-2.0 (NOT Unlicense — stack claim wrong)|build.rs + CMake compiles whisper.cpp C++|1.79+|medium (needs CMake + MSVC)|needs CUDA toolkit for GPU offload|claims "Unlicense" are incorrect|OK after license correction|
|whisper-large-v3-turbo q5_0 (weights)|—|model-weight license ≠ code license|none|n/a|none|sm_75 supported, ~1.5GB|model license vs code license|DO NOT DOWNLOAD (current constraint)|
|llama-cpp-2|0.1.161|MIT|build.rs + CMake compiles llama.cpp C++|1.79+|medium (needs CMake + MSVC)|**toolkit missing; sm_75 supported by CUDA**|CPU-only without CUDA|BLOCK for GPU path|
|Qwen2.5-1.5B Q4 (weights)|—|model-weight license ≠ code license|none|n/a|none|sm_75 supported, ~0.8GB|model license vs code license|DO NOT DOWNLOAD (current constraint)|
|anydoc|—|unknown|unknown|unknown|high (crate not confirmed)|none|possible typo/typosquat|BLOCK until crate confirmed|
|printpdf|floating|MIT|pure Rust|1.56+|low|none|none|OK|
|docx-rs|floating|MIT/Apache-2.0|pure Rust|1.56+|low|none|none|OK|
|pulldown-cmark|floating|MIT/Apache-2.0|pure Rust|1.56+|low|none|none|OK|

**Native toolchain required for clean Windows build (none installed):** Rust 1.79+, MSVC Build Tools + Windows SDK, CMake 3.25+, WebView2 bootstrapper+SDK, CUDA Toolkit 12.x (nvcc) for sm_75. LLVM/libclang not required under MSVC. No `Cargo.toml`/`Cargo.lock` exists — all versions floating; pin everything.
