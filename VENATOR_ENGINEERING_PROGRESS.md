# VENATOR — Engineering Progress

**Last updated:** 2026-12-07
**Rule:** a phase is only "done" when the command was actually run, exited 0, and produced recorded evidence. Code existing is not done.

---

## 1. Environment (verified this session)

| Item | State | Evidence |
|---|---|---|
| Workspace | `E:\venator`, git repo | `git rev-parse` = true |
| Remote | **`origin` → https://github.com/tarekmhmd/venator** (public) | `git remote -v` |
| First commit | `955113a` — 95 files, 0.44 MB | `git log --oneline -1` |
| GitHub CLI | `tarekmhmd`, scopes `gist, read:org, repo, workflow` | `gh auth status` |
| GitHub Desktop | installed, signed in (v3.7.2) | app dir + running PIDs |
| Google Drive | `G:\My Drive` (106 GB free), `H:\My Drive` = second account | filesystem probe |
| GPU | GTX 1650, 4096 MiB, driver 621.24, sm_75 | `nvidia-smi` |
| OS RAM | 16 GB class | earlier probe |
| Rust | **1.100.1** stable-x86_64-pc-windows-msvc | `rustc --version` |
| cargo | 1.100.1 | `cargo --version` |
| MSVC cl/link/lib | **present** (14.44.35207), install still finalising | `Hostx64\x64\link.exe` |
| Windows SDK | **not yet present** — blocks linking | `Windows Kits\10\Lib` missing |
| CMake | not yet resolved | `vswhere -find cmake.exe` empty |
| Node.js | **26.14.0** portable, npm 11.21.3 | `node --version` |
| ffmpeg | downloading LGPL build (approved) | in progress |

**Critical finding:** `git remote -v` is empty and there is **no commit history** — `E:\venator` is an initialised repo with all work untracked. Nothing has been committed or pushed.

---

## 2. Blocker ledger

| # | Blocker | Impact | State |
|---|---|---|---|
| B1 | Windows SDK missing | cannot link any Rust binary | installing |
| B2 | CMake missing | whisper.cpp / llama.cpp builds will fail | pending VS workload |
| B3 | libclang missing | `llama-cpp-2` bindgen fails | not started |
| B4 | CUDA toolkit absent | GPU inference unavailable | **not requested** — CPU first |
| B5 | No model weights on disk | real ASR/LLM tests impossible | awaiting go-ahead |
| B6 | No git commit / no remote | work is not durable | **closed** — repo created, first commit pushed |
| B7 | Node MSI needed admin | resolved by portable zip | **closed** |
| B8 | Diarization model gated | speaker labels unavailable | excluded from v1 |

---

## 3. Deliverables

| Document | Status |
|---|---|
| `VENATOR_GITHUB_FORK_STRATEGY.md` | complete — **9 forks created & parent-verified** |
| `VENATOR_GITHUB_ACQUISITION_MANIFEST.md` | complete — fork SHAs recorded |
| `VENATOR_OPEN_SOURCE_CONTRIBUTION_ROADMAP.md` | complete |
| `VENATOR_LICENSE_AND_ATTRIBUTION_AUDIT.md` | complete — FFmpeg verified LGPLv3 |
| `VENATOR_DRIVE_STORAGE_MANIFEST.md` | complete — tree created & verified |
| `VENATOR_DEPENDENCY_COMPATIBILITY_MATRIX.md` | complete |
| `VENATOR_MODEL_ACQUISITION_PLAN.md` | complete — checksums verified against HF |
| `VENATOR_ARCHITECTURE_IMPLEMENTATION_PLAN.md` | complete |
| `VENATOR_EXTENSION_AI_REQUIREMENTS.md` | complete — evidence-derived, independently audited |
| `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` | complete — independently audited |
| `VENATOR_EXTENSION_MODEL_DECISION.md` | complete — **awaiting owner approval** |
| `VENATOR_EXTENSION_AI_ROADMAP.md` | complete — proposal, not started |
| `manifests/models-candidates.json` | complete — 2 candidates, 4 rejected, SHA256 verified |
| `VENATOR_ENGINEERING_PROGRESS.md` | this file |
| `manifests/models.json` | complete, 4 entries |
| `manifests/dependency-matrix.md` | complete (superseded by root doc) |
| `scripts/download-models.ps1` | complete, refuses without `-Confirm` |

**Verified model artifacts (HF API, `?blobs=true`):**

