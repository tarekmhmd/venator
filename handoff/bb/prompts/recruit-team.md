Recruit the Venator team in bb. Do not write product code.

You may paste this whole message into the bb coordinator thread, or send it as
the first message of a new bb thread in project `proj_up3h5r5t39`.

## Goal

Create or verify exactly these five seats, each with its pinned free model.
No substitutions, no paid models, no provider changes.

| Seat | Title | Model |
|---|---|---|
| Coordinator | VENATOR - Coordinator | opencode/deepseek-v4.1-flash-free |
| A | VENATOR - A - requirements | opencode/nemotron-3.5-lightning-free |
| B | VENATOR - B - models | opencode/mimo-v2.6-flash-free |
| C | VENATOR - C - runtime | opencode/flint-40b-free |
| D | VENATOR - D - reuse | opencode/iceman-free |
| E (on call) | VENATOR - E - audit | opencode/nemotron-3.5-super-vl-free |

## 1. Read before acting

1. `E:\venator\.bb\AGENTS.md`
2. `E:\venator\handoff\bb\VENATOR_BB_TEAM_CONFIG.md`
3. `E:\venator\handoff\bb\VENATOR_FIVE_AGENT_IDENTITY_MAP.md`

## 2. Check for existing seats first

Run:

    & "C:\Users\tarek\.bb\bin\bb.cmd" thread list --project proj_up3h5r5t39 --json

If a thread whose title matches a seat already exists, do **not** spawn a
duplicate. Report that thread's id, provider and model, and move on.

## 3. Spawn

All seats use provider `acp-opencode`, environment `E:\venator`, permission
`accept-edits`. Always pass `--model`; bb's catalog default is
`opencode-go/subq-savant-1.4-free`, which is not a Venator seat.

Coordinator first (top-level):

    & "C:\Users\tarek\.bb\bin\bb.cmd" thread spawn `
      --project proj_up3h5r5t39 --environment "E:\venator" `
      --provider acp-opencode --model "opencode/deepseek-v4.1-flash-free" `
      --reasoning-level high --permission-mode accept-edits `
      --title "VENATOR - Coordinator" `
      --prompt-file "E:\venator\handoff\bb\prompts\coordinator.md" --json

Take the returned `id` as `$COORD`. Then, for each specialist, spawn with
`--parent-thread $COORD` and the matching prompt file:

    --provider acp-opencode --model <seat model> --permission-mode accept-edits `
    --parent-thread $COORD --title "VENATOR - <seat>" `
    --prompt-file "E:\venator\handoff\bb\prompts\agent-<a|b|c|d>.md" --json

Do not spawn the auditor unless the owner asks; if asked, use
`prompts/auditor.md` and model `opencode/nemotron-3.5-super-vl-free`.

The seats are written to start in standby: they confirm their identity and stop.

## 4. Verify

For every created or found seat, run:

    & "C:\Users\tarek\.bb\bin\bb.cmd" thread show <id> --json

Report one row per seat: id, title, `providerId`, model, status. A seat is only
valid if `providerId` is `acp-opencode` and the model matches the table exactly.
Anything else is a failure to report, not to silently accept.

## 5. Stop

Do not start product work, do not modify the repo, do not commit, push,
download, or install anything. End with the verification table.
