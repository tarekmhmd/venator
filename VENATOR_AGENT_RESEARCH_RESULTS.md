# VENATOR — Consolidated Research Results

**Coordinator:** DeepSeek V4.1 Flash Free · **Date:** 2026-12-07
**Agents:** A (OSS, `opencode/nemotron-3.5-lightning-free`), B (HF models, `opencode/mimo-v2.6-flash-free`), C (architecture, `opencode/subq-savant-1.4-free`)
**Independent reports:** `agent-a-oss.md`, `agent-b-models.md`, `agent-c-architecture.md`
**Cross-reviews:** `review-a-of-b.md`, `review-b-of-a.md`

> **Evidence standard.** `VERIFIED` = I fetched the source (crates.io API, Hugging Face API, repo README, quant repo file listing) in this session. `EST.` = arithmetic from verified parameter counts, not a measured benchmark. Nothing was downloaded, compiled, or committed.

---

## 0. Verdict in one paragraph

Venator's entire pipeline is buildable in Rust with permissive licenses and **no HTTP server**. The correct shape is a bundled `ffmpeg` sidecar → 16 kHz mono → **earshot** VAD → **whisper-large-v3-turbo q5_0 (547 MB)** ASR → **Qwen2.5-1.5B-Instruct Q4** summarization → `rusqlite` + FTS5 → `printpdf`/`docx-rs` export, orchestrated by Tauri 2 channels with strict GPU serialization. Total concurrent VRAM stays under ~1.5 GB of the 4 GB card. Python is needed only for optional extras (OCR, vision captioning), never for the core.

---

## 1. Final recommended stack

| Concern | Choice | License | Why this one | Rejected |
|---|---|---|---|---|
| Media demux/extract | `ffmpeg-sidecar` 2.7.1 | MIT | wraps a standalone `ffmpeg.exe`; no dev-lib linkage hell on Windows | `ffmpeg-next` (WTFPL, MSVC dev libs, HIGH risk) |
| Audio decode fallback | `symphonia` 0.6.1 | MPL-2.0 | pure Rust, no external binary, audio-only | — |
| Resample | `rubato` 5.1.0 | MIT/Apache | standard 16 kHz mono conversion | — |
| VAD | **`earshot` 2.0.0** | MIT/Apache | pure Rust, **58 KiB** binary, 19 KiB weights, **no ONNX runtime**, 674k downloads | `webrtc-vad` (last release **2019**), `silero-vad` (GPL-2.0), `voice_activity_detector` (non-standard license) |
| ASR | **`whisper-large-v3-turbo` q5_0** via `whisper-rs` 0.16.0 | model MIT; binding Unlicense | **547 MB** weights, large-class accuracy, 99 languages | `whisper-small` (too weak), `large-v3` q5_0 1,031 MB (too heavy) |
| LLM inference | **`llama-cpp-2` 0.1.161** | MIT/Apache | maintained fork, 2.25M dl, Nov-2026 release; GGUF | `llama-cpp` 0.3.2 (last release **2024-04**, stale), `mistralrs` (heavy build) |
| Summarizer | **`Qwen2.5-1.5B-Instruct` Q4** | Apache-2.0 | ~1.0–1.1 GB EST., fits alongside ASR sequentially | `Qwen2.5-7B` (4.3–4.5 GB EST. — will not fit), Llama-3.2 (gated + community license) |
| Store | `rusqlite` 0.43.0 `bundled` | MIT | `SQLITE_ENABLE_FTS5` set by build script (VERIFIED); one driver, no async runtime | `sqlx` (duplicate driver), `tauri-plugin-sql` (exposes DB to JS) |
| Document import | **`anydoc` 0.2.5** | MIT | **pure Rust**, 1.6M dl, Word/PPT/Excel/ODF/RTF/EPUB/CSV/PDF → GFM Markdown, no network calls | `dotext` (2017, stale) |
| PDF export | `printpdf` 0.13.1 | MIT AND BSD-3 | generation only | `genpdf` (2021, stale) |
| Markdown | `pulldown-cmark` 0.13.6 | MIT | 233M dl | — |
| DOCX export | `docx-rs` 0.4.22 | MIT | writer | — |
| PDF edit/merge | `lopdf` 0.48.0 | MIT | only if editing existing PDFs | — |
| Desktop shell | `tauri` **2.13.0** + 6 plugins | MIT/Apache | stable 2.x | Tauri `3.0.0-alpha.6` (do not adopt) |
| Diarization (phase 2) | `onnx-community/pyannote-segmentation-3.0` int8 1.54 MB + speaker-embed ONNX | MIT, **ungated** | only ungated, redistributable path found | `pyannote/speaker-diarization-3.1` (**gated: auto**) |
| Vision/OCR (optional) | `microsoft/Florence-2-base` 231.6M | MIT | Python worker only; not core | `GOT-OCR2_0` (Apache-2.0 but Python-only) |
| Embeddings | `bge-small-en-v1.5` 33.4M | MIT | ONNX ships in repo; ~34 MB int8 | — |

