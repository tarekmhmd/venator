# Agent C — Architecture & Integration

**Scope:** Tauri 2 plugins, Rust media/ML crates, integration mechanics, GTX 1650 limits, adapter design.
**Evidence:** crates.io API, docs.rs feature pages, tauri.app docs and the plugins-workspace README, fetched this session; nothing was compiled or benchmarked. VERIFIED = fetched; ASSUMED = judgement or estimate.

## 1. Tauri 2

All seven official plugins are **stable 2.x** (no prerelease tags on crates.io). crates.io `max_version` is already `3.0.0-alpha.*` for Tauri and each plugin, so **pin 2.x**. Plugins require **Rust >= 1.94** (plugins README, VERIFIED); Windows needs MSVC C++ Build Tools and WebView2 (tauri.app, VERIFIED).

| Component | Crate | Latest 2.x | Status |
|---|---|---|---|
| Core | tauri | 2.13.0 | stable |
| SQL | tauri-plugin-sql | 2.7.0 | stable (wraps sqlx) |
| FS | tauri-plugin-fs | 2.8.0 | stable |
| Dialog | tauri-plugin-dialog | 2.9.0 | stable |
| Shell/sidecar | tauri-plugin-shell | 2.6.0 | stable |
| Notification | tauri-plugin-notification | 2.8.1 | stable |
| Updater | tauri-plugin-updater | 2.14.1 | stable |
| Store | tauri-plugin-store | 2.5.1 | stable |

Use fs, dialog, shell, notification, updater, store. **Skip tauri-plugin-sql**: rusqlite owns the database; the plugin would duplicate sqlx and expose storage to JS.

## 2. Verified crates

| Area | Crate | Version | License | Role | Windows risk |
|---|---|---|---|---|---|
| Media | ffmpeg-sidecar | 2.7.1 | MIT | Wrap standalone `ffmpeg.exe` | MED: ship ~100 MB exe; FFmpeg build license varies |
| Media | ffmpeg-next | 9.1.0 | WTFPL | Bind FFmpeg libs | **HIGH**: dev libs + MSVC linking |
| Media | symphonia | 0.6.1 | MPL-2.0 | Pure-Rust audio decode | LOW |
| Audio | rubato | 5.1.0 | MIT OR Apache-2.0 | Resample to 16 kHz mono | LOW |
| VAD | webrtc-vad | 0.4.0 | MIT | WebRTC VAD | LOW |
| VAD | silero-vad | 0.1.0 | GPL-2.0 | Silero VAD | **AVOID**: copyleft; wrapper `voice_activity_detector` 0.2.1 is non-standard |
| ASR | whisper-rs | 0.16.0 | Unlicense | whisper.cpp; `cuda`/`vulkan` features verified | MED-HIGH: cmake+MSVC, CUDA/Vulkan SDK |
| ASR | sherpa-rs | 0.6.8 | MIT | sherpa-onnx bindings | MED: prebuilt native libs |
| ML | ort | 2.0.0-rc.15 | MIT OR Apache-2.0 | ONNX Runtime; `directml`/`cuda` verified | MED: RC API, downloads binaries |
| ML | candle-core | 0.11.1 | MIT OR Apache-2.0 | Pure-Rust inference | MED: CUDA needs toolkit |
| LLM | llama-cpp | 0.3.2 | MIT OR Apache-2.0 | llama.cpp, GGUF | **HIGH**: cmake/MSVC; docs.rs build absent |
| DB | rusqlite | 0.43.0 | MIT | Sync SQLite; `bundled` sets `SQLITE_ENABLE_FTS5` (VERIFIED) | LOW-MED: MSVC compiles SQLite |
| DB | sqlx | 0.9.1 | MIT OR Apache-2.0 | Async SQL; `sqlite-bundled` | MED: async runtime, macro compile cost |
| Export | printpdf | 0.13.1 | MIT AND BSD-3-Clause | PDF generation | LOW |
| Export | lopdf | 0.48.0 | MIT | Low-level PDF edit | LOW |
| Export | pulldown-cmark | 0.13.6 | MIT | Markdown | LOW |
| Export | docx-rs | 0.4.22 | MIT | DOCX writer | LOW |
| Extract | pdf-extract | 0.12.1 | MIT | PDF text | LOW-MED |
| Extract | zip | 9.9.0 | MIT | DOCX/PPTX containers | LOW |

## 3. One choice per concern

- **Media:** `ffmpeg-sidecar` with an LGPL FFmpeg build. `ffmpeg-next` loses on Windows linkage; `symphonia` is the audio-only fallback.
- **ASR:** `whisper-rs`; `sherpa-rs` only if streaming/diarization is required.
- **LLM:** `llama-cpp` with quantized GGUF; `candle` for custom models; drop `mistralrs`.
- **Resample/VAD:** `rubato` + `webrtc-vad`; add Silero via `ort` later rather than a GPL wrapper.
- **Store:** `rusqlite` (bundled, FTS5); `sqlx` only if async DB becomes mandatory.
- **Export:** `printpdf`, `pulldown-cmark`, `docx-rs`; `lopdf` only to edit PDFs.
- **Extraction:** `pdf-extract` for PDF; `zip` + XML for DOCX/PPTX.

## 4. Adapters and IPC