| Model | Bytes | SHA256 | License |
|---|---|---|---|
| `ggml-large-v3-turbo-q5_0.bin` | 574,041,195 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` | MIT |
| `qwen2.5-1.5b-instruct-q4_0.gguf` | 1,066,227,232 | `dcd819ff094852c38faba6873d8ff0c9d51eadb2844539e52042ae5d647bbfdb` | Apache-2.0 |

**FFmpeg (acquired & verified):**

| Field | Value |
|---|---|
| Archive | `ffmpeg-n9.1-latest-win64-lgpl-9.1.zip` · 178,511,039 B |
| Archive SHA256 | `32d68d75789f0a50e2cdde15d9339424db75903c1ea469604826f2cad68981b1` (matched) |
| `ffmpeg.exe` | 138,397,184 B · SHA256 `112cd0aff76c1e8a9fa1b5b350184817a990b4bc9d220dd064423df577518a77` |
| License | **LGPL-3.0-or-later** — `--enable-gpl` absent, `libx264`/`libx265` disabled |
| Receipt | `G:\My Drive\VENATOR\10_MANIFESTS\ffmpeg-receipt.json` |

---

## 3b. GitHub forks (created 2026-12-07)

Nine forks created under `tarekmhmd` and each parent verified via the API:
`whisper.cpp`, `llama-cpp-rs`, `earshot`, `anydoc`, `rusty_ffmpeg`, `tantivy`, `speakrs`, `pdfrs`, `fasrt`.
No commits, no pushes, no modifications. Upstream HEAD SHAs recorded in the acquisition manifest §5.

---

## 4. Code foundation

Agent 3 produced a workspace scaffold under `.team/work/agent3/workspace/`:

- `venator-core` — domain types, traits, errors, cancel token, progress, config, telemetry
- `venator-media` — ffmpeg sidecar adapter stub, VAD adapter, export
- `venator-asr` / `venator-llm` — adapter stubs + mocks
- `venator-store` — rusqlite + FTS5 with triggers and 11 tests
- `venator-models` — manifest, checksum, lifecycle registry, VRAM slot
- `src-tauri` — commands, job registry, pipeline, channel events
- `ui` — React + Vite stub

**Review findings so far:** trait surface is object-safe and adapter-neutral; FTS5 uses external-content tables with delete/update triggers (correct, and the tests cover update/delete propagation); SQL injection is avoided by quoting every FTS term. Workspace `unsafe_code = "forbid"` is compatible because native calls stay behind safe crate APIs.

**Not yet promoted** into `E:\venator` — waiting for agent completion and a compile.

---

## 5. Build evidence

Recorded only from commands that actually ran.

| Check | Command | Result |
|---|---|---|
| Rust installed | `rustc --version` | 1.100.1 ✅ |
| Link smoke test | `rustc hello.rs` | ✅ `venator-link-ok` (after Windows SDK 10.0.26100 landed) |
| Formatting | `cargo fmt --all --check` | ✅ exit 0 |
| Unit tests | `cargo test --no-fail-fast` | ✅ **80 passed, 0 failed** in 29.75 s |
| Workspace tests | `cargo test --workspace --no-fail-fast` | ✅ **92 passed, 0 failed** |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | ✅ **exit 0**, no warnings |
| App build | `cargo build -p venator-app` | ✅ `target\debug\venator.exe` (16.8 MB) |

**Test breakdown (all executed):**

| Crate | Tests | Result |
|---|---|---|
| `venator-asr` | 8 | ✅ |
| `venator-core` | 15 | ✅ |
| `venator-llm` | 7 | ✅ |
| `venator-media` | 21 (4 cover the real `earshot` adapter) | ✅ |
| `venator-models` | 18 | ✅ |
| `venator-store` | 15 (incl. real SQLite file + FTS5 triggers) | ✅ |
| `venator-app` (Tauri) | 8 (commands, job registry, pipeline) | ✅ |

**Phase 1 acceptance is met:** `cargo test --workspace` passes (92/92) and `cargo clippy --workspace --all-targets -- -D warnings` is clean.

**First real engine is now wired:** `EarshotVad` (`earshot = "=2.0.0"`, pinned) replaces the mock in `AppState`. It is pure Rust with weights compiled into the crate — no ONNX runtime, no runtime download. It enforces 16 kHz mono input and merges segments using the existing `VadConfig`. Still mock-backed: media decode, ASR, LLM.

One compiler warning (`unused import: SubscriberInitExt` in `telemetry.rs`) was fixed rather than silenced.

Clippy surfaced two genuine issues, both fixed in code (not `allow`-ed):
1. `venator-store/src/mock.rs` — `unnecessary_sort_by` → `sort_by_key(Reverse(..))`.
2. `src-tauri/src/pipeline.rs` — five unused trait imports (trait-object methods need no import).

A third issue surfaced only on the app build: Cargo emitted an output-filename collision for the PDB because the inferred bin name (`venator-app`) and lib name (`venator_app`) mapped to the same file on Windows. Fixed with an explicit `[[bin]] name = "venator"`, verified by rebuilding without the warning.

> `cargo test --workspace` (which additionally builds `src-tauri`) and `clippy` results are appended once those runs finish. Anything not run is left unmarked.

---

## 6. Next actions (ordered)

Done since this list was first written: Windows SDK landed, the scaffold was promoted,
`cargo fmt` / `cargo test --workspace` (92/92) / `cargo clippy -D warnings` / the app
build all pass, the repo exists and is pushed, 9 forks exist, FFmpeg is verified LGPLv3,
and both model files are downloaded and SHA256-verified.

Open, in order:

1. **Owner decision on the note engine** — deterministic-first vs Qwen3.5-2B
   (`VENATOR_EXTENSION_MODEL_DECISION.md` §10, approval items A1–A4).
2. LLVM/libclang install, only when `llama-cpp-2` is actually built (hard bindgen
   dependency).
3. CUDA toolkit, only for the GPU path.
4. `venator-notes` crate + `LlmConfig::enabled` (Phase 0 of the AI roadmap).

Everything else in this file is evidence, not a plan.

---

## 7. AI-engine audit (2026-12-07)

Four documents added and cross-checked; nothing was implemented, downloaded, or replaced
for this audit.

| Item | Result |
|---|---|
| Premise check | **no extension/plugin exists** in the repo; the AI surface is `notes_prompt()` at `src-tauri/src/pipeline.rs:114-122` |
| Agents | A (requirements), C (runtime/VRAM), D (reuse), E (independent audit) — all free models; B's catalogue task cancelled once direct HF-API verification covered it |
| Independent audit verdict | **no blocker or major findings; safe to approve** (`.team/work/audit/E-audit.md`) |
| Corrections applied | LongBench v2 is a *thinking-mode* row; `qwen35` support lives in the pinned llama.cpp commit `cd959bae` (fetched at build time, not in-crate); free-VRAM figures standardised to 3,637 MiB |
| KV arithmetic verified | hybrid Qwen3.5 (6 of 24 layers full attention) = **12 KiB/token**; 4B = 32 KiB/token → 3.5–3.6 GB, does not fit |
| Runtime feasibility | `llama-cpp-2` 0.1.161 pins a llama.cpp that ships `models/qwen35.cpp`; build needs **libclang**, which is missing |

Verified artifacts, exact bytes (HF tree API), hashes matched locally:

| Candidate | Bytes | SHA256 | Licence |
|---|---|---|---|
| `Qwen3.5-2B-Q4_K_M.gguf` (unsloth) | 1,280,835,840 | `aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223` | Apache-2.0 |
| `Qwen3.5-0.8B-Q4_K_M.gguf` (unsloth) | 532,517,120 | `bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517` | Apache-2.0 |
| `qwen2.5-1.5b-instruct-q4_0.gguf` (on disk) | 1,066,227,232 | `dcd819ff094852c38faba6873d8ff0c9d51eadb2844539e52042ae5d647bbfdb` | Apache-2.0 |
| `ggml-large-v3-turbo-q5_0.bin` (on disk) | 574,041,195 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` | MIT |