---

## 2. GitHub findings (Agent A, audited)

### 2.1 What holds up

- **`whisper-rs` 0.16.0** — 2.46M downloads, 1.34M recent, released 2026-03-12. Agent A flagged "GitHub archived" — true, the GitHub repo is archived, but the crate lives at **`codeberg.org/tazz4843/whisper-rs`** and is actively released. Rejecting it for archival risk was wrong.
- **`rusty_ffmpeg` 0.17.0+ffmpeg.8.1** — 499k downloads, MIT, real. Still loses to `ffmpeg-sidecar` on Windows linkage.
- **`pdfrs` 0.2.2** — Apache-2.0, 38.6k downloads, repo `yingkitw/pdfrs` confirmed.
- **`fasrt` 0.5.0** — real, MIT/Apache, but only **2,954 downloads** and ~9 months old. "Battle-tested" was overstated. Viable parser, not a proven one.
- **`subtp` 0.2.0** — MIT/Apache, 63k downloads, but last released 2024-02. Stale-but-stable alternative to `fasrt`.

### 2.2 What was wrong (caught by cross-review + my checks)

| Claim | Correction |
|---|---|
| `speakrs` is MIT | **Apache-2.0** |
| `speakrs` bundles pretrained models offline | **False** — models are fetched from Hugging Face on first use; crate is 567 KB |
| `speakrs` requires a GPU | **False** — a native `cpu` feature exists |
| `tantivy` is Apache-2.0 | **MIT** |
| `anydoc` is a Rust+Node hybrid needing Node | **False** — the Rust crate is standalone and makes no network calls; Node/Python/WASM are optional bindings. **Un-rejected; now the recommended importer** |
| Silero VAD is accurate "across 6,000+ languages" | Meaningless — VAD is language-agnostic. Marketing copy from the crate README, not a benchmark |
| `silero-vad-rust` is the VAD to use | Works, but drags **onnxruntime.dll (~70 MB)**. `earshot` does the same job in 58 KiB |
| `litesearch` is by Karthik777 | crates.io declares repo **`otabekoff/litesearch`**, 11 downloads. Either way: unusable |
| `tauri-plugin-sync` is a candidate | **22 total downloads** — dropped |
| `pdfsmith` license unknown | MIT, but only 172 downloads → dropped |

### 2.3 What was missing

- **`earshot`** — the best Rust VAD for this product was not in the top 5.
- **`llama-cpp-2`** — the maintained llama.cpp binding, absent from both A and C.
- **`anydoc`** was present but wrongly rejected, which is worse than missing.

---

## 3. Hugging Face findings (Agent B, audited)

All of B's core metadata reproduced exactly against the HF API.

| Model | Params (exact) | License | Gated | Fits 4 GB |
|---|---|---|---|---|
| `openai/whisper-small` | 241,734,912 | apache-2.0 | no | yes |
| **`openai/whisper-large-v3-turbo`** | **808,878,080** | **mit** | no | **yes — q5_0 547 MB** |
| `openai/whisper-large-v3` | 1,543,490,560 | apache-2.0 | no | tight; q5_0 1,031 MB |
| `onnx-community/silero-vad` | — | mit | no | trivial (int8 639 KB) |
| `onnx-community/pyannote-segmentation-3.0` | — | mit | **no** | trivial (int8 1.54 MB) |
| `pyannote/segmentation-3.0` (original) | — | mit | **auto** | avoid — token + terms |
| `microsoft/Florence-2-base` | 231,567,705 | mit | no | yes (fp16 442 MB) |
| `Qwen/Qwen2.5-1.5B-Instruct` | 1,543,714,304 | apache-2.0 | no | yes (Q4 ~1.0–1.1 GB EST.) |
| `BAAI/bge-small-en-v1.5` | 33,360,512 | mit | no | trivial |

