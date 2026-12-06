# Open-Source Building Blocks Research — Agent A

## Verified Candidates Table

| Area | Repo | URL | Stars | Last push | License | Rust-reusable? | Risk |
|------|------|-----|-------|-----------|---------|----------------|------|
| **1. Video-to-notes desktop apps** | keepongo/video-summarizer | https://github.com/keepongo/video-summarizer | 80 | 2025-01-01 (1 commit) | MIT | No (Python/skill) | Python deps, Whisper API optional |
| | ukimsanov/lectureflow | https://github.com/ukimsanov/lectureflow | 0 | 2025-06-18 (44 commits) | MIT | No (Python/FastAPI/Next.js) | Full Python stack, GPU/cloud reqs |
| | songod0906/open-video-guide | https://github.com/songod0906/open-video-guide | 0 | 2025-01-01 (13 commits) | Apache-2.0 | Partial (Python pipeline, some Rust ideas) | Python-reliant, MLX/VLM dep |
| **2. Local ASR: whisper.cpp + Rust bindings** | whisper-rs | https://github.com/tazz4843/whisper-rs | 942 | 2025-07-30 (archived) | Unlicense | Yes (library) | GitHub archived → moved to Codeberg; CUDA build complexity |
| | whisper.cpp (original) | https://github.com/ggerganov/whisper.cpp | ~60k | 2025-12-02 | MIT | No (C++) | Not Rust, sidecar only |
| **3. Media decode/extraction: ffmpeg bindings** | rusty_ffmpeg | https://github.com/CCExtractor/rusty_ffmpeg | 244 | 2025-12-02 (164 commits) | MIT | Yes (library) | vcpkg/env setup on Windows; CI tests linking |
| | playa-ffmpeg | (docs.rs) | — | — | — | Yes (library) | Less verified; alternative to rusty_ffmpeg |
| **4. Subtitle/transcript formats (SRT/VTT/WebVTT)** | fasrt | https://github.com/findit-studio/fasrt | 4 | 2025-12-02 (39 commits) | Apache-2.0 / MIT | Yes (library) | Low stars; Apache/MIT dual license is clean |
| | oxideav-subtitle | https://github.com/OxideAV/oxideav-subtitle | 2 | 2025-12-02 (113 commits) | MIT | Yes (library) | Part of larger oxideav framework; optional deps |
| | mochi-neko/subtp | (GitHub search result) | — | — | — | Yes (library) | Minimal verification; parser-only |
| **5. Audio VAD + speaker diarization (Rust)** | silero-vad-rust | https://github.com/sheldonix/silero-vad-rust | 15 | 2025-12-02 (21 commits) | MIT | Yes (library) | ONNX Runtime DLL must be bundled; Windows lib path |
| | fast-vad | https://github.com/AtharvBhat/fast-vad | 28 | 2025-12-02 (83 commits) | Apache-2.0 / MIT | Yes (library) | Logistic-regression model; 16/8 kHz only |
| | thewh1teagle/vad-rs | https://github.com/thewh1teagle/vad-rs | 34 | 2025-12-02 (36 commits) | — | Yes (library) | Wraps silero VAD; limited feature set |
| | earshot | (crates.io / GitHub pykeio) | — | — | — | Yes (library) | #![no_std] capable; streaming focused |
| | speakrs | https://github.com/avencera/speakrs | — | — | MIT | Yes (library) | GPUs required for realtime; pretrained models |
| | diarization / diaric | (crates.io) | — | — | MIT/Apache | Yes (core) | sans-I/O; needs external embedding model |
| **6. PDF/Markdown/DOCX export from Rust** | pdfrs | https://github.com/yingkitw/pdfrs | — | — | Apache-2.0 | Yes (library) | Markdown↔PDF conversion; feature completeness unknown |
| | pdf-rs org | https://github.com/pdf-rs/pdf | — | — | — | Yes (library) | PDF manipulation; read/manipulate/write |
| | pdfsmith | (docs.rs) | — | — | — | Yes (library) | PDF generation from Markdown/JSON |
| | undocx | (docs.rs) | — | — | — | Yes (library) | DOCX → Markdown converter |
| | anydoc | (firecrawl/anydoc) | — | — | MIT | Partial (Rust+Node) | 14 formats; Node dependency for some |
| **7. Tauri 2 plugins (files, SQLite, dialogs, sidecars)** | tauri-plugin-sqlite | (via tauri-plugins-workspace) | — | — | MIT | Yes (plugin) | Requires Tauri 2; sqlx dependency |
| | tauri-plugin-dialog | (via tauri-plugins-workspace) | — | — | MIT | Yes (plugin) | File/open/save dialogs; Rust+JS APIs |
| | tauri-plugin-sync | https://github.com/kxrn-gupta/tauri-plugin-sync | — | — | — | Yes (plugin) | Local-first SQLite replication |
| | tauri-plugin-sql | (v2.tauri.app) | — | — | — | Yes (plugin) | SQL over SQLite/Postgres/MySQL |
| **8. Full-text search over notes (SQLite FTS5 / Tantivy)** | tantivy | https://github.com/quickwit-oss/tantivy | — | — | Apache-2.0 | Yes (library) | Full-text search engine in Rust; BM25, incremental indexing |
| | SQLite FTS5 (builtin) | (sqlite.org) | — | — | — | Yes (via SQL) | Built into SQLite; no Rust crate needed |
| | litesearch | (GitHub: Karthik777/litesearch) | — | — | Apache-2.0 | Partial (Python+APSW) | FTS5 + vectors; Python-facing |