Neither candidate has been downloaded. Both hashes above are the ones a download would
have to match.

---

## 8. Deterministic note engine implemented (2026-12-07)

The owner's "deterministic first" choice is now in code, compiled and tested.

**What was added**

| File | Change |
|---|---|
| `crates/venator-notes/` | new crate: text, chunk, extractive, keyphrase, action_items, render (no model, no network) |
| `Cargo.toml` | crate added to `members`, `default-members` and `[workspace.dependencies]` |
| `crates/venator-core/src/config.rs` | `LlmConfig::enabled`, `#[serde(default)]`, default `false` |
| `crates/venator-core/src/domain.rs` | `Transcript::prompt_view()` keeps timestamps + speakers; `text()` unchanged |
| `src-tauri/src/pipeline.rs` | deterministic branch when `llm` is off; prompt now uses `prompt_view()` |
| `src-tauri/src/commands.rs` | `StartJobRequest.llm: Option<bool>`, absent means config default (off) |

**Evidence**

| Command | Result |
|---|---|
| `cargo test -p venator-notes` | 36 passed, 0 failed |
| `cargo test --workspace` | **131 passed, 0 failed** |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean, exit 0 |
| `cargo fmt --all -- --check` | clean, exit 0 |
| `cargo build --release -p venator-app` | `target/release/venator.exe`, 12,107,264 bytes |

**Three test expectations were corrected, not the code:** two chunk tests asserted
three 10-char sentences fit a 25-char budget (they do not; budget set to 30), and a
RAKE test used six non-stopwords as one phrase while expecting two results (input now
contains a stopword separator). One real bug was fixed: Thai combining marks were
split mid-word by `words()`; the tokeniser now keeps Unicode marks inside a word.

Two new pipeline tests prove the default path never calls the LLM and emits no
`Partial` tokens. The previous LLM path still works when `llm: true`.

Nothing was committed or pushed; the working tree change set is listed in
`handoff/bb/VENATOR_BB_MIGRATION_REPORT.md`.
