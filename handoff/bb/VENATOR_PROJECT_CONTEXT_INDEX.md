# VENATOR — Project Context Index

Read this first. It is the map of what exists, what is true, and what to read
next. Paths are relative to `E:\venator` unless absolute.

---

## 1. Start here (5 minutes)

| Order | File | Why |
|---|---|---|
| 1 | `.bb/AGENTS.md` | binding rules for every bb thread in this workspace |
| 2 | `handoff/bb/VENATOR_T3_CHECKPOINT.md` | exact Git/process state at migration |
| 3 | `handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md` | the code resume point, step by step |
| 4 | `VENATOR_ENGINEERING_PROGRESS.md` | running history of what shipped |
| 5 | `VENATOR_EXTENSION_MODEL_DECISION.md` | the four approvals the owner still owes |

## 2. Migration records (this directory)

| File | Content |
|---|---|
| `VENATOR_BB_MIGRATION_REPORT.md` | what was migrated, what was not, and how it was checked |
| `VENATOR_FIVE_AGENT_IDENTITY_MAP.md` | exact seat → model mapping, verified from T3 SQLite |
| `VENATOR_OPENCODE_COMPATIBILITY_REPORT.md` | `acp-opencode` capability gaps and the default-model trap |
| `VENATOR_BB_TEAM_CONFIG.md` | the five seats, hard flags, spawn commands |
| `VENATOR_T3_CHECKPOINT.md` | branch, HEAD, processes, failed jobs, per-agent state |
| `VENATOR_MIGRATION_VALIDATION.md` | the harmless test task and its real result |
| `VENATOR_PENDING_WORK_TRANSFER.md` | deterministic engine integration, code-level |
| `VENATOR_ROLLBACK_PLAN.md` | how to return to T3/OpenCode with nothing lost |
| `spawn-team.ps1` | seat spawner, dry-run by default |
| `prompts/` | one prompt file per seat + validation |
| `checkpoint/` | raw git snapshots + zip of untracked work |
| `validation/` | spawn output and validation evidence |

## 3. Product & engineering documents (root)

| Topic | File |
|---|---|
| Architecture plan | `VENATOR_ARCHITECTURE_IMPLEMENTATION_PLAN.md` |
| Progress log | `VENATOR_ENGINEERING_PROGRESS.md` |
| Dependency matrix | `VENATOR_DEPENDENCY_COMPATIBILITY_MATRIX.md` |
| Licences | `VENATOR_LICENSE_AND_ATTRIBUTION_AUDIT.md` |
| AI requirements | `VENATOR_EXTENSION_AI_REQUIREMENTS.md` |
| AI roadmap | `VENATOR_EXTENSION_AI_ROADMAP.md` |
| Model decision + approvals | `VENATOR_EXTENSION_MODEL_DECISION.md` |
| Lightweight model comparison | `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md` |
| Model acquisition plan | `VENATOR_MODEL_ACQUISITION_PLAN.md` |
| Drive storage manifest | `VENATOR_DRIVE_STORAGE_MANIFEST.md` |
| Agent capability matrix | `VENATOR_AGENT_CAPABILITY_MATRIX.md` |
| Agent configuration report | `VENATOR_AGENT_CONFIGURATION_REPORT.md` |
| Free agent team (proof) | `VENATOR_FREE_AGENT_TEAM.md` |
| Research results | `VENATOR_AGENT_RESEARCH_RESULTS.md` |
| GitHub acquisition / forks | `VENATOR_GITHUB_ACQUISITION_MANIFEST.md`, `VENATOR_GITHUB_FORK_STRATEGY.md` |
| OSS contribution roadmap | `VENATOR_OPEN_SOURCE_CONTRIBUTION_ROADMAP.md` |

## 4. Research artefacts (preserved, unchanged)

- `.team/research/` — three specialist reports + two cross-reviews.
- `.team/work/audit/` — A, C, D, E audit files (B was interrupted by design).
- `.team/work/agent1..5/` — the earlier five-specialist round.
- `.team/work/agent3/workspace/` — a 64-file Rust/Tauri scaffold prototype.
- `.team/probe-*.md` — live model probe notes.

None of these were modified or deleted during migration.

## 5. Code map

| Crate / path | Role |
|---|---|
| `crates/venator-core` | domain types, config, errors |
| `crates/venator-media` | audio/video ingest, SRT/VTT |
| `crates/venator-asr` | whisper.cpp integration |
| `crates/venator-llm` | optional model backend |
| `crates/venator-store` | SQLite + FTS5 |
| `crates/venator-models` | model manifest/verification |
| `crates/venator-notes` | deterministic notes (integrated, tested 2026-12-07) |
| `src-tauri` | Tauri app shell, commands, pipeline |
| `manifests/` | model + dependency manifests |
| `scripts/` | download/fetch helpers |

## 6. Ground truth to trust over any summary

- Git: run `git -C E:\venator status --short` and `git log --oneline -5`.
- Model catalog: `bb provider models acp-opencode --project proj_up3h5r5t39 --json`.
- Seats: T3 `statev2.sqlite` → `orchestration_v2_projection_subagents`.
- Model files: list `G:\My Drive\VENATOR\07_MODEL_CACHE` and compare byte sizes.

## 7. Current state in one line

Deterministic note engine is **integrated and green**: 131/131 workspace tests,
clippy and fmt clean, release binary built. It is not committed — the owner must
approve the commit. Next product step is the blind bake-off harness.
