# VENATOR — OpenCode Configuration Report

**Version inspected:** OpenCode CLI `v2.4.3`
**Binary:** `C:\Users\tarek\AppData\Local\Microsoft\WinGet\Packages\Anomaly.OpenCode_Microsoft.Winget.Source_8wekyb3d8bbwe\opencode.exe`
**Workspace:** `E:\venator` (not a git repo at inspection time)
**Date of inspection:** 2026-12-06

---

## 1. What was actually inspected

| Location | Found | Interpretation |
|---|---|---|
| `%USERPROFILE%\.config\opencode\` | **only** `service.json` (64 bytes) | a single server `password` field; no providers, no models, no keys |
| `%USERPROFILE%\.config\opencode\opencode.json` / `.jsonc` | **absent** | no global provider or agent overrides |
| `%USERPROFILE%\.config\opencode\agent\` | **absent** | no user-defined agents |
| `%APPDATA%\opencode\` | **absent** | — |
| `%LOCALAPPDATA%\opencode\` | **absent** | — |
| `%USERPROFILE%\.local\share\opencode\` | `log\`, `repos\`, `shell\`, `snapshot\`, `tool-output\`, `opencode.db` | runtime state only, no configuration |
| `E:\venator\` | empty except `.team\` probe artefacts | no project config |
| auth / credential store | **no per-model key file found** | access is brokered by the existing OpenCode connection |

The `service.json` password value was read only to confirm it is a lone credential field. **It is not reproduced here and was not modified.**

---

## 2. Providers discovered

Discovered through the app's supported introspection call (`orchestrator_capabilities`), not by guessing config keys.

| Provider instance | Driver | State | Free-tier used? |
|---|---|---|---|
| `opencode` | opencode | **enabled** | **yes — this is the only provider the team uses** |
| `claudeAgent` | claudeAgent | enabled | no — no verified $0 tier; excluded under the uncertainty rule |
| `antigravity` | antigravity | enabled | no — no verified $0 tier; excluded under the uncertainty rule |
| `codex` | codex | **disabled** | no |
| `cursor` | cursor | **disabled** | no |
| `grok` | grok | **disabled** | no |
| `fx`, `kiro`, `muse`, `pi` | various | **disabled** | no |

Only the `opencode` provider instance advertises a genuine free tier: a set of models priced at exactly `0` for input, output and cache read.

**Rejected paid models (explicit):** `opencode-go/glm-5.4`, `minimax-m4`, `step-5`, `qwen4-max`, `hy4`, `longcat-2.5`, `kimi-k3.1-pro`, `minimax-m3.1-flash`, `gemini-4-argon`, `claude-haiku-5-5`, `mimo-v2.6-pro`, `gpt-6-luna`, `grok-4.7`, `muse-spark-1.3-contributor`, `qwen3.8-flash`, `glm-5.3-flash`, `kimi-k3`, `qwen3.7-plus`, `deepseek-v4-pro`, `deepseek-v4.1-flash` (the **paid** sibling of the coordinator — deliberately not used), `hy4-flash`, `beam-contributor`, `iceman-contributor-free`, `subq-savant-1.4-free` under `opencode-go`. Where an `opencode-go` entry showed $0 it was still left alone, because the `opencode/*-free` namespace already provides proven-free access and there was no reason to widen the blast radius.

---

## 3. Changes made

**None to configuration.**

- No provider added, removed, enabled or disabled.
- No model added, aliased, or replaced.
- No `opencode.json` / `opencode.jsonc` created.
- No API key, token, subscription or billing change.
- No agent definition files created.
- DeepSeek Flash remains the coordinator and session model.
- No git repository initialised, no commits, no pushes.

Files created during recruitment (all content, no config):

```
E:\venator\.team\probe-flint.md
E:\venator\.team\probe-lightning.md
E:\venator\.team\probe-mimo.md
E:\venator\.team\probe-vision.md
E:\venator\.team\probe-savant2.md
E:\venator\.team\research\agent-a-oss.md          (agent output)
E:\venator\.team\research\agent-b-models.md       (agent output)
E:\venator\.team\research\agent-c-architecture.md (agent output)
VENATOR_FREE_AGENT_TEAM.md
VENATOR_AGENT_CAPABILITY_MATRIX.md
VENATOR_AGENT_RESEARCH_RESULTS.md
VENATOR_AGENT_CONFIGURATION_REPORT.md
```

---

## 4. Why no agent config files were created

The brief allows config changes "only if supported". Two reasons not to:

1. **Delegation already works without them.** The supported native mechanism — `delegate_task` with an explicit `target.model` on provider instance `opencode` — selects each free model by exact id. All three agents were started this way and completed real work.
2. **There is no local config file to extend.** This installation keeps provider/model resolution in the host connection, not in `~/.config/opencode`. Adding an `opencode.json` would introduce a second, competing source of truth for models — exactly the kind of unrelated config drift the brief forbids.

If named, persistent agent definitions are wanted later, the additive path would be project-scoped files under `E:\venator\.opencode\agent\<name>.md` with a `model:` front-matter field, leaving the global config untouched. **Not done here**, because it has not been verified that the current host picks project agent files up, and unverified config is worse than no config.

---

## 5. Verification results

| Claim | How it was verified | Result |
|---|---|---|
| OpenCode version | `opencode --version` | `2.4.3` |
| No provider overrides on disk | directory listing of `.config\opencode` | only `service.json` |
| Provider availability | `orchestrator_capabilities` | `opencode` enabled; 4 others enabled, 6 disabled |
| Free pricing (local) | `models` catalog, provider `opencode` | all selected ids: input 0, output 0, cache 0 |
| Free pricing (independent) | `models.dev/api.json`, provider `opencode` | same ids: `cost.input = 0`, `cost.output = 0` |
| Models are actually callable | `delegate_task` per model | A, B, C completed; C needed 2 attempts |
| Tool use works | probe tasks wrote files and ran shell | ✔ all five candidates |
| Web access works | Savant fetched `crates.io/api/v1/crates/whisper-rs` | ✔ `whisper-rs 0.16.0` returned |
| Node.js present | `node --version` via probe | **missing** — no Node on PATH |
| No billing path | no key file, no subscription file, $0 catalog price | ✔ nothing can be charged |

---

## 6. How to reproduce

```
# 1. List free chat models
opencode.models({ type: "chat", limit: 100 })
# filter provider "opencode" where every cost item is 0

# 2. Confirm provider/model targeting is possible
orchestrator_capabilities({})

# 3. Start an agent on an exact free model
delegate_task({
  task: "<self-contained brief>",
  target: { providerInstanceId: "opencode", model: "opencode/nemotron-3.5-lightning-free" },
  role: "research",
  isolation: "shared"
})
```

---

## 7. Residual risks

- **Savant is beta.** A beta model can change or be withdrawn. Flint 40B is the documented cold spare.
- **Latency.** Free capacity is shared and can be slow; Savant exceeded a 45 s window once without failing. Long research runs are therefore async, not wait-bound.
- **Catalog drift.** Prices and limits are read at inspection time (2026-12-06). Re-run step 1 before relying on them later.
- **No Node runtime** on PATH will block any React/Vite tooling until Node is installed — a build-time prerequisite, not a research blocker.
