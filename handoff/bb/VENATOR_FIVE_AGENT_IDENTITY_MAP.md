# VENATOR — Five-Agent Identity Map

Status: **verified from the live T3 SQLite projection and the existing
configuration reports.** No identity below is guessed.

Sources:

- `C:\Users\tarek\.t3\userdata\statev2.sqlite`
  (`orchestration_v2_projection_subagents`, `..._threads`, `..._provider_sessions`)
- `VENATOR_FREE_AGENT_TEAM.md` (the original three-seat roster)
- `VENATOR_AGENT_CONFIGURATION_REPORT.md` (provider inspection, OpenCode v2.4.3)
- `~/.config/opencode/` — contains only `service.json`; **no `opencode.json`,
  no agent directory, no provider keys**

---

## 1. What "the team" actually was

There is no persistent agent registry in this environment. The team existed as
**task-scoped delegated child threads**, each given a role in its prompt and a
model in the delegation request. Three rosters exist in the history:

| When (UTC) | Roster | Size |
|---|---|---|
| 2026-12-06 21:48 | A "Scout", B "Lens", C "Forge" | 3 specialists |
| 2026-12-06 22:26 | Agent 1–5 (Media, AI, Rust, GitHub, QA) | 5 specialists |
| 2026-12-07 00:51 | A–D audit + E auditor | 4 specialists + auditor |

The owner's brief names **DeepSeek Flash + Agent A–D**. That is the latest
four-seat round, so it is the roster carried into bb. The earlier rosters are
preserved here so no role knowledge is lost.

---

## 2. Canonical team carried into bb

| Seat | Role | Exact model ID | Provider | Notes | Evidence |
|---|---|---|---|---|---|
| Coordinator | Orchestration, integration, final review | `opencode/deepseek-v4.1-flash-free` | `opencode` → `acp-opencode` | only seat with reasoning levels (`low`/`high`/`max`) | T3 root thread `18cdee91-…`; `VENATOR_FREE_AGENT_TEAM.md` §2 |
| Agent A | Requirements & open-source research | `opencode/nemotron-3.5-lightning-free` | `opencode` → `acp-opencode` | no reasoning levels | T3 subagent "A: requirements", model field |
| Agent B | Local AI models & catalogue | `opencode/mimo-v2.6-flash-free` | `opencode` → `acp-opencode` | last run interrupted by design | T3 subagent "B: tiny models", model field |
| Agent C | Runtime, VRAM & architecture | `opencode/flint-40b-free` | `opencode` → `acp-opencode` | no reasoning levels | T3 subagent "C: runtime + VRAM", model field |
| Agent D | Reuse, dependencies & QA | `opencode/iceman-free` | `opencode` → `acp-opencode` | no reasoning levels | T3 subagent "D: reuse survey", model field |
| Auditor (on call) | Independent adversarial review | `opencode/nemotron-3.5-super-vl-free` | `opencode` → `acp-opencode` | vision-capable | T3 subagent "E: independent audit", model field |

Context-window and token limits are **not** re-verified here: bb's model catalog
(`bb provider models`) does not report them. Any earlier window figures came
from the OpenCode catalog and should not be quoted as measured in bb.

`acp-opencode` is bb's ACP bridge to the installed OpenCode CLI. The model IDs
are identical; only the provider label changes. Verified in
`VENATOR_OPENCODE_COMPATIBILITY_REPORT.md`.

---

## 3. Preserved role history (not discarded)

### 3.1 The 22:26 five-specialist round

| Agent | Role | Model | Final output |
|---|---|---|---|
| Agent 1 | Media & open-source | `opencode/nemotron-3.5-lightning-free` | `.team/work/agent1/media-oss-report.md` |
| Agent 2 | AI models | `opencode/mimo-v2.6-flash-free` | `.team/work/agent2/model-report.md`, `manifests/models.json`, `scripts/download-models.ps1` |
| Agent 3 | Rust / Tauri foundation | `opencode/subq-savant-1.4-free` | `.team/work/agent3/workspace` (64 files) |
| Agent 4 | GitHub acquisition | `opencode/flint-40b-free` | `.team/work/agent4/github-report.md` |
| Agent 5 | QA & security | `opencode/nemotron-3.5-super-vl-free` | `.team/work/agent5/qa-report.md`, `manifests/dependency-matrix.md` |

### 3.2 The original three-seat research team

| Seat | Codename | Role | Model | Report |
|---|---|---|---|---|
| A | Scout | OSS breadth | `opencode/nemotron-3.5-lightning-free` | `.team/research/agent-a-oss.md` |
| B | Lens | HF models | `opencode/mimo-v2.6-flash-free` | `.team/research/agent-b-models.md` |
| C | Forge | Architecture | `opencode/subq-savant-1.4-free` | `.team/research/agent-c-architecture.md` |

### 3.3 Model lineage notes

- `opencode/subq-savant-1.4-free` is **still present** in the bb catalog (it was
  reported absent at one point). It is beta and was the slowest; it is not
  assigned to a standing seat.
- `opencode-go/subq-savant-1.4-free` is what bb selects **by default** for this
  project when no `--model` is passed. Always pass an explicit model. Using the
  `opencode-go` namespace was explicitly excluded in
  `VENATOR_AGENT_CONFIGURATION_REPORT.md` §2.
- `opencode/iceman-free` replaced `nemotron-3.5-super-vl-free` for seat D in the
  latest round. The auditor keeps `nemotron-3.5-super-vl-free`.

---

## 4. Free-status evidence carried forward

The four-point test in `VENATOR_FREE_AGENT_TEAM.md` §1 remains valid:

1. Listed in the live OpenCode catalog at $0 in/out/cache.
2. Independently confirmed at $0 via models.dev for the same provider + id.
3. Actually invoked and completed a real task.
4. No per-model credential or billing file exists locally
   (`~/.config/opencode/` has only `service.json`).

bb's own catalog now reproduces check 1 for the whole set: 11
`opencode/*-free` IDs are present in the project-scope model list, including
every seat above.

---

## 5. Identity invariants for bb

Each bb thread must be created with:

```text
--provider acp-opencode
--model    <the seat's exact model id>
--title    "VENATOR · <seat> · <role>"
```

and must open `E:\venator\handoff\bb\VENATOR_PROJECT_CONTEXT_INDEX.md` before
acting. A thread whose model differs from this table is not the same seat and
must be reported, not silently accepted.

---

## 6. Honest discrepancy

The brief says "five agents" = coordinator + A–D. The historical evidence also
contains a **five-specialist** round (Agent 1–5). Both are recorded. The bb
configuration uses coordinator + A–D because that is the only roster matching
the brief, and because it is the most recent. No agent or model was replaced or
invented to force the count.
