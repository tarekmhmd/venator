# Cross-Review: Agent B (HF/Models) → Agent A's OSS Report

All values below verified this session against `crates.io/api/v1/crates/<name>` and repo READMEs.

## Verification Table

| A's claim | Verified? | Actual value | Correction |
|---|---|---|---|
| **speakrs** license = MIT (TOP 5 #4) | ❌ | **Apache-2.0**, max 0.8.1, 12,690 dl, updated 2026-11-24 | Fix license |
| speakrs "pretrained models ship inside the crate for offline use" | ❌ | Crate is 567 KB; default feature = `online` (`hf-fetch/online`); models **downloaded from HuggingFace on first use** | Models are fetched, not bundled |
| speakrs "requires GPU for realtime" (GAPS) | ❌ | `cpu` feature exists (safetensors/rustfft); description: "native CPU/CoreML/CUDA inference" | CPU-only works; delete the GPU-required gap |
| **tantivy** license = Apache-2.0 (TOP 5 #5) | ❌ | **MIT**, max 0.27.0, 24.05M dl, updated 2026-10-17 | Fix license (MIT) |
| **fasrt** "battle-tested" (TOP 5 #1) | ⚠️ | Exists, `MIT OR Apache-2.0` ✓, but only **2,954 total dl**, first published 2026-03-10 | License fine; "battle-tested" overstated for a 9-month-old crate |
| **silero-vad-rust** (TOP 5 #2) | ✅ | MIT ✓, max 6.2.2, 7,430 dl, models bundled in crate (4.1 MB), needs onnxruntime.dll (70.3 MB) at runtime | Accurate as written |
| "Best-in-class accuracy across 6,000+ languages" | ❌ | Phrase copied from crate README ("trained on 6,000+ languages"). VAD is language-agnostic; no benchmark measures per-language accuracy over 6,000 languages | Meaningless claim — delete |
| **rusty_ffmpeg** (TOP 5 #3) | ✅ | MIT ✓, 499,514 dl, updated 2026-04-10 | Accurate |
| **anydoc** rejected: "Rust+Node hybrid; Node dependency" | ❌ | README: `cargo add anydoc` works standalone; "The Rust crate … never makes network calls"; Node/Python/WASM are **optional bindings**; MIT, **1,621,855 dl**, updated 2026-11-18 | Un-reject; it directly fills A's own "PDF/Markdown round-trip" gap |
| **whisper-rs** rejected: "archival risk" | ⚠️ | Crate alive: 0.16.0 published **2026-03-12**, repo = codeberg.org/tazz4843/whisper-rs, **2,463,246 dl** (1.34M recent) | Migration to Codeberg is real but crate is actively released; rejection too harsh |
| **pdfsmith** rejected; license "assumed permissive" | ✅ | MIT confirmed, 172 dl | Rejection (gen-only) stands |
| **earshot** barely considered | ❌ | max 2.0.0 (2026-11-28), **673,690 dl** (488K recent), `MIT OR Apache-2.0`, 75 KB crate, **no ONNX dep**, ~58 KiB binary, 106× faster than Silero, AUROC 0.93/0.94 vs Silero v6 0.94/0.95 | See adjudication below |
| **litesearch** owner/repo | ✅ | github.com/Karthik777/litesearch exists, 3★, 335 commits, Python (pyproject/uv), Apache-2.0 | A's "Python-facing" note accurate |
| **tauri-plugin-sync** candidate | ⚠️ | **22 total downloads** (11 per version), 2 versions, single author, 1,380 lines | Effectively unusable — flag, drop from candidates |

## MUST CHANGE
- **speakrs**: license → Apache-2.0; models are **downloaded via hf-hub, not bundled** (contradicts A's offline claim); `cpu` feature exists — remove "GPU required" gap.
- **tantivy**: license → **MIT**, not Apache-2.0.
- **anydoc**: un-reject. Rust crate is standalone; Node/Python are optional bindings; it fills the PDF→Markdown/DOCX gap.
- **silero "6,000+ languages"**: delete — VAD detects speech, not language; claim is marketing copy, not a measured accuracy result.
- **fasrt**: soften "battle-tested" (2,954 dl, ~9 months old).
- **tauri-plugin-sync**: 22 downloads — remove or explicitly flag as unused.

## SHOULD ADOPT INSTEAD
- **earshot over silero-vad-rust** for Venator's VAD: 90× downloads (673K vs 7.4K), 75 KB vs 4.1 MB crate, **no 70 MB onnxruntime.dll to bundle on Windows**, ~106× faster, near-parity AUROC (−0.01), language-agnostic, `no_std`+SIMD. Use silero-vad-rust only if Silero-v6's marginal accuracy edge proves necessary.
- **anydoc** as the primary document→Markdown converter (MIT, 1.6M dl, 4.4 ms median, pure Rust).
- Reconsider **whisper-rs** (Codeberg, but actively released, 2.46M dl) as the ASR binding instead of a hand-rolled sidecar.

## CANNOT VERIFY
- fasrt's "38 µs / 26 KB WebVTT" bench figure (not in crates.io data; not reproduced).
- speakrs' "pyannote-level accuracy" and `OwnedDiarizationPipeline::from_pretrained()` API (feature flags verified; benchmark/API not run).
- earshot vs silero real-world speed on Venator's GTX 1650 box (README numbers are vendor-measured on Ryzen).
- GitHub commit counts/dates in A's table (several differ from crates.io `created_at`; e.g. fasrt first publish 2026-03-10, not "2025-12-02").
