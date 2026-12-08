# VENATOR — bb Migration Report

Date: **2026-12-07**
From: T3 Code (Beta) + OpenCode CLI `2.4.3`, ephemeral delegated agents
To: **bb `0.51.0`** + `acp-opencode` provider, project `proj_up3h5r5t39`
Method: additive only — nothing replaced, stopped, committed or deleted.

---

## 1. Outcome

**bb is installed, wired to the exact Venator models, pointed at the real
repository, and validated with a live thread. It is ready to become the primary
environment.** The final switch is left to the owner because replacing OpenCode
is on the approval list (`VENATOR_EXTENSION_MODEL_DECISION.md`).

T3 Code and OpenCode remain running and intact as the fallback. No agent was
replaced, no model was changed, no work was lost.

| Question | Answer |
|---|---|
| Is bb installed and healthy? | Yes — v0.51.0, server `127.0.0.1:38886`, `provider list` all `available: true` |
| Does bb see the Venator repo? | Yes — `proj_up3h5r5t39`, source `E:\venator`, remote `github.com/tarekmhmd/venator` |
| Are the exact free models reachable? | Yes — all 5 seats + auditor present in the 44-model catalog |
| Was the team migrated? | Seats recreated as thread definitions with exact models; no persistent roster ever existed to "import" |
| Was anything validated? | Yes — thread `thr_sdpyctn5a4` returned `VALIDATION: PASS` |
| Was any user work damaged? | No — `git diff --stat` empty; only new untracked artefacts |

---

## 2. What was discovered (and corrected the plan)

1. **No persistent five-agent roster exists** in either environment.
   `~/.config/opencode/` holds only `service.json`. Agents were ephemeral
   `delegate_task` children recorded in T3's `statev2.sqlite`. The migration
   therefore recreates seats as bb threads; it does not import an agent object.
   The exact prior models were recovered from the T3 subagent projection, not
   guessed: A `nemotron-3.5-lightning-free`, B `mimo-v2.6-flash-free`,
   C `flint-40b-free`, D `iceman-free`, E `nemotron-3.5-super-vl-free`.
2. **bb's catalog default is the wrong model.** `acp-opencode` marks
   `opencode-go/subq-savant-1.4-free` as `isDefault`. That is the
   `opencode-go` namespace and not a Venator seat. Nothing in bb currently
   prevents a model-less spawn from silently using it. Every command must pass
   `--model` explicitly. This is the single highest-risk finding.
3. **The provider is a model bridge, not a harness clone.** `acp-opencode`
   offers no `--plan`, no `auto` permission, no session rewind and no thread
   rename; the T3 MCP tool surface (`t3-code-*`) does not exist inside a bb
   thread. Documented with mitigations in the compatibility report.
4. **`--environment E:\venator` attaches the real checkout**, not an isolated
   copy. A managed worktree would be a clean Git checkout and would **not**
   contain the untracked `crates/venator-notes/`. Parallel seats must not be
   put in fresh worktrees until that work is committed.

---

## 3. What was created

All under `E:\venator`:

| Path | Purpose |
|---|---|
| `.bb/AGENTS.md` | shared rules bb injects into every thread |
| `handoff/bb/VENATOR_BB_MIGRATION_REPORT.md` | this report |
| `handoff/bb/VENATOR_FIVE_AGENT_IDENTITY_MAP.md` | seat → model map + full roster history |
| `handoff/bb/VENATOR_OPENCODE_COMPATIBILITY_REPORT.md` | capability gaps, verified catalog |
| `handoff/bb/VENATOR_BB_TEAM_CONFIG.md` | five seats, hard flags, spawn commands |
| `handoff/bb/VENATOR_PROJECT_CONTEXT_INDEX.md` | map of all docs and ground truth |
| `handoff/bb/VENATOR_T3_CHECKPOINT.md` | branch/HEAD/processes/failed jobs/agent state |
| `handoff/bb/VENATOR_MIGRATION_VALIDATION.md` | the test and its real result |
| `handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md` | code-level resume instructions |
| `handoff/bb/VENATOR_ROLLBACK_PLAN.md` | additive rollback, verified |
| `handoff/bb/spawn-team.ps1` | seat spawner, dry-run by default |
| `handoff/bb/prompts/*.md` | coordinator, A–D, auditor, validation prompts |
| `handoff/bb/checkpoint/*` | git snapshots + zip of untracked work |
| `handoff/bb/validation/*` | spawn JSON, output JSON, result text |

