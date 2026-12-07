# D — Reuse audit (open-source work Venator can reuse)

Date: 2026-12-07. Research/inspect only; no downloads, no repo edits, no installs.

## 0) Repo context (MEASURED, local inspection)

- No browser extension / plugin system found. Grep for `browser extension|plugin system|extension's AI` across `VENATOR_*.md` returned no matches; `src-tauri/src/*.rs` + `crates/*/src/*.rs` "plugin/extension" hits are only file-extension helpers and `rusqlite::OptionalExtension` (`src-tauri/src/pipeline.rs`, `crates/venator-core/src/domain.rs:201-203`, `crates/venator-store/src/sqlite.rs:6`). (Confidence: high)
- Current LLM use is only transcript->Markdown notes prompt in `src-tauri/src/pipeline.rs:114-120` (`notes_prompt()`), invoked at stage `Llm` (lines 63-67, 180); output stored as `Note` summary/body. (Confidence: high)
- `crates/venator-llm/Cargo.toml` depends only on `venator-core` (no `llama-cpp-2`/`whisper-rs`/other runtime dep). `crates/venator-asr/Cargo.toml` likewise only `venator-core`. (MEASURED, local; confidence: high)

## 1) Local meeting/video note generators (transcript -> structured notes, small local LLM)

| Project | Stars/lang | License | Last push (GitHub API) | Kind | Reusable piece | Verdict |
|---|---:|---|---|---|---|---|
| Muesli-HQ/muesli https://github.com/Muesli-HQ/muesli | 1700 / Swift | MIT (repo API) | 2026-12-06 | macOS app (local Whisper + LLM) | Prompt/UX ideas only; no Rust/lib | MINE FOR IDEAS |
| paberr/ownscribe https://github.com/paberr/ownscribe | 110 / Python | MIT (https://github.com/paberr/ownscribe/blob/main/LICENSE) | 2026-08-14 | CLI app (local Whisper + Phi-4-mini/Ollama/LM Studio) | Prompt shaping for "structured meeting notes" idea; Python, not a lib | MINE FOR IDEAS |
| pretyflaco/millet https://github.com/pretyflaco/millet | 377 / Python | GPL-3.0 (API) | 2026-12-01 | Desktop/web app (local, diarization, AI summaries, PDF) | None safely reusable (GPL-3.0 copyleft; app, not lib) | SKIP |
| GauravRatnawat/murmur https://github.com/GauravRatnawat/murmur | 2 / Python | MIT (API) | 2026-11-07 | Local app (Whisper + local LLM) | Too small/immature; no reusable lib | SKIP |
| mmiretta/meetingnotes https://github.com/mmiretta/meetingnotes | 0 / HTML | MIT (API) | 2026-10-21 | Self-hosted web app (Whisper + Ollama/OpenAI-compatible) | No distinct reusable component | SKIP |

Confidence: medium (metadata MEASURED via GitHub API 2026-12-07; "structured notes with small local LLM" per repo descriptions, not runtime-verified).

## 2) Deterministic / extractive summarisation (Rust or portable)

| Crate/project | Version / updated (crates.io API) | Repo / license | Kind | Reusable piece | Verdict |
|---|---|---|---|---|---|
| `keyword_extraction` https://crates.io/api/v1/crates/keyword_extraction (1.5.0, 2024-10-12) | https://github.com/tugascript/keyword-extraction-rs LGPL-3.0 (GitHub API) | Rust lib (TF-IDF, RAKE, TextRank) | Real API for keyword/phrase extraction | **SKIP for code reuse** (LGPL-3.0 incompatible with clean Apache/MIT codebase; also stale) |
| `rake` https://crates.io/api/v1/crates/rake (0.3.6, 2025-02-20) | https://github.com/yaa110/rake-rs Apache-2.0 | Rust lib (RAKE keyword extraction) | Small, permissive, deterministic keyphrase extraction | MINE FOR IDEAS / small REUSE candidate (narrow scope; no summarization) |
| `matra` https://crates.io/api/v1/crates/matra (0.3.0, 2026-11-08) | https://github.com/mox-labs/matra (license UNVERIFIED via API timeout; crates.io metadata empty) | Rust lib + PyO3 (TF-IDF/TextRank/RAKE/YAKE) | Deterministic extractive summarization + keyphrases | MINE FOR IDEAS (license unverified; young project) |
| `scirs2-text` https://crates.io/api/v1/crates/scirs2-text (0.6.5, 2026-07-31) | https://github.com/cool-japan/scirs Apache-2.0, 313★ | Rust lib (text processing incl. TextRank per docs) | Possible algorithms, but heavy SciRS2 ecosystem dep surface | MINE FOR IDEAS (dependency weight/risk) |
| `summa` https://crates.io/api/v1/crates/summa (0.8.8, 2022-07-08) | https://github.com/izihawa/summa (license NOASSERTION) | Search engine (not summarizer) | Name misleading; not extractive summarisation | SKIP |
| yonk-labs/lede https://github.com/yonk-labs/lede | 6★ Python, Apache-2.0, pushed 2026-08-25 | Python ref impl; "Rust core port coming" (repo desc) | Deterministic extractive design (TextRank terms in Rust noted in README snippet) | MINE FOR IDEAS (portable algorithm design; not a shipped Rust crate) |

