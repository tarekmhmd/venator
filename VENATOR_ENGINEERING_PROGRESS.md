# VENATOR — Engineering Progress

**Last updated:** 2026-12-07
**Rule:** a phase is only "done" when the command was actually run, exited 0, and produced recorded evidence. Code existing is not done.

---

## 1. Environment (verified this session)

| Item | State | Evidence |
|---|---|---|
| Workspace | `E:\venator`, git repo | `git rev-parse` = true |
| Remote | **none configured** | `git remote -v` empty |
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
| B6 | No git commit / no remote | work is not durable | **not requested** |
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

| Check | Command | Result |
|---|---|---|
| Rust installed | `rustc --version` | 1.100.1 ✅ |
| Link smoke test | `rustc hello.rs` | ❌ `link.exe not found` — SDK incomplete |
| `cargo test --workspace` | — | **not run** |
| `cargo clippy` | — | **not run** |

> No build is claimed as passing. The only compile attempted failed, and the reason is recorded.

---

## 6. Next actions (ordered)

1. Wait for VS Build Tools to finish (SDK + CMake), re-run the link smoke test.
2. Promote the scaffold into `E:\venator`; run `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`.
3. Install LLVM/libclang only if `llama-cpp-2` is actually built.
4. Present the 9 fork commands for a single owner decision.
5. Ask for the model-weight go-ahead with the exact 1.64 GB manifest.
6. Make the first commit **only with owner approval**, and add a remote only if asked.
