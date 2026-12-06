# VENATOR — GitHub Acquisition Manifest

**Generated:** 2026-12-07 · **Owner:** `tarekmhmd` · **Forks created:** 9 (all verified against their upstream parent)

This is the authoritative record of what Venator acquires, how, and under which license. "Fork", "Cargo dependency", "reference clone" and "vendored" are **not** interchangeable and are kept distinct here.

---

## 1. Acquisition summary

| # | Project | Method | License | Size | Approval | Purpose |
|---|---|---|---|---|---|---|
| 1 | `ggml-org/whisper.cpp` | **fork + local reference** | MIT | fork 0 B; clone ~50 MB | **fork approval pending** | ASR engine |
| 2 | `utilityai/llama-cpp-rs` | **cargo dep + fork** | Apache-2.0 | crate only | **fork approval pending** | LLM binding |
| 3 | `pykeio/earshot` | **cargo dep + fork** | MIT/Apache | crate | **fork approval pending** | VAD |
| 4 | `firecrawl/anydoc` | **cargo dep + fork** | MIT | crate | **fork approval pending** | document import |
| 5 | `quickwit-oss/tantivy` | **fork (optional runtime)** | MIT | crate | **fork approval pending** | FTS (fallback) |
| 6 | `CCExtractor/rusty_ffmpeg` | **fork (fallback)** | MIT | crate | **fork approval pending** | FFmpeg FFI fallback |
| 7 | `avencera/speakrs` | **fork** | Apache-2.0 | small | **fork approval pending** | diarization (P2) |
| 8 | `yingkitw/pdfrs` | **fork (preservation)** | Apache-2.0 | small | **fork approval pending** | PDF→Markdown |
| 9 | `findit-studio/fasrt` | **fork (preservation)** | Apache-2.0 | small | **fork approval pending** | subtitles |
| 10 | `BtbN/FFmpeg-Builds` (LGPL asset) | **binary download** | LGPL-2.1+ | ~100 MB | **approved** | media engine |
| 11 | `ggerganov/whisper.cpp` GGUF | **model download** | MIT | 574,041,195 B | **pending go-ahead** | ASR weights |
| 12 | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` | **model download** | Apache-2.0 | 1,066,227,232 B | **pending go-ahead** | LLM weights |
| 13 | `tauri-apps/tauri` | **cargo dep only** | Apache-2.0 | — | n/a | app shell |
| 14 | `tauri-apps/plugins-workspace` | **cargo deps only** | Apache-2.0 | — | n/a | fs/dialog/shell/etc. |
| 15 | `tazz4843/whisper-rs` | **REJECT** | Unlicense (crate) | — | — | GitHub mirror dead; use crate + Codeberg |

---

## 2. Per-item records

### 2.1 whisper.cpp
- Upstream: `https://github.com/ggml-org/whisper.cpp` · default `master` · MIT · 55,961★ · pushed 2026-12-01
- Fork target: `tarekmhmd/whisper.cpp`
- Local clone: `G:\My Drive\VENATOR\05_REFERENCE_REPOSITORIES\whisper.cpp`
- Runtime: the `whisper-rs` crate links whisper.cpp at build time — **the clone is reference only, not vendored**
- Upstream SHA at fork time: **to be recorded**

### 2.2 llama-cpp-rs
- Upstream: `https://github.com/utilityai/llama-cpp-rs` · `main` · Apache-2.0 · 683★
- Fork: `tarekmhmd/llama-cpp-rs`
- Runtime: crates `llama-cpp-2` **0.1.161** + `llama-cpp-sys-2` 0.1.161
- Native: CMake + MSVC + libclang (bindgen) + optional CUDA

### 2.3 earshot
- Upstream: `https://github.com/pykeio/earshot` · `main` · Apache-2.0 (GitHub) / MIT+Apache (crates.io) · 264★
- Fork: `tarekmhmd/earshot`
- Runtime: crate **2.0.0**; 19 KiB embedded weights; no ONNX
- Why fork: core dependency, tiny surface, plausible upstream patch for Windows edge cases

### 2.4 anydoc
- Upstream: `https://github.com/firecrawl/anydoc` · `main` · MIT · 23,878★
- Fork: `tarekmhmd/anydoc`
- Runtime: crate **0.2.5**; pure Rust, no network; DOCX/PPTX/XLSX/PDF→Markdown

