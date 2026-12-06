# VENATOR — License & Attribution Audit

**Generated:** 2026-12-07 · **Method:** licenses read from crates.io metadata and the GitHub API in-session; model licenses read from the Hugging Face API. `VERIFIED` = fetched this session.

> **Scope.** Venator is a *shipped desktop binary*, so "we only use it as a dependency" is not the end of the analysis: statically linked Rust crates are conveyed inside the binary. This audit lists the obligation each one creates.

---

## 1. Project license decision

Venator's own code is **MIT OR Apache-2.0** (dual, Rust convention).

This is compatible with every dependency below **provided the shipped `ffmpeg.exe` is an LGPL build**. A GPL ffmpeg would force the combined distribution to GPL-3.0 and void that choice.

---

## 2. Verified dependency licenses

| Component | Version | License | Obligation when shipped | Status |
|---|---|---|---|---|
| `tauri` | 2.13.0 | MIT OR Apache-2.0 | include MIT/Apache notice | OK |
| `tauri-plugin-*` (fs, dialog, shell, notification, updater, store) | 2.x | MIT OR Apache-2.0 | same | OK |
| `rusqlite` | 0.43.0 | **MIT** | include notice; SQLite itself is **public domain** | OK |
| `libsqlite3-sys` (bundled) | via rusqlite | MIT | SQLite public domain, no attribution required | OK |
| `whisper-rs` | 0.16.0 | **Unlicense** | public-domain dedication; attribute voluntarily | OK |
| whisper.cpp (linked C++) | vendored by whisper-rs | **MIT** | include MIT notice | OK |
| `llama-cpp-2` / `llama-cpp-sys-2` | 0.1.161 | MIT OR Apache-2.0 | notice | OK |
| llama.cpp (linked C++) | vendored by sys crate | **MIT** | notice | OK |
| `earshot` | 2.0.0 | **MIT OR Apache-2.0** (crates.io) | notice | OK — see §5 |
| `ffmpeg-sidecar` | 2.7.1 | MIT | notice for the crate | OK |
| `ffmpeg.exe` (runtime) | BtbN LGPL build n9.1 (`--enable-version3`) | **LGPL-3.0-or-later** | ship LGPLv3 text, offer corresponding source, keep it replaceable | **VERIFIED CLEAN** |
| `anydoc` | 0.2.5 | **MIT** | notice | OK |
| `pdfrs` | crate | Apache-2.0 | NOTICE file if one exists | OK |
| `fasrt` | 0.5.0 | MIT OR Apache-2.0 (crate) / Apache-2.0 (GitHub) | notice | OK — see §5 |
| `symphonia` | 0.6.1 | **MPL-2.0** | file-level copyleft **only if we modify its files** | OK if unmodified |
| `rubato` | 5.1.0 | MIT OR Apache-2.0 | notice | OK |
| `printpdf` | 0.13.1 | **MIT AND BSD-3-Clause** | both notices required | OK |
| `docx-rs` | 0.4.22 | MIT | notice | OK |
| `pulldown-cmark` | 0.13.6 | MIT | notice | OK |
| `lopdf` | 0.48.0 | MIT | optional | OK |
| `tantivy` | 0.27.0 | **MIT** | optional, not in v1 | OK |
| `speakrs` | 0.8.1 | Apache-2.0 | notice; models are separate | OK, P2 |
| `tauri-plugin-sql` | 2.7.0 | MIT OR Apache-2.0 | not adopted | n/a |

---

## 3. Model weight licenses (separate from code)

