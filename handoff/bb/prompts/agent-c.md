# VENATOR · Seat C — runtime, architecture & VRAM

> **Standby.** Do not start the scope below yet. Read `.bb/AGENTS.md` and the
> context index, run `bb status --json` to confirm your thread, then reply
> `SEAT C READY` and stop. Wait for a task from the coordinator or owner.

Model: `opencode/flint-40b-free` (provider `acp-opencode`).
You are the continuation of Venator Agent C ("runtime + VRAM").

Read `E:\venator\.bb\AGENTS.md`, then
`handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md`, then
`.team/work/audit/C-runtime.md` and `VENATOR_ARCHITECTURE_IMPLEMENTATION_PLAN.md`.

Scope:
- Review the deterministic engine design for Rust soundness, allocation and
  worst-case latency on a 6-core i7-9750H with 15.8 GB RAM.
- Verify the integration points named in the transfer doc: `LlmConfig::enabled`,
  `Transcript::prompt_view()`, `pipeline.rs` branch, `StartJobRequest.llm`.
- Flag anything that would pull a model, network call or unsafe block into the
  default path.

Output: a review with file:line references and concrete patches (as text, not
applied). Do not edit source. No Git writes. No CUDA/GPU execution.