### 3.1 The ASR decision, with hard numbers

Sizes read directly from `ggerganov/whisper.cpp` (MIT, ungated):

| File | Exact size |
|---|---|
| `ggml-small-q8_0.bin` | 252 MB |
| `ggml-medium-q5_0.bin` | 514 MB |
| **`ggml-large-v3-turbo-q5_0.bin`** | **547 MB** |
| `ggml-large-v3-turbo-q8_0.bin` | 834 MB |
| `ggml-large-v3-q5_0.bin` | 1,031 MB |

Agent B recommended `whisper-small` for safety. That is the wrong trade. **`turbo-q5_0` costs 295 MB more than `small-q8_0` and 33 MB more than `medium-q5_0`**, while giving large-v3-class transcription with a 4-layer decoder (fast). On a 4 GB card this is not close — for a notes product, transcript fidelity is the product. **Ship turbo q5_0; keep small q8_0 as the low-end fallback.**

### 3.2 Genuine licensing traps B caught

- `pyannote/speaker-diarization-3.1` and `pyannote/segmentation-3.0` are MIT but **`gated:"auto"`** → needs an HF token and terms acceptance, which breaks unattended first-run installs. The `onnx-community` mirror is the escape hatch.
- `meta-llama/Llama-3.2-1B-Instruct` is `gated:"manual"` + Llama 3.2 community license (attribution, 700M-MAU clause). Avoid for a distributed app.
- NVIDIA Parakeet/Titanet are **CC-BY-4.0** → must credit in an About/licenses screen, not silently bundled.

### 3.3 Hardware truth for the GTX 1650

- Turing **sm_75**: no BF16 hardware. BF16 weights must go through GGUF/fp16/int8.
- 4 GB VRAM, 128 GB/s bandwidth → LLM decode is bandwidth-bound; realistic 10–25 tok/s for a 3B Q4 (EST.).
- `Qwen2.5-7B` Q4 ≈ 4.3–4.5 GB EST. → **does not fit**. `whisper-large-v3` f16 (3.09 GB) does not fit with encoder buffers. `parakeet-tdt-0.6b-v3` F32 2.51 GB fits alone but must never co-reside with the LLM.

---

## 4. Integration recommendations (Agent C, audited)

### 4.1 Tauri 2 — verified versions, one trap

Every version C cited reproduced exactly (Tauri 2.13.0, sql 2.7.0, fs 2.8.0, dialog 2.9.0, shell 2.6.0, notification 2.8.1, updater 2.14.1, store 2.5.1). The trap: **crates.io `max_version` for `tauri` and every plugin is already `3.0.0-alpha.*`**. A naive `cargo add tauri` today gets you the alpha. **Pin `2.x` explicitly.**

Use: `fs`, `dialog`, `shell` (sidecar), `notification`, `updater`, `store`.
Skip: `tauri-plugin-sql` — it duplicates sqlx and hands the DB to JavaScript, bypassing pipeline invariants. The Rust core owns SQLite via `rusqlite`.

### 4.2 Process architecture

```
React (invoke + Channel)
  └─ #[tauri::command] async start_job → spawn_blocking
       media (ffmpeg-sidecar) → vad (earshot) → asr (whisper-rs)
         → llm (llama-cpp-2) → store (rusqlite+FTS5) → export
  ← Channel<JobEvent::{Stage, Progress, Partial, Done, Failed}>
```

- **Channels, not events**, for progress: Tauri docs state events are JSON and low-throughput; channels are fast and ordered.
- **Cancellation** is a `JobRegistry: JobId → (Arc<AtomicBool>, sidecar child)`. `cancel_job` sets the flag *and* kills the child — native inference does not abort promptly on its own.
- **No inference on the IPC thread.** One worker per engine; SQLite connection per worker; throttle progress to ≥100 ms; lazy-load models on first job.
- **Bundling:** `bundle.externalBin` entries require the `-$TARGET_TRIPLE` suffix (`ffmpeg-x86_64-pc-windows-msvc.exe`); capabilities must allow `shell:allow-execute` / `spawn` with argument validators. Models go in app-data, never inside the exe.

