# VENATOR — T3 / OpenCode Checkpoint

> **Historical snapshot (2026-12-07, before the bb validation thread).** Git
> state, processes and the failed download jobs are unchanged. The note-engine
> work described here as "not compiled" has since been integrated and tested —
> see `VENATOR_PENDING_WORK_TRANSFER.md` and `VENATOR_ENGINEERING_PROGRESS.md` §8.

Recorded: **2026-12-07**, before any bb thread was created.
Method: direct `git`, process, filesystem and SQLite inspection. Nothing was
committed, stashed, reset, deleted or pushed to produce this checkpoint.

---

## 1. Repository state

| Item | Value |
|---|---|
| Path | `E:\venator` |
| Branch | `master` |
| HEAD | `68bbdcb4ca6aae94b45246013cd1ec1c1fbeef83` |
| Short HEAD | `68bbdcb` — "Audit whether the note stage needs an LLM, and which small model fits 4 GB" |
| Remote | `origin` → `https://github.com/tarekmhmd/venator.git` |
| Tracking | `master` is level with `origin/master` |
| Worktrees | only `E:/venator` (no extra worktrees) |
| Stashes | none |
| Local branches | `master` only |

### Uncommitted work (preserved, not committed)

```
?? crates/venator-notes/
?? scripts/fetch-candidates.ps1
```

`crates/venator-notes/` is a new, complete crate written this session for the
owner-approved deterministic note engine. It has **not been added to the
workspace members and has never been compiled** — that is the exact resume
point.

A byte copy of both untracked items is stored at
`handoff/bb/checkpoint/untracked-work-2026-12-07.zip` (15,983 bytes) so the
work survives even if the working tree is disturbed.

Raw snapshots also saved:

- `handoff/bb/checkpoint/git-branch.txt`
- `handoff/bb/checkpoint/git-head.txt`
- `handoff/bb/checkpoint/git-status.txt`
- `handoff/bb/checkpoint/git-log.txt`
- `handoff/bb/checkpoint/git-worktrees.txt`

---

## 2. Running processes at checkpoint time

| Process | PID | Listener |
|---|---|---|
| `bb` (server) | 9336 | `127.0.0.1:38886` |
| `bb` (broker/host) | 11044 | `127.0.0.1:38887`, `127.0.0.1:49176` |
| T3 Code (Beta) | 5528 | `127.0.0.1:3773` |
| `opencode-cli` | 5500 | `127.0.0.1:28894` |
| `opencode` | 8352 | `127.0.0.1:55555` |

T3 and OpenCode were **not** stopped and must stay installed as the fallback
environment.

---

## 3. Background operations — failed, must be re-run deliberately

Two shell jobs from the previous turn ended with `Shell.NotFoundError` when the
T3 shell backend was torn down:

| Job id | Purpose | Outcome |
|---|---|---|
| `sh_24e2c692f001GcTW1d9OpwbMwx` | `scripts/fetch-candidates.ps1` (Qwen3.5 0.8B + 2B) | **failed / not completed** |
| `sh_24ded3c1f001CFx1sjJy6MP8KQ` | SHA256 of the owner's 3 GB Qwen3.5-4B | **failed / no hash produced** |

### Exact model-cache state after the failure

Directory: `G:\My Drive\VENATOR\07_MODEL_CACHE`

| File | Bytes | State |
|---|---|---|
| `ggml-large-v3-turbo-q5_0.bin` | 574,041,195 | **complete, SHA256 verified earlier** |
| `qwen2.5-1.5b-instruct-q4_0.gguf` | 1,066,227,232 | **complete, SHA256 verified earlier** |
| `Qwen3.5-2B-Q4_K_M.gguf` | **230,105,088** | **PARTIAL — expected 1,280,835,840. Do not load or ship.** |
| `Qwen3.5-0.8B-Q4_K_M.gguf` | absent | never downloaded |

The partial file is resumable (`curl -C -`) but must be treated as absent until
its size and SHA256 match
`aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223`.

The owner's 4B hash is still **unverified**; only its size (3,013,027,808 B) was
confirmed in an earlier turn.

---

## 4. Agent checkpoints

All five child threads are **idle**; none is mid-write. A, C, D and the auditor
completed; B was deliberately interrupted after its direct-HF replacement was
chosen. Their model, role and final output are recorded in
`VENATOR_FIVE_AGENT_IDENTITY_MAP.md`. Final report artefacts:

| Agent | Artefact | State |
|---|---|---|
| A — requirements | `.team/work/audit/A-requirements.md` | complete |
| B — model catalogue | **no file** | interrupted on purpose; direct HF API verification replaced it |
| C — runtime/VRAM | `.team/work/audit/C-runtime.md` | complete |
| D — reuse survey | `.team/work/audit/D-reuse.md` | complete |
| E — independent audit | `.team/work/audit/E-audit.md` | complete, verdict "safe to approve" |

Earlier research artefacts under `.team/research/`, `.team/work/agent1..5/`
remain untouched.

---

## 5. Coordinator checkpoint (DeepSeek Flash)

| Field | Value |
|---|---|
| Model | `opencode/deepseek-v4.1-flash-free` |
| Provider | `opencode` (T3), now reachable in bb as `acp-opencode` |
| Last completed step | Committed and pushed the AI-engine audit as `68bbdcb`; wrote all four audit documents; recorded the owner's choice: deterministic first, then bake-off |
| Current operation | Built the `venator-notes` crate (7 modules + tests) — **not yet wired or compiled** |
| Next pending step | Add `crates/venator-notes` to workspace members; add `LlmConfig::enabled`; add `Transcript::prompt_view()`; route `pipeline::run` to deterministic notes when the LLM is disabled; run fmt/clippy/test/build |
| Open blocker | `libclang` missing — only blocks the optional `llama-cpp-2` path, not the deterministic engine |
| Do-not-touch | The 4 forks/branches, the two verified models, `origin/master` |

---

## 6. What was deliberately not done

- No commit, push, merge, rebase, reset, clean, stash.
- No branch or worktree creation or deletion.
- No model downloaded or deleted; the partial file was left in place.
- No T3 session killed; no bb thread created before this checkpoint.
- No global install, no provider change, no paid model introduced.