```rust
pub struct Cancel(pub Arc<AtomicBool>);
pub struct Progress { pub stage: Stage, pub done: u64, pub total: Option<u64> }
pub type ProgressSink = dyn Fn(Progress) + Send + Sync;

pub trait Asr: Send + Sync {
    fn transcribe(&self, audio: &[f32], cfg: &AsrCfg, p: &ProgressSink, c: &Cancel)
        -> Result<Transcript, AsrError>;
}
pub trait Llm: Send + Sync {
    fn complete(&self, prompt: &str, cfg: &LlmCfg, p: &ProgressSink, c: &Cancel,
                on_token: &mut dyn FnMut(&str)) -> Result<String, LlmError>;
}
pub trait Media: Send + Sync {
    fn probe(&self, src: &Path) -> Result<MediaInfo, MediaError>;
    fn audio_16k_mono(&self, src: &Path, c: &Cancel) -> Result<Vec<f32>, MediaError>;
}
pub trait Export: Send + Sync {
    fn export(&self, doc: &NotesDoc, fmt: ExportFormat, out: &Path) -> Result<(), ExportError>;
}
pub trait Store: Send + Sync {
    fn save(&self, note: &Note) -> Result<NoteId, StoreError>;
    fn search(&self, q: &str, limit: u32) -> Result<Vec<Hit>, StoreError>;
}
// Tauri State holds Arc<dyn Asr>, Arc<dyn Llm>, etc., chosen at startup.
```

**IPC:** React calls `invoke("start_job", { req, onEvent: channel })`; an async `#[tauri::command]` registers the job and `tauri::async_runtime::spawn_blocking` runs `media -> vad -> asr -> llm -> store -> export`. Stages send `JobEvent::{Stage, Progress, Partial, Done, Failed}` over `tauri::ipc::Channel<JobEvent>`. Tauri docs (VERIFIED) say events are JSON and low-throughput, while **Channels are fast and ordered**. Cancellation: `JobRegistry` maps `JobId -> Cancel` plus the sidecar child; `cancel_job` sets the flag and kills the child; engines poll between blocks.

**Bundling (Tauri docs, VERIFIED):** `bundle.externalBin` entries need a `-$TARGET_TRIPLE` suffix, e.g. `ffmpeg-x86_64-pc-windows-msvc.exe`; capabilities must allow `shell:allow-execute`/`spawn` with argument validators. Keep models in app-data (resources or checksum-verified first-run download), never inside the exe. Exact `resources` keys: ASSUMED, not fetched.

**No UI blocking:** inference off the IPC thread; one worker per engine; SQLite connection per worker; throttle progress to >=100 ms; lazy-load models on first job.

## 5. GPU: GTX 1650 4 GB

**Hardware (VERIFIED via GPU databases):** 4 GB GDDR5, 128-bit, **128 GB/s**, 896 CUDA cores, compute capability **7.5** (Turing); no Tensor Cores (ASSUMED).

- **Primary: CUDA.** `whisper-rs` exposes `cuda` (VERIFIED); `llama-cpp` upstream supports CUDA but its feature list was not fetchable (UNVERIFIED); `cudarc` is the mature Rust CUDA layer.
- **Fallback: Vulkan** (`whisper-rs` feature VERIFIED; `wgpu` covers Vulkan/DX12).
- **DirectML:** only `ort`'s `directml` feature (VERIFIED); useless for whisper.cpp/llama.cpp. Do not standardize on it.
- **4 GB is tight.** The Windows compositor takes 0.3-0.5 GB (ASSUMED). fp16 weight ESTIMATES: Whisper small ~0.5 GB, medium ~1.5 GB, large-v3 ~3.1 GB, before compute buffers. A 3B LLM at Q4 is ~2 GB plus KV cache; 7B Q4 is ~4 GB+ and will not fit. **Run one GPU model at a time, unload ASR before the LLM, cap the LLM at 1-3B Q4 with 2k context.**
- **Throughput:** generation is memory-bound. 128 GB/s over ~2 GB of 3B-Q4 weights gives a ~64 tok/s ceiling; realistic 10-25 tok/s (ESTIMATE). CPU fallback fits in 16 GB RAM but is far slower (UNVERIFIED).

## 6. CONFLICTS & DUPLICATION

- **rusqlite vs sqlx vs tauri-plugin-sql** → rusqlite. sqlx duplicates the driver and forces async; the plugin duplicates both and exposes storage to JS.
- **whisper-rs vs sherpa-rs** → whisper-rs; shipping two ASR runtimes is waste.
- **candle vs ort vs llama-cpp** → llama-cpp for LLM; ort only for ONNX (VAD/embeddings); candle only for unsupported models. All three would bloat build and binary.
- **ffmpeg-next vs ffmpeg-sidecar vs symphonia** → ffmpeg-sidecar; symphonia only for audio-only.
- **printpdf vs lopdf** → printpdf to generate, lopdf to edit.
- **Tauri events vs channels** → channels for progress, events for app-wide notices.

## 7. RISKS

1. **4 GB VRAM:** OOM or slowdown if ASR and LLM overlap; enforce serialization and size caps.
2. **Native builds:** whisper.cpp, llama.cpp and CUDA (MSVC, cmake, libclang, SDK versions) are the fragile part.
3. **Licensing:** FFmpeg builds may be GPL; model weights have their own terms; `whisper-rs` is Unlicense.
4. **Tauri 3 alpha:** pin 2.x; it is already `max_version`.
5. **Cancellation latency:** native inference may not abort promptly; killing the sidecar is the hard stop.

## 8. LIMITATIONS

- Nothing was compiled or benchmarked; VRAM, throughput and latency are estimates.
- Feature flags only where docs.rs exposed them; `llama-cpp` docs.rs returns 404, so its GPU features are UNVERIFIED.
- Native libraries (whisper.cpp, llama.cpp, ONNX Runtime, FFmpeg) may carry licenses different from their Rust wrappers; those were not fetched.
- Plugin stability is inferred from semver release numbers and the official plugin list.