### 4.3 Adapter boundaries (from C, kept)

```rust
pub trait Media: Send + Sync {
    fn probe(&self, src: &Path) -> Result<MediaInfo, MediaError>;
    fn audio_16k_mono(&self, src: &Path, c: &Cancel) -> Result<Vec<f32>, MediaError>;
}
pub trait Asr: Send + Sync {
    fn transcribe(&self, audio: &[f32], cfg: &AsrCfg, p: &ProgressSink, c: &Cancel)
        -> Result<Transcript, AsrError>;
}
pub trait Llm: Send + Sync {
    fn complete(&self, prompt: &str, cfg: &LlmCfg, p: &ProgressSink, c: &Cancel,
                on_token: &mut dyn FnMut(&str)) -> Result<String, LlmError>;
}
pub trait Store: Send + Sync {
    fn save(&self, note: &Note) -> Result<NoteId, StoreError>;
    fn search(&self, q: &str, limit: u32) -> Result<Vec<Hit>, StoreError>;
}
pub trait Export: Send + Sync {
    fn export(&self, doc: &NotesDoc, fmt: ExportFormat, out: &Path) -> Result<(), ExportError>;
}
```
Selected at startup, held as `Arc<dyn Trait>` in Tauri state. This is what lets turbo/small, 1.5B/0.5B, and CUDA/CPU be swapped without touching the pipeline.

### 4.4 Corrections to C

| C's choice | Correction | Reason |
|---|---|---|
| `llama-cpp` 0.3.2 | **`llama-cpp-2` 0.1.161** | C's pick last shipped **2024-04-29**; `llama-cpp-2` shipped 2026-11-03, 2.25M downloads |
| `webrtc-vad` 0.4.0 | **`earshot` 2.0.0** | WebRTC VAD last released **2019**; earshot is 2026, MIT/Apache, 674k downloads, no ONNX |
| No document importer | **`anydoc`** | fills the DOCX/PPTX → Markdown need C left to "zip + XML by hand" |
| `sherpa-rs` 0.6.8 | optional only | last release 2025-10; fine for diarization, unnecessary for core |

### 4.5 VRAM budget for 4 GB (EST.)

| Stage | Weights | Peak with buffers |
|---|---|---|
| FFmpeg extract | CPU RAM | — |
| earshot VAD | 19 KiB | negligible |
| whisper turbo q5_0 | 547 MB | ~1.0–1.4 GB |
| Qwen 1.5B Q4 + 2k KV | ~1.0–1.1 GB | ~1.3–1.5 GB |
| bge-small int8 | ~34 MB | negligible |

**Rule: never run ASR and LLM at the same time.** Sequential peak ≈1.5 GB leaves headroom for the Windows compositor (0.3–0.5 GB). Diarization runs after ASR, on CPU, then unloads.

---

## 5. Rejected / do-not-use

| Item | Reason |
|---|---|
| `tauri-plugin-sync` | 22 total downloads |
| `litesearch` | 11 downloads; Python-facing |
| `pdfsmith` | 172 downloads |
| `dotext` | last release 2017 |
| `genpdf` | last release 2021 |
| `silero-vad` (crate) | GPL-2.0 |
| `voice_activity_detector` | license literally `non-standard` |
| `pyannote/speaker-diarization-3.1` | gated (`auto`) — blocks unattended install |
| `Llama-3.2-*` | gated (`manual`) + community license |
| `Qwen2.5-7B` | 4.3–4.5 GB EST. — exceeds 4 GB VRAM |
| `whisper-large-v3` f16 | 3.09 GB weights + buffers — OOM |
| `mistralrs` | heavy build for no benefit here |
| Tauri `3.0.0-alpha.6` | alpha; pin 2.x |

---

## 6. Open risks (honest)

1. **Nothing was compiled.** Every VRAM/throughput figure is an estimate from verified parameter counts. The 1.5 GB sequential peak needs a real measurement on the 1650.
2. **`turbo-q5_0` decode quality on accented/noisy audio is untested here.** It is the standard choice, but Venator's actual audio (lectures, screen recordings, voice memos) should be A/B tested against `medium-q5_0`.
3. **Diarization is not solved.** `pyannote-segmentation-3.0` gives speaker turns, but a matching, ungated, redistributable **speaker embedding** model was never fully verified (campplus/ecapa entries were metadata-only). Treat diarization as phase 2.
4. **FFmpeg binary licensing.** `ffmpeg-sidecar` is MIT, but the *ffmpeg.exe you ship* must be an LGPL build (no `--enable-gpl`), or Venator inherits GPL.
5. **Tauri plugin stability** was inferred from semver, not from release notes.
6. **Agent A's GitHub commit counts** conflicted with crates.io `created_at` dates on several rows; crates.io was treated as authoritative.

