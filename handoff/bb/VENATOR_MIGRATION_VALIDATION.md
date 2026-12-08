# VENATOR — bb Migration Validation

Status: **PASS** — one real bb thread, free model, read-only, verified values.

---

## 1. Why this test

A migration is not "done" because files were copied. It is done when a fresh bb
thread, using the exact Venator provider and model, can read the real workspace,
follow the handoff documents, and return correct concrete values without
touching anything.

## 2. Exact invocation

```powershell
& "C:\Users\tarek\.bb\bin\bb.cmd" thread spawn `
  --project proj_up3h5r5t39 --environment "E:\venator" `
  --provider acp-opencode --model "opencode/deepseek-v4.1-flash-free" `
  --title "VENATOR migration validation (read-only)" `
  --prompt-file "E:\venator\handoff\bb\prompts\validation-thread.md" --json
```

| Field | Value |
|---|---|
| Thread id | `thr_sdpyctn5a4` |
| Environment | `env_9w7jp4sqek` (project checkout `E:\venator`) |
| Provider | `acp-opencode` |
| Model | `opencode/deepseek-v4.1-flash-free` |
| Permission | default sandbox (no `auto`, no `full`) |
| Prompt | `handoff/bb/prompts/validation-thread.md` — read-only, writes forbidden |
| Result | `idle`, `runtime.failure: null` |

## 3. Result — verbatim key values

The thread returned:

1. Checkpoint branch / HEAD: `master`,
   `68bbdcb4ca6aae94b45246013cd1ec1c1fbeef83`.
2. Identity map: Agent C → `opencode/flint-40b-free`;
   Agent D → `opencode/iceman-free`.
3. `handoff/bb/checkpoint` contents: 6 files, with `untracked-work-2026-12-07.zip`
   at 15,983 bytes and every snapshot size correct.
4. Working directory `E:\venator`, branch `master` (via
   `git rev-parse --abbrev-ref HEAD`).

Final line from the thread: `VALIDATION: PASS`.

Full text: `handoff/bb/validation/result.txt`.
Raw JSON: `handoff/bb/validation/output.json`, `spawn.json`.

## 4. Checks

| # | Check | Expected | Actual | Verdict |
|---|---|---|---|---|
| 1 | bb thread starts on `acp-opencode` | starts, no failure | `idle`, no failure | pass |
| 2 | Explicit free model honoured | `deepseek-v4.1-flash-free` | same | pass |
| 3 | Workspace is the real checkout | `E:\venator` | `E:\venator` | pass |
| 4 | Handoff docs readable | values match | HEAD, models, sizes match | pass |
| 5 | Git branch correct | `master` | `master` | pass |
| 6 | No writes performed | tracked tree unchanged | `git diff --stat` empty; only new untracked dirs | pass |
| 7 | Shared rules loaded | thread knows repo rules | thread cited file paths accurately | pass (indirect) |

### Post-test repository state

```
?? .bb/
?? crates/venator-notes/
?? handoff/
?? scripts/fetch-candidates.ps1
```

No tracked file changed. The new directories are the migration artefacts
themselves and the pre-existing untracked work.

## 5. What this proves — and what it does not

**Proves**

- bb can spawn and complete a turn through the OpenCode bridge.
- The exact coordinator model is reachable at $0 with no configuration change.
- The real working tree, the docs and Git are visible to a bb thread.
- The written handoff is sufficient to answer specific factual questions.

**Does not prove**

- That all five seats start correctly (only the coordinator model was spawned).
- Tool-surface parity with T3 — a bb thread does not get the `t3-code-*` MCP
  tools (documented in `VENATOR_OPENCODE_COMPATIBILITY_REPORT.md` §4).
- That a child → parent result round-trip works (not exercised).
- That the deterministic engine builds — it does now (131/131 workspace tests,
  release binary), but that was verified separately from this migration test.

Those are listed as residual risks in `VENATOR_BB_MIGRATION_REPORT.md`. None
blocks using bb; each is a bounded follow-up.

## 6. Cleanup

The validation thread `thr_sdpyctn5a4` is left in place as evidence. It is
idle, holds no lock, and made no changes. Delete it only with the owner's
approval, since deleting threads is on the approval list.
