# VENATOR — OpenCode → bb Compatibility Report

Checked against the live installation, not documentation alone.

| Side | Version / identity |
|---|---|
| bb | `0.51.0`, server `http://127.0.0.1:38886`, data dir `C:\Users\tarek\.bb` |
| OpenCode CLI | `2.4.3`, running as pid 5500 (port 28894) and pid 8352 (port 55555) |
| T3 Code (Beta) | pid 5528, port 3773 — unchanged fallback |
| bb project | `proj_up3h5r5t39` — "venator", source `E:\venator`, remote `github.com/tarekmhmd/venator` |

---

## 1. The bridge bb actually uses

bb reaches OpenCode through the built-in **`provider-acp`** plugin, which
exposes a provider id **`acp-opencode`** (display name "opencode", family
`acp`). The model IDs are byte-identical to OpenCode's; only the provider
namespace changes.

```
T3/OpenCode            bb
provider: opencode  →  provider: acp-opencode
model: opencode/x   →  model: opencode/x        (unchanged)
```

`acp-opencode` is listed as `available: true` with `maintenance.health: true`.

---

## 2. Capability differences that matter

From `bb provider list` for `acp-opencode`:

| Capability | bb `acp-opencode` | Consequence for Venator |
|---|---|---|
| `supportsFork` | true | can fork a thread at a turn |
| `supportsThreadRename` | **false** | bb titles are the only naming; do not rely on renaming inside the provider |
| `supportsThreadArchive` | **false** | archive is bb-side only |
| `supportsSessionRewind` | **false** | no rewind; fork or restart instead |
| `supportsNativeUserQuestion` | **false** | agent questions appear as bb blockers/interactions, not provider prompts |
| `permissionModes` | `accept-edits`, `full` | **no `auto`**; `--permission-mode auto` is rejected for this provider |
| `modelCatalogScope` | `workspace` | model list is resolved per workspace, so a stale catalog follows the checkout |
| `composerActions` | skills only | **no `/plan`**; `--plan` is rejected |
| `serviceTier` | supported | default/fast exist but are unused here |

The `auto` and `--plan` gaps are the two that break copy-pasted commands from
other providers. Both are recorded in `VENATOR_BB_TEAM_CONFIG.md`.

---

## 3. Model catalog — verified, and one trap

`bb provider models acp-opencode --project proj_up3h5r5t39 --json` returns
**44 models**. Eleven are `opencode/*-free`:

```
opencode/deepseek-v4.1-flash-free      opencode/nemotron-3.5-lightning-free
opencode/flint-40b-free                opencode/nemotron-3.5-super-vl-free
opencode/hy4-flash-free                opencode/seaglass-alpha-free
opencode/iceman-free                   opencode/subq-savant-1.4-free
opencode/mimo-v2.6-flash-free          opencode/tidepool-alpha-free
opencode/tinsel-alpha-free
```

All five Venator seats plus the auditor are present. No substitution is needed.

### The trap

The catalog marks exactly one default:

```
isDefault: true  →  opencode-go/subq-savant-1.4-free
```

That is the **`opencode-go`** namespace — the paid/contributor route that
`VENATOR_AGENT_CONFIGURATION_REPORT.md` §2 excludes. bb falls back to it when a
thread is spawned without `--model`. **Every Venator thread must pass an
explicit `--model`.** There are no remembered project defaults
(`project_execution_defaults` is empty), so nothing currently protects a silent
spawn.

Reasoning support also differs by model: `deepseek-v4.1-flash-free` and
`subq-savant-1.4-free` advertise `low/high/max/default`; the other free models
advertise none. Passing `--reasoning-level` to a model without support is not a
neutral no-op.

---

## 4. What migrates, and what does not

### Carries over

- Every free model ID and the provider route.
- Repo, Git state, untracked work, docs, manifests, research artefacts.
- Roles, seat names, instructions and approval rules — as prompt files and
  `.bb/AGENTS.md`.
- The four-point free-model proof (docs, unchanged).

### Does not carry over

| Lost in bb | Why | Mitigation |
|---|---|---|
| T3 orchestration (`delegate_task`, task-scoped children) | T3-specific | bb parents children with `--parent-self` / `--parent-thread`; result returns via `bb thread tell` |
| T3 MCP tool surface (PR tools, tasks, T3 session tools) | those are T3-side MCP tools in the OpenCode harness, not OpenCode plugins | bb has its own CLI/plugins; do not assume `t3-code-*` tools exist inside a bb thread |
| T3/OpenCode session history | separate stores (`statev2.sqlite`) | preserved read-only; not importable into bb |
| `--plan`, `auto` permission, session rewind | provider capabilities above | use `accept-edits` + an explicit plan request in the prompt |
| The exact previous chat context | — | `VENATOR_PROJECT_CONTEXT_INDEX.md` + `VENATOR_PENDING_WORK_TRANSFER.md` are the handoff |

---

## 5. Configuration layout — the honest answer

Neither environment has a persistent five-agent config:

- `~/.config/opencode/` contains **only** `service.json` (a server password).
  No `opencode.json`, no `agent/` directory, no provider keys.
- Agents were **ephemeral delegated child threads**; their identity is recorded
  in T3's `statev2.sqlite`, not in a config file.
- bb likewise stores threads/plugins in `~/.bb/bb.db`; it has no "agent roster"
  object. Its equivalent of repo-wide agent configuration is
  `<workspace>/.bb/AGENTS.md` plus per-thread prompts.

So the migration does not "import agents". It recreates the seats as bb threads
with explicit prompts and models, and pins the shared rules in
`.bb/AGENTS.md` (now created). That is the correct mapping, and calling it
anything else would be false.

---

## 6. Isolation warning

`--environment E:\venator` attaches the **real checkout** (bb created
`env_9w7jp4sqek` for it). A managed worktree (`--new-environment worktree`)
would be a clean Git checkout — and would therefore **not contain the untracked
`crates/venator-notes/` work**. Do not put the resume task in a fresh worktree
until that work is committed, or copy it in first.

---

## 7. Verdict

`acp-opencode` is a faithful model-level bridge: every seat's exact free model is
reachable and the repo is the same repo. It is **not** a full harness clone —
the T3 tool surface, plan mode, `auto` permission and rewind are gone. With
explicit `--model`, explicit permission mode, and the handoff docs, the team can
continue in bb without losing work. Without those three, it cannot.
