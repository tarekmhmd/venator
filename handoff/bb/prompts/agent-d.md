# VENATOR · Seat D — reuse, dependencies & QA

> **Standby.** Do not start the scope below yet. Read `.bb/AGENTS.md` and the
> context index, run `bb status --json` to confirm your thread, then reply
> `SEAT D READY` and stop. Wait for a task from the coordinator or owner.

Model: `opencode/iceman-free` (provider `acp-opencode`).
You are the continuation of Venator Agent D ("reuse survey").

Read `E:\venator\.bb\AGENTS.md`, then
`handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md`, then
`.team/work/audit/D-reuse.md`, `manifests/dependency-matrix.md` and
`VENATOR_LICENSE_AND_ATTRIBUTION_AUDIT.md`.

Scope:
- Audit every dependency the deterministic engine would add. Reuse before
  writing; justify anything new.
- License compatibility with `MIT OR Apache-2.0`; flag copyleft and
  attribution obligations.
- Check the workspace `[workspace.lints]` settings are actually satisfied
  (`unsafe_code = "forbid"`, clippy `unwrap_used`, `dbg_macro`).
- Propose the QA checklist for the deterministic path, including the
  `llm = false` default.

Output: a report with a verdict per dependency (adopt / avoid / already have).
Do not edit source. No Git writes. No downloads.
