# VENATOR — Handoff to bb

This directory is the complete, self-contained handoff from T3 Code/OpenCode to
bb. It was produced additively: no existing file, commit, branch, session or
model was modified.

## Read in this order

1. `VENATOR_PROJECT_CONTEXT_INDEX.md` — the map.
2. `VENATOR_T3_CHECKPOINT.md` — exact state at migration.
3. `VENATOR_PENDING_WORK_TRANSFER.md` — resume the code here.
4. `VENATOR_BB_MIGRATION_REPORT.md` — what changed and what is still owed.

## The nine required records

| # | Record | File |
|---|---|---|
| 1 | Migration report | `VENATOR_BB_MIGRATION_REPORT.md` |
| 2 | Agent identity map | `VENATOR_FIVE_AGENT_IDENTITY_MAP.md` |
| 3 | OpenCode compatibility | `VENATOR_OPENCODE_COMPATIBILITY_REPORT.md` |
| 4 | bb team configuration | `VENATOR_BB_TEAM_CONFIG.md` |
| 5 | Project context index | `VENATOR_PROJECT_CONTEXT_INDEX.md` |
| 6 | T3 checkpoint | `VENATOR_T3_CHECKPOINT.md` |
| 7 | Migration validation | `VENATOR_MIGRATION_VALIDATION.md` |
| 8 | Pending work transfer | `VENATOR_PENDING_WORK_TRANSFER.md` |
| 9 | Rollback plan | `VENATOR_ROLLBACK_PLAN.md` |

## Supporting material

- `prompts/` — one prompt per seat (`coordinator`, `agent-a`…`agent-d`,
  `auditor`) plus the read-only validation prompt.
- `spawn-team.ps1` — spawns the seats; **dry run by default**, `-Apply` to act.
- `checkpoint/` — raw Git snapshots and a byte-exact zip of the untracked work.
- `validation/` — the spawn JSON, thread output and result of the live test.

## Status

bb `0.51.0` is installed and validated (`thr_sdpyctn5a4` → `VALIDATION: PASS`).
The workspace rules are installed at `.bb/AGENTS.md`. T3 Code and OpenCode are
still running as the fallback. Nothing is committed; the switch to bb as primary
awaits the owner's explicit approval.