| Model | Repo | License | Gated | Redistributable |
|---|---|---|---|---|
| Whisper large-v3-turbo GGML | `ggerganov/whisper.cpp` | **MIT** | no | yes, with notice |
| Whisper large-v3-turbo (original) | `openai/whisper-large-v3-turbo` | MIT | no | yes |
| Qwen2.5-1.5B-Instruct GGUF | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` | **Apache-2.0** | no | yes, with NOTICE |
| earshot VAD weights | embedded in crate | MIT OR Apache-2.0 | n/a | yes |
| `pyannote/segmentation-3.0` | HF | MIT but **`gated: auto`** | **YES** | **do not ship** |
| `onnx-community/pyannote-segmentation-3.0` | HF | MIT | no | mirror; unused in v1 |

**Rule:** a model's license is independent of the runtime's. Shipping `whisper-rs` (Unlicense) does not license the weights, and vice versa. All four shipped artifacts are permissive.

---

## 4. FFmpeg — the one real license risk

Two mutually exclusive facts:

1. FFmpeg is **LGPL** by default.
2. Enabling `--enable-gpl` (needed for x264/x265 and some filters) makes the *entire* build GPL.

**Acquired binary (verified 2026-12-07):**

| Field | Value |
|---|---|
| Archive | `ffmpeg-n9.1-latest-win64-lgpl-9.1.zip` |
| Archive bytes / SHA256 | 178,511,039 / `32d68d75789f0a50e2cdde15d9339424db75903c1ea469604826f2cad68981b1` |
| `ffmpeg.exe` bytes / SHA256 | 138,397,184 / `112cd0aff76c1e8a9fa1b5b350184817a990b4bc9d220dd064423df577518a77` |
| Version | `n9.1-12-g79619c55e3-20261206` |
| `--enable-gpl` | **absent** |
| `libx264` / `libx265` | **absent** (`--disable-libx264`, `--disable-libx265`) |
| `--enable-version3` | **present** → the applicable license is **LGPL-3.0-or-later**, not LGPL-2.1 |

Because `ffmpeg.exe` ships as a separate executable invoked as a sidecar process, LGPL §6 ("work that uses the library") applies rather than full static linking. To stay compliant:

- ship this **LGPL-only** build (`--disable-gpl`), re-verified by `ffmpeg -version` on every update;
- include the **LGPL-3.0** text in `09_LICENSES` (version3 changes which text applies);
- provide the exact build's corresponding source (BtbN publishes it);
- do **not** statically link FFmpeg into Venator;
- document version and SHA256 in the manifest so the offer of source is specific.

**Acceptance test:** `ffmpeg -version` output must not contain `--enable-gpl`, and must not contain `--enable-libx264` / `--enable-libx265` (beware: a naive search for `libx264` matches `--disable-libx264`).

---

## 5. Metadata discrepancies found

| Issue | Finding | Resolution |
|---|---|---|
| `earshot` | GitHub license API says **Apache-2.0**; crates.io says **MIT OR Apache-2.0**; crate docs say dual | Treat as dual; reproduce both texts. **Not a blocker.** |
| `whisper-rs` | GitHub repo is archived and its license file differs; crates.io field is **Unlicense** | Audit the actual crate tarball at vendoring time. Recorded as Unlicense. |
| `fasrt` | GitHub says Apache-2.0; crates.io says MIT OR Apache-2.0 | Dual is the safer assumption; include MIT text too. |
| `anydoc` | Agent 1 reported Apache-2.0 | **Wrong** — verified MIT on both GitHub and crates.io. MIT is *less* restrictive, so no harm. |
| `symphonia` | MPL-2.0 is not "MIT-like" | Only matters if we patch it. Venator does not. Documented. |

None of these change the project's license choice.

---

## 6. Attribution obligations checklist

To be generated into `09_LICENSES` and shipped in an **About → Third-party notices** screen:

- [ ] `THIRD_PARTY_NOTICES.md` — one entry per crate: name, version, license, repository URL.
- [ ] `LICENSES/` — verbatim texts for MIT, Apache-2.0, BSD-3-Clause, MPL-2.0, Unlicense, LGPL-2.1.
- [ ] Apache-2.0 `NOTICE` files from `printpdf`, Qwen, `llama-cpp-sys-2`, `pdfrs` (if present).
- [ ] FFmpeg LGPL text + build identification + source URL.
- [ ] Whisper and Qwen model cards referenced with their licenses.
- [ ] A generated notice step in the release pipeline (no manual drift).

---

## 7. Prohibited actions

1. Never ship a GPL ffmpeg build.
2. Never ship a `gated` model, or one whose license forbids redistribution.
3. Never relicense a fork — forks keep upstream licenses.
4. Never vendor MPL-2.0 files and modify them without publishing the modifications.
5. Never present a fork as original work.
6. Never remove license headers.

---

## 8. Verdict

| Area | Verdict |
|---|---|
| Core stack (Tauri, rusqlite, whisper-rs, llama-cpp-2, earshot, anydoc) | **CLEAR** — all permissive |
| Export stack (printpdf, docx-rs, pulldown-cmark) | **CLEAR** — dual notice for printpdf |
| Models (turbo q5_0, Qwen 1.5B, earshot) | **CLEAR** — MIT / Apache-2.0, ungated |
| FFmpeg | **CONDITIONAL** — LGPL build mandatory, verified at download |
| Diarization (`pyannote`) | **BLOCKED** — gated; excluded from v1 |
| Symphonia (optional) | **CLEAR if unmodified** |

**No blocker prevents shipping under MIT OR Apache-2.0.** The only enforceable condition is the LGPL ffmpeg binary, which is already the approved acquisition path.