### 2.5 tantivy
- Upstream: `https://github.com/quickwit-oss/tantivy` · `main` · MIT · 16,548★
- Fork: `tarekmhmd/tantivy`
- Runtime: **not in v1** — SQLite FTS5 covers notes search. Fork is for the optional scale-out path.

### 2.6 rusty_ffmpeg
- Upstream: `https://github.com/CCExtractor/rusty_ffmpeg` · `master` · MIT · 244★
- Fork: `tarekmhmd/rusty_ffmpeg`
- Runtime: fallback only; v1 uses `ffmpeg-sidecar` + an LGPL binary

### 2.7 speakrs
- Upstream: `https://github.com/avencera/speakrs` · `master` · Apache-2.0 · 194★
- Fork: `tarekmhmd/speakrs`
- Note: models are **downloaded at first use**, not bundled; CPU feature exists

### 2.8 pdfrs / fasrt (preservation)
- `https://github.com/yingkitw/pdfrs` · `main` · Apache-2.0 · 9★ · 1 maintainer
- `https://github.com/findit-studio/fasrt` · `main` · Apache-2.0 · 4★
- Both are single-maintainer, low-star, genuinely useful → fork to preserve availability

### 2.9 FFmpeg binary
- Source: BtbN/FFmpeg-Builds **LGPL** win64 asset
- Destination: `G:\My Drive\VENATOR\07_MODEL_CACHE\ffmpeg\`
- Constraint: no `--enable-gpl`; no x264/x265 in the shipped build
- SHA256: recorded on download

---

## 5. Fork record (created 2026-12-07)

All nine forks were created with `gh repo fork <upstream> --clone=false`, then verified with `gh api repos/tarekmhmd/<name> --jq .parent.full_name`.

| Fork | Parent (verified) | Upstream HEAD at fork time |
|---|---|---|
| `tarekmhmd/whisper.cpp` | `ggml-org/whisper.cpp` | `197887742188b0ca0368e350b6815e57a80e1375` |
| `tarekmhmd/llama-cpp-rs` | `utilityai/llama-cpp-rs` | `feebf11b8f06f7bdac44a101bc226cb785920b66` |
| `tarekmhmd/earshot` | `pykeio/earshot` | `159a700cf71d46a10affa383fe4ccd6466cf0aca` |
| `tarekmhmd/anydoc` | `firecrawl/anydoc` | `6feb6c2aedd69b97fa8af112ffeb187dcf79986e` |
| `tarekmhmd/rusty_ffmpeg` | `CCExtractor/rusty_ffmpeg` | `3a0752a7734319c23a100d63074c82eb74ea9434` |
| `tarekmhmd/tantivy` | `quickwit-oss/tantivy` | `893a6bd4407a4a2ebe933d017841600f20734350` |
| `tarekmhmd/speakrs` | `avencera/speakrs` | `f359ab16a9c5f6fe4af423801c9f9a5bfd09c691` |
| `tarekmhmd/pdfrs` | `yingkitw/pdfrs` | `28df0d405e4f3e548c8c0edc325eaec46b2b4ea1` |
| `tarekmhmd/fasrt` | `findit-studio/fasrt` | `1fd0bf9e49f66a82d693e2c75efb59e5bc2242dc` |

No commits, no pushes, no file changes were made to any fork. They are bookmarks with intact history.

---

## 6. Approval checklist

| Action | Status |
|---|---|
| 9 `gh repo fork` commands | **DONE** — 9 forks created and verified |
| LGPL ffmpeg download (~180 MB) | **DONE** — verified LGPLv3, hash recorded |
| whisper + Qwen weights (1.64 GB) | **approved — download running** |
| Reference clone of whisper.cpp (~50 MB) | **not started** — fork exists; clone is separate |
| CUDA toolkit | **not requested** — CPU/mock first |

---

## 4. Post-approval procedure

1. Run each `gh repo fork ... --clone=false`.
2. Record `git ls-remote <upstream> HEAD` SHA for every fork in this manifest.
3. In local clones add `upstream` remote with push disabled.
4. Copy license texts to `09_LICENSES`.
5. Verify each fork's parent via `gh api repos/tarekmhmd/<name> --jq .parent.full_name`.
6. Do **not** modify upstream content in a fork unless a real patch exists.
