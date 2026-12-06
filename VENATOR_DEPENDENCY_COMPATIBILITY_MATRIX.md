# VENATOR — Dependency Compatibility Matrix

**Generated:** 2026-12-07 · **Method:** crates.io API + Hugging Face API, fetched in-session. `VERIFIED` = fetched; `EST.` = arithmetic.

> **Correction notice.** Agent 5's QA report claimed "Tauri 2.13 does not exist", that `earshot` and `anydoc` are "unverified", and that `whisper-rs` is MIT/Apache. All four are **false** (see §5). Agent 1's media report also cited wrong versions. This matrix supersedes both.

---

## 1. Runtime / shell

| Crate | Pin | License | Native needs | Windows risk | Verdict |
|---|---|---|---|---|---|
| `tauri` | **2.13.0** (`=2.13`) | MIT/Apache-2.0 | WebView2, MSVC | LOW (WebView2 158.0.4370.61 present) | ADOPT |
| `tauri` | 3.0.0-alpha.6 | — | — | alpha churn | **REJECT** — crates.io `max_version` is already 3.0-alpha; `cargo add tauri` without a pin pulls it |
| `tauri-plugin-fs` | 2.8.0 | MIT/Apache | — | LOW | ADOPT |
| `tauri-plugin-dialog` | 2.9.0 | MIT/Apache | — | LOW | ADOPT |
| `tauri-plugin-shell` | 2.6.0 | MIT/Apache | — | LOW | ADOPT (sidecar) |
| `tauri-plugin-notification` | 2.8.1 | MIT/Apache | — | LOW | ADOPT |
| `tauri-plugin-updater` | 2.14.1 | MIT/Apache | — | LOW | ADOPT |
| `tauri-plugin-store` | 2.5.1 | MIT/Apache | — | LOW | ADOPT |
| `tauri-plugin-sql` | 2.7.0 | MIT/Apache | pulls `sqlx` | duplicate driver | **SKIP** |

---

## 2. Core pipeline

| Crate | Pin | License | Native needs | Windows risk | Conflict | Verdict |
|---|---|---|---|---|---|---|
| `rusqlite` | 0.43 (`bundled`) | MIT | MSVC compiles SQLite | LOW-MED | duplicates `sqlx` | ADOPT — `SQLITE_ENABLE_FTS5` is set in libsqlite3-sys build.rs |
| `earshot` | 2.0.0 | MIT/Apache-2.0 | none (pure Rust, 58 KiB) | **LOW** | none | ADOPT (VAD) |
| `whisper-rs` | 0.16.0 | **Unlicense** | cmake + MSVC + (opt) CUDA/Vulkan | MED-HIGH | none | ADOPT (ASR) |
| `llama-cpp-2` | 0.1.161 | MIT/Apache-2.0 | cmake + MSVC + **libclang** (bindgen) + (opt) CUDA | HIGH | none | ADOPT (LLM) |
| `llama-cpp` | 0.3.2 | MIT/Apache | same | HIGH | — | REJECT — last release **2024-04** |
| `ffmpeg-sidecar` | 2.7.1 | MIT | ships `ffmpeg.exe` | MED | — | ADOPT (media) |
| `ffmpeg-next` | 9.1.0 | WTFPL | FFmpeg dev libs + MSVC link | HIGH | duplicates sidecar | REJECT |
| `symphonia` | 0.6.1 | MPL-2.0 | none | LOW | audio-only | FALLBACK — cannot demux video containers |
| `rubato` | 5.1.0 | MIT/Apache | none | LOW | — | ADOPT (resample) |
| `anydoc` | 0.2.5 | **MIT** | none (pure Rust) | LOW | — | ADOPT (document import) |
| `printpdf` | 0.13.1 | MIT AND BSD-3 | none | LOW | — | ADOPT (PDF export) |
| `docx-rs` | 0.4.22 | MIT | none | LOW | — | ADOPT (DOCX export) |
| `pulldown-cmark` | 0.13.6 | MIT | none | LOW | — | ADOPT (Markdown) |
| `lopdf` | 0.48.0 | MIT | none | LOW | — | OPTIONAL (edit only) |
| `speakrs` | 0.8.1 | **Apache-2.0** | native CPU / CUDA / CoreML | MED | models fetched at runtime | PHASE 2 |
| `tantivy` | 0.27.0 | **MIT** | none | LOW | duplicates FTS5 | OPTIONAL — prefer SQLite FTS5 first |
| `fasrt` | 0.5.0 | MIT/Apache | none | LOW | — | OPTIONAL (subtitles; only 2,954 dl) |

---

## 3. Native toolchain prerequisites (Windows)

| Prerequisite | Status on this machine | Needed by |
|---|---|---|
| MSVC Build Tools 2022 (`VC.Tools.x86.x64`) | **MISSING** — not installed | all native crates + Rust linking |
| WebView2 Runtime | **PRESENT** (158.0.4370.61) | Tauri |
| CMake | provided by VS Build Tools workload `VCTools` | whisper.cpp, llama.cpp |
| LLVM / `libclang.dll` | **not confirmed** — bindgen needs it for `llama-cpp-2` | llama.cpp bindings |
| CUDA Toolkit | **MISSING** | GPU inference (optional; CPU fallback first) |
| Rust stable MSVC | installing | everything |
| Node.js LTS | installing | React/Vite UI |

**Build order dependency:** MSVC → Rust link → whisper-rs / llama-cpp-2 → Tauri.

---

## 4. Version-pinning policy

1. **Every native-heavy crate is pinned exactly** in `Cargo.toml` (`=x.y.z`), and `Cargo.lock` is committed.
2. `tauri` and all plugins **must** carry an explicit `2.x` pin — an unpinned resolve picks `3.0.0-alpha`.
3. No floating `*` or unconstrained `^` on FFI crates.
4. Upgrades happen only via a reviewed PR with a full build + test run.

---

## 5. Corrections to Agent 5

| Agent 5 claim | Reality (verified) |
|---|---|
| "Tauri 2.13 does not exist" | `tauri` **2.13.0** is the latest stable 2.x on crates.io; `3.0.0-alpha.6` is `max_version` |
| "`earshot 2.0.0` not confirmed" | Exists: 673,690 downloads, MIT/Apache, updated 2026-11-28 |
| "`anydoc` not confirmed" | Exists: 0.2.5, MIT, 1,621,855 downloads, updated 2026-11-18 |
| "`whisper-rs` is MIT/Apache, not Unlicense" | crates.io license field is **Unlicense** |
| "`rusqlite` is SQL only, not FTS" (Agent 1) | SQLite FTS5 is compiled in via `SQLITE_ENABLE_FTS5` |

Agent 5's correct findings, retained: no lockfile exists yet; CMake/CUDA are missing; LGPL-vs-GPL for the shipped `ffmpeg.exe` must be enforced; model weights carry licenses independent of their code.

---

## 6. Blocking issues

| # | Issue | Owner action |
|---|---|---|
| 1 | MSVC Build Tools not installed | installing (approved) |
| 2 | No `Cargo.lock` | generated on first build |
| 3 | `libclang` for bindgen may be absent | verify after VS install; LLVM install may be required |
| 4 | CUDA toolkit absent | CPU path first; GPU needs separate approval |
| 5 | FFmpeg binary not yet acquired | LGPL build approved, download pending |
