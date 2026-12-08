# VENATOR — bb Team Configuration

bb has no "team object". A team here is: **shared rules + five threads with
pinned models**. This file is the authoritative definition of those five seats.

---

## 1. Shared rules — already installed

`E:\venator\.bb\AGENTS.md` is read by bb and appended to every thread's system
prompt in this workspace. It carries the non-negotiables (free models only,
explicit model, no destructive Git, secrets off-limits, approval list). Do not
duplicate those rules per seat; reference them.

---

## 2. The five seats

Provider for all five: **`acp-opencode`**. Models are exact catalog IDs.

| Seat | Title | Model | Reasoning | Purpose |
|---|---|---|---|---|
| Coordinator | `VENATOR - Coordinator` | `opencode/deepseek-v4.1-flash-free` | `high` (supported) | orchestration, integration, final review |
| A | `VENATOR - A - requirements` | `opencode/nemotron-3.5-lightning-free` | none | requirements, OSS research, spec gaps |
| B | `VENATOR - B - models` | `opencode/mimo-v2.6-flash-free` | none | local model catalogue, quant/VRAM fit |
| C | `VENATOR - C - runtime` | `opencode/flint-40b-free` | none | Rust/Tauri runtime, architecture, VRAM |
| D | `VENATOR - D - reuse` | `opencode/iceman-free` | none | dependency reuse, licensing, QA |
| Auditor | `VENATOR - E - audit` | `opencode/nemotron-3.5-super-vl-free` | none | independent adversarial review |

The auditor is on call, not a standing worker. Seat mappings come from the T3
subagent records, not from guesswork (`VENATOR_FIVE_AGENT_IDENTITY_MAP.md`).

### Hard flags

- `--provider acp-opencode` — never let the default provider win.
- `--model <exact-id>` — **mandatory**; the catalog default is
  `opencode-go/subq-savant-1.4-free`, which is not a Venator seat.
- `--permission-mode accept-edits` — `auto` is not offered by this provider;
  `full` is reserved for the owner's explicit request.
- No `--plan` (provider has no plan action).
- `--environment "E:\venator"` for the real working tree. Do **not** use a
  fresh worktree while `crates/venator-notes/` is untracked.

---

## 3. Spawn commands

Copy as-is. Each thread is parented to the coordinator so results surface there.

> **Execution policy:** this machine blocks plain `.ps1` execution. Run the
> helper as
> `powershell -NoProfile -ExecutionPolicy Bypass -File E:\venator\handoff\bb\spawn-team.ps1`
> (add `-Apply`, and optionally `-WithAuditor`). Do not change the machine-wide
> policy.

```powershell
$bb = "C:\Users\tarek\.bb\bin\bb.cmd"
$P  = "proj_up3h5r5t39"
$ENV = "E:\venator"

# 1. Coordinator (top-level)
& $bb thread spawn --project $P --environment $ENV `
  --provider acp-opencode --model "opencode/deepseek-v4.1-flash-free" `
  --reasoning-level high --permission-mode accept-edits `
  --title "VENATOR - Coordinator" `
  --prompt-file "E:\venator\handoff\bb\prompts\coordinator.md" --json

# 2..5. Specialists (run after the coordinator exists; pass its thread id)
$COORD = "thr_xxxxxxxxxxx"
foreach ($seat in @(
  @{ t="A - requirements"; m="opencode/nemotron-3.5-lightning-free"; f="agent-a.md" },
  @{ t="B - models";       m="opencode/mimo-v2.6-flash-free";           f="agent-b.md" },
  @{ t="C - runtime";      m="opencode/flint-40b-free";                 f="agent-c.md" },
  @{ t="D - reuse";        m="opencode/iceman-free";                    f="agent-d.md" }
)) {
  & $bb thread spawn --project $P --environment $ENV `
    --provider acp-opencode --model $seat.m --permission-mode accept-edits `
    --parent-thread $COORD --parent-notifications auto `
    --title ("VENATOR - " + $seat.t) `
    --prompt-file ("E:\venator\handoff\bb\prompts\" + $seat.f) --json
}

# Auditor, on demand only
& $bb thread spawn --project $P --environment $ENV `
  --provider acp-opencode --model "opencode/nemotron-3.5-super-vl-free" `
  --permission-mode accept-edits --parent-thread $COORD `
  --title "VENATOR - E - audit" `
  --prompt-file "E:\venator\handoff\bb\prompts\auditor.md" --json
```

Prompt files already exist in `handoff/bb/prompts/`. `spawn-team.ps1` in the
same directory wraps the above; it is **not** run automatically.

---

## 4. Working pattern that replaces `delegate_task`

1. Coordinator spawns a child with `--parent-self` and an explicit model.
2. Child does the task and ends its turn; bb notifies the parent
   (`--parent-notifications auto`).
3. Coordinator reads the child's output:
   `bb thread output <child-id> --json`.
4. If a child must report mid-task, its prompt tells it to run
   `bb thread tell <parent-id> "<summary>"`.
5. No child spawns further children unless its brief says so.

`bb thread wait <id> --timeout 10m` is the only sanctioned wait; do not poll.

---

## 5. Verification after spawn

```powershell
& $bb thread list --project proj_up3h5r5t39 --json
& $bb thread show <id> --json          # check providerId, model, status
```

A thread whose `providerId` is not `acp-opencode` or whose model differs from
the table above is **not the seat**. Report it; do not silently accept it.

---

## 6. What is deliberately not configured

- No global `defaultProviderId` change (it is `null` today).
- No `providerOrder` change (empty today).
- No paid/`opencode-go` model anywhere.
- No automation/schedule that spends tokens unattended.
- No `.bb/` git commit — the file is left untracked for the owner to approve.