No existing file was modified. Git is unchanged at `68bbdcb` on `master`.

---

## 4. Validation evidence

Thread `thr_sdpyctn5a4`, `opencode/deepseek-v4.1-flash-free`, provider
`acp-opencode`, environment `env_9w7jp4sqek`:

- Reported branch `master`, HEAD `68bbdcb4ca6aae94b45246013cd1ec1c1fbeef83`.
- Reported C → `opencode/flint-40b-free`, D → `opencode/iceman-free`.
- Reported all six checkpoint files with correct byte sizes.
- Reported working directory `E:\venator`.
- Ended with `VALIDATION: PASS`; `git diff --stat` stayed empty.

Details and the "what this does not prove" list:
`VENATOR_MIGRATION_VALIDATION.md`.

---

## 5. Current work state (carried, not changed)

- Git: `master` at `68bbdcb`, level with `origin/master`.
- Modified (not committed): workspace `Cargo.toml`/`Cargo.lock`,
  `venator-core` config + domain, `venator-media` (fmt only), `src-tauri`
  manifest/commands/pipeline, `BUILD_NOTES.md`.
- Untracked: `crates/venator-notes/`, `scripts/fetch-candidates.ps1`,
  `.bb/`, `handoff/`.
- The deterministic engine is **integrated and green**: 36 crate tests,
  131/131 workspace tests, clippy/fmt clean, release binary 12,107,264 bytes.
- Verified model files: whisper `574,041,195 B`, Qwen2.5-1.5B `1,066,227,232 B`.
- `Qwen3.5-2B-Q4_K_M.gguf` is a **230,105,088 B partial** (expected
  1,280,835,840) — unusable. Qwen3.5-0.8B absent. Qwen3.5-4B SHA256 unverified.
- Two prior background jobs died with `Shell.NotFoundError`; recorded so they
  are not mistaken for completed downloads.

The precise resume instructions are in `VENATOR_PENDING_WORK_TRANSFER.md`.

---

## 6. Residual risks

| Risk | Severity | Mitigation |
|---|---|---|
| Model-less spawn inherits `opencode-go/subq-savant-1.4-free` | high | always `--model`; stated in `.bb/AGENTS.md` and team config |
| Seats A–D not individually smoke-tested | medium | validation covered the shared path; spawn each seat once and record `thread show` |
| Child → parent result round-trip untested | medium | first delegation should use `--parent-notifications auto` and verify `bb thread output` |
| T3 MCP tool parity lost | medium | bb CLI/plugins replace them; documented, not hidden |
| Untracked engine invisible in a managed worktree | high for parallel work | use the real checkout, or commit before worktrees |
| `auto` permission / `--plan` rejected | low | use `accept-edits`; ask for a plan in the prompt |

None is a blocker to using bb for sequential work today.

---

## 7. Owner decisions still owed

1. **Approve switching primary work to bb** (T3 stays as fallback).
2. **Approve `git add` + commit of the migration artefacts and
   `crates/venator-notes/`** — nothing is committed yet.
3. Model/engine approvals A1–A4 remain as written in
   `VENATOR_EXTENSION_MODEL_DECISION.md`: `libclang` install, CUDA, candidate
   downloads, 4B hashing.
4. Optional: approve deleting the validation thread after review.

Until (1), the correct description is: **bb is validated and ready; OpenCode is
still the incumbent.**

---

## 8. Recommended next actions

1. Spawn the coordinator and four seats with `spawn-team.ps1 -Apply` after
   reviewing the dry run.
2. Start the blind bake-off harness (the deterministic engine already builds
   and passes tests).
3. Commit only after the owner approves.