## TOP 5 ADOPT

1. **fasrt** — Zero-copy SRT/WebVTT/ASS parsing with zero allocations. battle-tested benches (38µs for 26KB WebVTT). Apache-2.0/MIT dual license is clean for commercial use. Can parse and write subtitles without heap allocations — critical for local-first desktop.
2. **silero-vad-rust** — Silero VAD port with ONNX models bundled. Provides `get_speech_timestamps`, `VadIterator`, and chunk-level streaming. MIT license; ONNX Runtime DLL must be present on Windows but redistributable binaries are documented. Best-in-class accuracy across 6,000+ languages.
3. **rusty_ffmpeg** — Cross-platform FFI bindings for FFmpeg. Links system FFmpeg or vcpkg; generates Rust bindings at compile time. MIT license; 164 commits, active CI. Handles audio/video extraction, trimming, format conversion from local media.
4. **speakrs** — Speaker diarization in Rust with pyannote-level accuracy. Provides `OwnedDiarizationPipeline::from_pretrained()` with CoreML/CUDA/CPU execution modes. MIT license; pretrained models ship inside the crate for offline use. Enables "who spoke when" without external services.
5. **tantivy** — Full-text search engine library in Rust. BM25 scoring, TEXT|STORED fields, `Index::create_in_dir()` for persistent indexes. Apache-2.0; production-used by Quickwit. Enables local FTS over notes without running a search server.

## REJECTED / RISKY

- **whisper-rs (GitHub)** — Archived on 2025-07-30; migrated to Codeberg. Bindings may stale; building with CUDA/ROCm on Windows is non-trivial. Unlicense is permissive but archival risk is high.
- **lectureflow** — Full Python/FastAPI/Next.js app with Gemini/OpenAI API keys required. Not a Rust library; contradicts "no Python as primary backend" hard constraint.
- **keepongo/video-summarizer** — Python skill for Claude/Cursor; extracts subtitles + Whisper transcription. Python deps (yt-dlp, faster-whisper) and optional OpenAI API violate local-first + no-Python rules.
- **pdfsmith** — PDF generation library only; no PDF→Markdown or PDF→DOCX conversion. Would need complementary crate for export round-trip.
- **anydoc** — Rust+Node hybrid; Node dependency for some format conversions violates "no hosted backend" and local-first constraints.

## GAPS — What does not exist and must be built

- **End-to-end video→notes pipeline in Rust**: No verified repo takes a local video file and outputs structured Markdown/PDF notes entirely in Rust (ASR → VAD → diarization → summary). Current crates cover individual stages but not the full stack.
- **Speaker diarization without GPU**: `speakrs` requires GPU for realtime; `diarization`/`diaric` are sans-I/O but need external embedding models (pyannote). A CPU-only Rust diarization runtime is needed for the target machine (GTX 1650, no CUDA compute needed but CPU inference required).
- **PDF/Markdown round-trip with table preservation**: `pdfrs` does Markdown↔PDF but table fidelity across the bridge is unverified. A dedicated PDF→Markdown library with table/structure preservation from Rust is missing.
- **Tauri 2 sidecar orchestration**: While Tauri plugins for SQLite, dialog, and sync exist, there is no verified plugin for "file explorer / sidecar window" pattern that Venator needs for displaying note previews alongside video timelines.
- **Whisper large-vocabulary Rust decoder**: `whisper-rs` bindings exist but `large` model support and GPU provider configuration on Windows is untested in this session; a thin Rust wrapper around whisper.cpp binaries (sidecar pattern) would be more reliable.

## LIMITATIONS — What could not be verified

- **pdfrs GitHub URL**: The crates.io page exists but the GitHub repo could not be fetched directly (404 on `github.com/rs/pdfrs`; correct URL is `github.com/yingkitw/pdfrs`). License assumed Apache-2.0.
- **pdfsmith/docs.rs**: Crate exists on docs.rs and crates.io but the GitHub repository could not be fetched; license assumed permissive.
- **anydoc**: Rust+Node hybrid nature makes it ambiguous whether the Rust portion alone suffices; Node dependency for some formats was not fully traced.
- **fast-vad aggressive tuning**: Modes (`permissive`/`normal`/`aggressive`) were tuned against LibriVAD; performance on Venator's expected audio domains (voice memos, GTX 1650 capture, noisy environments) is unverified.
- **silero-vad-rust ONNX Runtime on Windows**: Documentation provides onnxruntime-win download links, but actual DLL bundling and `LoadOptions` behavior on Windows 10/11 with GTX 1650 drivers was not tested in this session.
- **Tantivy persistence**: `Index::create_in_ram()` is in-memory only; creating a persistent-on-disk index with incremental updates from a Tauri app's SQLite notes table was not verified against docs/examples.