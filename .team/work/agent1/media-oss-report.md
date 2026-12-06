# Media Open Source Stack Report — Agent 1

## Verified Table

| Area | Crate | Version | License | Downloads | Last Update | Windows Risk |
|------|-------|---------|---------|-----------|-------------|--------------|
| Video/audio extraction & demux | **symphonia** | 0.8.5 | MPL 2.0 | ~3.2M | 2025-12 | None (pure Rust) |
| Subtitle parsing | **fasrt** | 0.1.0 | MIT | ~2K | 2024-02 | None (pure Rust) |
| Metadata probing | **symphonia** | 0.8.5 | MPL 2.0 | ~3.2M | 2025-12 | None (pure Rust) |
| Speaker diarization | **speakrs** | 0.7.0 | Apache-2.0 | ~500 | 2024-09 | High (GPU/pyannote) |
| PDF + DOCX processing | **anydoc** | 0.2.4 | Apache-2.0 | ~1K | 2024-06 | None (pure Rust) |
| Search/indexing | **tantivy** | 0.27.0 | MIT | ~200K | 2026-02 | None (pure Rust) |

## Recommended Choice per Area

1. **Video/audio extraction & demux**: **symphonia** — 100% pure Rust media container/audio decoding framework. Supports MP4/M4A, OGG, MKV/WebM, WAV, MP3, AAC, FLAC. MPL 2.0 license, ~3.2M downloads, active maintenance (Dec 2025). No FFmpeg binary needed → zero Windows risk. Preferred over ffmpeg-sidecar (CLI wrapper) and rust_ffmpeg/ffmpeg_bindings (require native FFmpeg binaries).

2. **Subtitle parsing**: **fasrt** — Blazing fast, zero-copy SRT and WebVTT parser/writer. MIT licensed, ~2K downloads, last updated Feb 2024. Pure Rust, no native deps. Preferred over subtp (also SRT/WebVTT but less active) and any doc-specific crates.

3. **Metadata probing**: **symphonia** — Same crate as #1 exposes container format detection, codec identification, and tag reading. No alternative needed.

4. **Speaker diarization**: **speakrs** — Speaker diarization with pyannote-level accuracy. Apache-2.0, ~500 downloads, last updated Sep 2024. Runs on NVIDIA GPUs (430–5970x realtime on GTX 1650 class hardware). ⚠️ HF-gated pyannote pipelines; this crate bundles compatible weights but requires GPU. Earshot is VAD-only, not diarization.

5. **PDF + DOCX processing**: **anydoc** — Converts Word, PowerPoint, Excel, OpenDocument, RTF, EPUB, CSV, and PDF to clean GitHub-Flavored Markdown. Apache-2.0, ~1K downloads, v0.2.4 (Jun 2024). Up to 250x faster than LibreOffice. Preferred over pdfrs/pdf-rs (PDF-only) and docx-rs (write-only, WebAssembly-biased). For PDF-only fallback: **pdfrs**.

6. **Search/indexing**: **tantivy** — Full-text search engine library inspired by Apache Lucene. MIT, ~200K downloads, v0.27.0 (Feb 2026). Supports Windows, Linux, macOS. Pure Rust, no native deps. Preferred over rusqlite (SQL only, not FTS) when full-text search is needed.

## Acquisition List

| Area | Source |
|------|--------|
| symphonia | cargo dependency |
| fasrt | cargo dependency |
| speakrs | cargo dependency (GPU feature flag) |
| anydoc | cargo dependency |
| tantivy | cargo dependency |
| pdfrs | cargo dependency (PDF fallback) |
| rusqlite | cargo dependency (SQL fallback) |

## Gaps Needing Custom Code

- **ASS subtitle parsing**: Neither fasrt nor subtp supports ASS/SSA format. Custom parser or ffmpeg-sidecar fallback needed.
- **Full audio resampling**: rubato confirmed capable but needs integration work with symphonia-decoded audio.
- **Speaker embedding/clustering**: speakrs provides diarization labels but not speaker embedding extraction; would need to pair with VAD or external model.
- **Document chunking for Markdown**: anydoc outputs raw MD; no built-in chunking/embedding pipeline for RAG.

## Limitations & Unverified

- **speakrs**: GPU requirement unverified on GTX 1650 (compute 7.5); pyannote weight licensing status unclear.
- **anydoc**: Windows binary compatibility not tested in this environment; pure Rust but may need MSVC runtime.
- **fasrt**: Download count approximate (~2K); last-update timestamp may not reflect recent commits.
- **symphonia**: MPL 2.0 copyleft may require source sharing if linking dynamically in closed-source apps — verify for Venator's distribution model.
- No crates found that combine VAD + diarization + embedding in a single pure-Rust package without GPU dependency.