# GitHub Acquisition Report — Project Venator (Agent 4 — GitHub Acquisition Specialist)

## Identity check
- `gh auth status`: OK — logged in as `tarekmhmd` (scopes: gist, read:org, repo, workflow)
- `gh api user/repos?per_page=100`: 15 repos under owner, ALL non-fork, none matching candidate upstreams.

## Candidate evaluation table

| upstream URL | owner | proposed fork name | license | default branch | latest release | last commit | maintenance | class | purpose | fork exists? |
|---|---|---|---|---|---|---|---|---|---|---|
| github.com/tauri-apps/tauri | tauri-apps | — (B: cargo dep `tauri`) | Apache-2.0 | dev | tauri-driver-v2.2.0 (2026-11-28) | 2026-12-06 | Very active (113,639★) | B DIRECT CARGO DEPENDENCY | Desktop/mobile app framework v2 | N/A |
| github.com/tauri-apps/plugins-workspace | tauri-apps | — (B: tauri-plugin-*) | Apache-2.0 | v2 | window-state-js-v2.5.1 (2026-11-30) | 2026-12-06 | Active (1,861★) | B DIRECT CARGO DEPENDENCY | Official Tauri plugin collection | N/A |
| github.com/ggml-org/whisper.cpp (ex-ggerganov) | ggml-org | — (B: cargo dep) | MIT | master | v1.9.6 (2026-11-23) | 2026-12-01 | Very active (55,961★) | B DIRECT CARGO DEPENDENCY | Speech-to-text / audio | N/A |
| github.com/huggingface/candle | huggingface | — (B: cargo dep `candle`) | Apache-2.0 | main | — | 2026-12-03 | Very active (21,535★) | B DIRECT CARGO DEPENDENCY | ML framework (alternative to burn/tch) | N/A |
| github.com/utilityai/llama-cpp-rs | utilityai | — (B: llama-cpp-rs) | Apache-2.0 | main | — | 2026-12-01 | Active (683★) | B DIRECT CARGO DEPENDENCY | llama.cpp Rust binding | N/A |
| github.com/tazz4843/whisper-rs | tazz4843 | — | MIT | master | — | 2025-07-30 | Stalled (~17 mo) | C LOCAL REFERENCE CLONE | Whisper binding | No |
| github.com/CCExtractor/rusty_ffmpeg | CCExtractor | tarekmhmd/rusty_ffmpeg | — | master | — | 2026-04-10 | Medium (244★) | C LOCAL REFERENCE CLONE | FFmpeg bindings | No |
| github.com/quickwit-oss/tantivy | quickwit-oss | tarekmhmd/tantivy | MIT | main | — | 2026-12-04 | Very active (16,548★) | D OPTIONAL FUTURE | Full-text / vector search | No |
| github.com/firecrawl/anydoc | firecrawl | tarekmhmd/anydoc | MIT | main | — | 2026-11-18 | Active (23,878★) | D OPTIONAL FUTURE | Document AI / RAG ingestion | No |
| github.com/avencera/speakrs | avencera | tarekmhmd/speakrs | Apache-2.0 | master | — | 2026-11-23 | Medium (194★) | D OPTIONAL FUTURE | Text-to-speech | No |
| github.com/yingkitw/pdfrs | yingkitw | tarekmhmd/pdfrs | — | main | — | 2026-12-04 | Low (9★) | D OPTIONAL FUTURE | PDF manipulation | No |
| github.com/findit-studio/fasrt | findit-studio | tarekmhmd/fasrt | — | main | — | 2026-09-05 | Low (4★) | D OPTIONAL FUTURE | ASR pipeline | No |
| github.com/pykeio/earshot | pykeio | — | — | main | — | 2026-11-28 | Medium (264★) | E REJECT | Audio transcription — low relevance | No |
| github.com/tauri-apps/create-tauri-app | tauri-apps | tarekmhmd/create-tauri-app | Apache-2.0 | dev | create-tauri-app-js-v4.8.1 (2026-12-03) | 2026-12-06 | Active (1,661★) | D OPTIONAL FUTURE | Scaffold CLI | No |

## Key findings
- No forks of any candidate exist under `tarekmhmd` yet.
- whisper.cpp upstream moved from `ggerganov` to `ggml-org` org (binding repo `tazz4843/whisper-rs` may live on Codeberg — unverified).
- Best direct-cargo picks: tauri (Apache-2.0), whisper.cpp (MIT), candle (Apache-2.0), llama-cpp-rs (Apache-2.0) — all prefer Cargo dependency over fork.

## APPROVAL REQUIRED

Exact `gh repo fork` commands (owner: tarekmhmd), one per line:

```
gh repo fork CCExtractor/rusty_ffmpeg tarekmhmd/rusty_ffmpeg
gh repo fork quickwit-oss/tantivy tarekmhmd/tantivy
gh repo fork firecrawl/anydoc tarekmhmd/anydoc
gh repo fork avencera/speakrs tarekmhmd/speakrs
gh repo fork yingkitw/pdfrs tarekmhmd/pdfrs
gh repo fork findit-studio/fasrt tarekmhmd/fasrt
gh repo fork tazz4843/whisper-rs tarekmhmd/whisper-rs
```

Expected size/impact: all tiny Rust repos (fork snapshot adds source only, <10 MB); impact = one curated mirror per repo under `tarekmhmd`; no forks exist yet so no name collisions.