---

## 7. Cross-review ledger

Both reviews are in: `review-a-of-b.md` (Agent A auditing models) and `review-b-of-a.md` (Agent B auditing crates).

### 7.1 Agent B → Agent A (**highest-value artifact of the round**)

Independently reproduced four corrections, from scratch, matching my own crates.io checks:
`speakrs` is Apache-2.0 and downloads its models via `hf-hub` (not bundled) and has a CPU feature; `tantivy` is MIT; `anydoc` needs no Node; `earshot` beats `silero-vad-rust` on size, dependencies and adoption. It also softened A's over-harsh rejection of `whisper-rs` — correct, the crate is alive on Codeberg with 2.46M downloads.

One discrepancy, immaterial: A cited `litesearch` as `Karthik777/litesearch`; crates.io declares `otabekoff/litesearch` with 11 downloads. Rejected either way.

### 7.2 Agent A → Agent B

**Confirmed:** `whisper-large-v3-turbo` exists and is MIT (~0.8B); `onnx-community` mirrors of silero-vad and pyannote-segmentation-3.0 are MIT and ungated; the original `pyannote/segmentation-3.0` is `gated:"auto"`; Florence-2, Moonshine and GOT-OCR2 have **no Rust-reachable path**.

**Two errors in this review:**

1. It claims B's "q5_0 1.08 GB" referred to a 3B model. False — `ggml-large-v3-q5_0.bin` is exactly **1,031 MB**, and turbo q5_0 is **547 MB**. B's figure was right.
2. It calls `whisper-small` "prudent" because turbo's quant fit is "unverified", while its own math (~0.5 GB) already showed it fits. The verified 547 MB file listing settles it. A also could not fetch turbo's `config.json`; I did — **808,878,080 params**.

**Valid point retained:** if Florence-2 / GOT-OCR2 / Moonshine ever run, they must be an *optional isolated Python worker*, never on the critical path. Under the Rust-first mandate they are demoted to extras, and the core is unaffected.

### 7.3 Where the coordinator overruled the specialists

| Decision | Specialists said | Overruled to | Evidence |
|---|---|---|---|
| ASR model | A and B both leaned `whisper-small` | **`whisper-large-v3-turbo` q5_0** | 547 MB exact file; 808.9M params; MIT |
| VAD | A picked `silero-vad-rust`; C picked `webrtc-vad` (2019) | **`earshot`** | 58 KiB, no ONNX, 674k dl |
| LLM binding | C picked `llama-cpp` 0.3.2 | **`llama-cpp-2` 0.1.161** | C's pick last shipped 2024-04; replacement 2026-11 |
| Doc import | A rejected `anydoc` | **adopt `anydoc`** | pure Rust, no network, MIT, 1.6M dl |

### 7.4 Unresolved, low-stakes

- `fasrt`'s "38 µs / 26 KB WebVTT" benchmark — unreproducible; not used in any decision.
- `speakrs` diarization benchmarks and `earshot` AUROC parity (0.93/0.94 vs Silero 0.94/0.95) — vendor-measured, not independently reproduced. Neither changes a recommendation.

---

## 8. Build order

1. `cargo` workspace + Tauri 2.13 app shell, pinned 2.x, WebView2 + MSVC prerequisite check.
2. `Store` (rusqlite bundled + FTS5) and the `NotesDoc` schema.
3. `Media` adapter on `ffmpeg-sidecar` with a bundled LGPL ffmpeg.
4. `Asr` adapter: whisper-rs + turbo q5_0, with q5_0 checksum + first-run download.
5. `Llm` adapter: llama-cpp-2 + Qwen2.5-1.5B Q4.
6. `Export`: Markdown → PDF/DOCX.
7. `anydoc` import for attached documents.
8. Job registry, channel progress, cancellation — then measure real VRAM.
9. Only then: diarization, OCR, embeddings.
