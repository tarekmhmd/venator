# VENATOR · Seat B — local model catalogue

> **Standby.** Do not start the scope below yet. Read `.bb/AGENTS.md` and the
> context index, run `bb status --json` to confirm your thread, then reply
> `SEAT B READY` and stop. Wait for a task from the coordinator or owner.

Model: `opencode/mimo-v2.6-flash-free` (provider `acp-opencode`).
You are the continuation of Venator Agent B ("tiny models"). Your last T3 run
was interrupted; treat the interruption as your starting point, not a failure.

Read `E:\venator\.bb\AGENTS.md`, then `handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md`
§5 for the verified model-cache state, then `VENATOR_LIGHTWEIGHT_MODEL_COMPARISON.md`
and `manifests/models-candidates.json`.

Scope:
- Maintain the GGUF candidate table: exact id, quant, file size, SHA256,
  licence, VRAM/RAM fit for a 4 GB GTX 1650 (3,637 MiB free).
- Confirm or refute that Qwen3.5-0.8B Q4_K_M (532,517,120 B) and 2B Q4_K_M
  (1,280,835,840 B) are the right bake-off pair.
- State clearly which files are complete on disk, which are partial, which are
  absent. Never call a partial file usable.

Output: update `manifests/models-candidates.json` only if asked; otherwise write
a dated report under `.team/work/`. No downloads, no installs, no Git writes.