No real Rust crate found for cue-phrase action-item extraction; no LexRank-named crate found on crates.io (`textrank` crate name not found). (MEASURED via crates.io API queries 2026-12-07; confidence: medium-high.)

## 3) Prompt / schema collections (meeting notes)

| Project | License | Date | Kind | Reusable piece | Verdict |
|---|---|---|---|---|---|
| UladzKha/memnex https://github.com/UladzKha/memnex | CC0 (repo description: "CC0, versioned, validated with JSON Schema") | UNVERIFIED last push (not fetched) | Spec/schemas for transcript/summary/action items/decisions/provenance | JSON Schema concepts for meeting outputs (summary/decisions/action items/provenance) | MINE FOR IDEAS (verify license/file before copying) |
| Zackriya-Solutions/meetily templates https://github.com/Zackriya-Solutions/meetily/blob/main/frontend/src-tauri/templates/README.md | Repo license UNVERIFIED here (not fetched) | UNVERIFIED | App templates (`standard_meeting.json`: Summary/Key Decisions/Action Items/Discussion Highlights) | Section schema for notes | MINE FOR IDEAS (license must be checked before reuse) |
| JayRHa/agent-skills meeting-summarizer https://github.com/JayRHa/agent-skills/blob/main/meeting-summarizer/SKILL.md | UNVERIFIED | UNVERIFIED | Prompt/skill template (decisions + owned action items) | Prompt structure | MINE FOR IDEAS |

Confidence: low-medium (existence from web search; license/date not fully MEASURED except memnex CC0 claim from repo description).

## 4) Existing Rust bindings (whisper.cpp + llama.cpp) — maturity / last release

| Crate/project | Version / updated (crates.io API) | Repo / license / stars | Kind | Notes | Verdict |
|---|---|---|---|---|---|
| `whisper-rs` + `whisper-rs-sys` https://crates.io/api/v1/crates/whisper-rs (0.16.0, 2026-03-12) | https://codeberg.org/tazz4843/whisper-rs (crates.io repo); GitHub mirror https://github.com/tazz4843/whisper-rs archived=true, pushed 2025-07-30, Unlicense, 942★ | Library (bindgen to whisper.cpp) | Widely used (2,468,842 crate downloads per crates.io). Archive on GitHub but crates updated 2026-03-12 => active on Codeberg (MEASURED split signal). | **REUSE** (best-fit whisper.cpp binding) |
| `llama-cpp-2` + `llama-cpp-sys-2` https://crates.io/api/v1/crates/llama-cpp-2 (0.1.161, 2026-11-03) | https://github.com/utilityai/llama-cpp-rs Apache-2.0, 683★, pushed 2026-12-01 (GitHub API) | Library (bindgen to llama.cpp) | Very active; 2,249,273 downloads; matches context's pinned runtime. | **REUSE** (already chosen/pinned; direct fit) |
| `kalosm` https://crates.io/api/v1/crates/kalosm (0.4.0, 2025-02-09) | https://github.com/floneum/kalosm (floneum/floneum) Apache-2.0, 2238★, pushed 2026-11-24 | Framework (multi-modal local inference; wraps candle/others) | Higher-level than Venator needs; would impose framework + different backend (not llama.cpp-first). | MINE FOR IDEAS / SKIP for core binding |
| `mistral.rs` / crate `mistralrs` https://crates.io/api/v1/crates/mistralrs (0.8.1, 2026-04-02) | https://github.com/EricLBuehler/mistral.rs MIT, 7905★, pushed 2026-12-04 | Engine + Rust API (own inference stack) | Mature/active but heavy alternative runtime, not a whisper.cpp/llama.cpp drop-in for our stubs. | SKIP (wrong integration shape) |
| `candle-core` https://crates.io/api/v1/crates/candle-core (0.11.1, 2026-10-31) | https://github.com/huggingface/candle (Hugging Face) | ML framework (not whisper.cpp/llama.cpp binding) | Different backend; would not "wrap whisper.cpp + llama.cpp". | SKIP for this slot |
| HuggingFace `ratchet` https://github.com/huggingface/ratchet (MIT, 772★, pushed 2026-09-24) | no matching crates.io crate (crates.io `ratchet` is unrelated double-ratchet crypto) | WebGPU inference lib | Not a whisper.cpp/llama.cpp binding; not on crates.io under same name. | SKIP |

Confidence: high for versions/dates/stars/licenses fetched from crates.io/GitHub APIs (MEASURED 2026-12-07); maturity is a reasoned judgement (THEORETICAL/qualitative).

## Compatibility note (MEASURED context + judgement)

Project ships LGPL FFmpeg and is Apache/MIT (per task). MIT/Apache-2.0/Unlicense/CC0 reuse is clean. GPL-3.0 (millet) and LGPL-3.0 (`keyword_extraction`) are copy-in hostile for an Apache/MIT codebase (copyleft obligations) — SKIP for code reuse. (Judgement; confidence: high.)
