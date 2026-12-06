# VENATOR — Agent Capability Matrix

All numbers below are from the live catalog (`opencode` provider instance) cross-checked against `models.dev/api.json` for the same provider and model id. Nothing here is estimated unless marked **est.**.

---

## 1. Side-by-side

| | **Coordinator** | **Agent A — Scout** | **Agent B — Lens** | **Agent C — Forge** |
|---|---|---|---|---|
| Name | DeepSeek V4.1 Flash Free | Nemotron 3.5 Lightning Free | MiMo-V2.6-Flash Free | SubQ Savant 1.4 Free |
| Model id | `opencode/deepseek-v4.1-flash-free` | `opencode/nemotron-3.5-lightning-free` | `opencode/mimo-v2.6-flash-free` | `opencode/subq-savant-1.4-free` |
| Provider | `opencode` | `opencode` | `opencode` | `opencode` |
| Released | 2026-10-17 | 2026-08-11 | 2026-09-22 | 2026-12-04 |
| Status | active | active | active | **beta** |
| Context window | 200,000 | **262,144** | 200,000 | **4,194,304** |
| Max output | 32,000 | 262,144 | 32,000 | 4,194,304 |
| Input modalities | text, image | text | text, image, **audio, video** | text, image, **pdf** |
| Tool calling | yes | yes | yes | yes |
| Reasoning | yes | yes | yes | yes |
| Attachments | yes | no | yes | yes |
| Input $/M | 0 | 0 | 0 | 0 |
| Output $/M | 0 | 0 | 0 | 0 |
| Cache read $/M | 0 | 0 | 0 | 0 |
| Variants exposed | low / high / max | (none) | (none) | low / high / max |
| Live delegation | ✔ | ✔ | ✔ | ✔ (2nd attempt) |

---

## 2. Observed behaviour during recruitment

Every candidate received the *same* probe: run `node --version`, write a small report + a generic TypeScript `groupBy` function, reply one line. This is a tool-use and compliance test, not a benchmark.

| Agent | Tool use | File written | Shell | Web fetch | Probe latency | Output quality of `groupBy` |
|---|---|---|---|---|---|---|
| A — Lightning | ✔ | ✔ | ✔ (node missing) | not tested in probe | fast | correct, compact `Record<K,T[]>` |
| B — MiMo | ✔ | ✔ | ✔ (node missing) | not tested in probe | fast | correct, `reduce` form |
| C — Savant | ✔ | ✔ | not tested | ✔ crates.io | **slow** — 1st probe hit the 45 s wait limit, 2nd probe completed | correct |
| reserve — Flint 40B | ✔ | ✔ | ✔ | not tested | slowest | correct, `Map` + `Object.fromEntries` — most robust of the five |
| reserve — Super VL | ✔ | ✔ | ✔ | not tested | fast | correct |

Notes:
- `node --version` returned **missing** on the host. That is a real finding: there is no Node.js runtime on PATH, which matters for any React/TypeScript build tooling later. Rust/Tauri work is unaffected.
- All five candidates wrote their own file to the correct path with no collisions, so shared-worktree parallel delegation is safe for report-writing.
- Latency is the main differentiator observed so far. Nothing about raw reasoning quality separated the models on a task this small; the assignments therefore rest on *verified structural capability* (context size, modalities) plus measured latency, not on unmeasured intelligence claims.

---

## 3. Strengths and weaknesses

### Agent A — Lightning (Scout)
- **Strengths:** fastest verified responder; 262k context is enough for long repo lists; carries its own large output budget, so it can return a wide table without truncation.
- **Weaknesses:** text-only, so it cannot read screenshots of GitHub pages, model cards, or benchmark charts; speed over depth — long architectural synthesis is the wrong job for it.
- **Best used for:** high-volume screening, license/activity triage, URL verification.

### Agent B — Lens (Models)
- **Strengths:** unique audio + video input in the verified free set; ideal for judging media pipelines and for reading model cards that embed figures; 200k context.
- **Weaknesses:** smallest output budget (32k) of the three; audio/video input is a capability of the *model*, not a guarantee that the tool layer forwards media — assume text+URL reasoning unless a probe proves otherwise.
- **Best used for:** HF model selection, license/gating checks, VRAM math, runtime compatibility.

### Agent C — Forge (Architecture)
- **Strengths:** 4.19M context (16× Agent A) and PDF input; can hold the full crate landscape plus Tauri docs in one pass; strongest candidate for conflict/duplication analysis.
- **Weaknesses:** **beta** status; slow — first probe exceeded 45 s; 4M context is a ceiling, not a promise of effective attention at that length.
- **Best used for:** single deep passes, architecture contracts, cross-document consistency. Not for chatty back-and-forth.

### Coordinator — DeepSeek Flash
- **Strengths:** text+image, tool-calling, reasoning, 200k context; already the session model, so no handoff cost; retains final authority.
- **Weaknesses:** not the largest context in the team and not audio/video capable — hence the two specialists.

---

## 4. Context-limit caveats (important)

- The 4,194,304 figure for Savant is the **declared** limit; effective usable context at that length is unverified. Do not design a workflow that assumes 4M tokens are all attended.
- Lightning's 262,144 **output** limit is unusually large and is probably a catalog artifact rather than a real per-response budget. Treat it as "generous", not as a guarantee.
- Long agent reports are therefore capped by instruction (~1,200–1,400 words), not by relying on the ceiling.

---

## 5. Delegation and tooling capability

- **Mechanism used:** native `delegate_task` on the `opencode` provider instance with an explicit `model` target. No config file, provider entry, or API key was created.
- **Checkout model:** `isolation: "shared"` — agents write to `.team/research/`, disjoint files, so no merge conflict.
- **Roles recorded by the orchestrator:** A/B/C = `research`, coordinator = implementation/review.
- **Not used:** native `subagent` tool (it cannot express a specific free model id with the same targeting guarantees) and `t3_thread_launch` (would create top-level threads rather than delegated work).
- **Sub-delegation:** children were not instructed to spawn further agents, so the tree stays flat and auditable.

---

## 6. Selection verdict

| Requirement | Verdict |
|---|---|
| 2–3 genuinely free additional models | **3 selected**, 2 more verified as reserves |
| Free status verified, not assumed | ✔ four independent checks per model (see team doc §1) |
| Complementary, not provider-diverse-for-its-own-sake | ✔ speed/breadth, media modality, depth/context |
| Strongest free models, not most popular | ✔ chosen on declared limits + measured latency + modality fit |
| No paid model in the team | ✔ every selected id has $0 in/out/cache |
| DeepSeek Flash still coordinator | ✔ unchanged |
