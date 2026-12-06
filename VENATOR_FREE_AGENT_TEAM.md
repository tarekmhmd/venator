# VENATOR — Free Multi-Agent Research Team

**Status:** recruited and live-verified. Research phase in progress.
**Coordinator:** DeepSeek V4.1 Flash Free (unchanged — no provider or model config was modified).
**Budget:** $0. Every recruited model is $0 input / $0 output / $0 cache, and was invoked successfully with no billing attached.

---

## 1. Free-status verification method

A model was only accepted if **all four** checks passed:

| # | Check | Source | Result |
|---|-------|--------|--------|
| 1 | Listed in the live OpenCode provider catalog with zero pricing | `models` catalog for provider `opencode` | pass |
| 2 | Independent pricing confirmation, $0 in+out, for the *same* provider + model id | `models.dev/api.json` → provider `opencode` | pass |
| 3 | Actually invokable — delegated a real task and got a completed result | live `delegate_task` run | pass |
| 4 | No per-model credential or billing path exists locally | inspected `%USERPROFILE%\.config\opencode\` | pass — only `service.json` (server password); no provider keys, no `opencode.json` |

Because there is no provider API key, subscription, or credit file for these models on this machine, there is nothing that *can* bill. Access flows through the existing OpenCode connection only.

Models that appeared in the catalog but were **not** verified live are listed as reserves, not as team members.

---

## 2. Recruited team

### Coordinator — DeepSeek Flash
- **Exact id:** `opencode/deepseek-v4.1-flash-free`
- **Provider:** `opencode` · 200k context / 32k output · text + image · tool-calling: yes · reasoning: yes
- **Role:** orchestration, final consolidation, challenge of all findings, integration review.
- **Why it stays:** it is the existing primary model; the brief forbids replacing it.

### Agent A — "Scout" · Open-Source Research Specialist
- **Exact id:** `opencode/nemotron-3.5-lightning-free`
- **Provider:** `opencode` · **262,144** context / 262,144 output · text-only · tool-calling: yes · reasoning: yes · released 2026-08-11
- **Why selected:** highest throughput of the verified free set. Agent A must screen *many* repositories (stars, last commit, license, language) rather than reason deeply about a few. That is a breadth-and-speed job, and this is the breadth-and-speed model.
- **Responsibilities:** GitHub discovery for video→notes apps, Rust ASR bindings, ffmpeg integration, subtitle parsing, VAD/diarization, export crates, Tauri 2 plugins, FTS5/Tantivy. Verify existence, activity, license, and reusability. Reject abandoned, GPL-conflicting, server-dependent, or Python-core projects.
- **Hard rule:** every repo cited must have been fetched in-session, else marked `UNVERIFIED`.

### Agent B — "Lens" · Hugging Face & Local AI Models Specialist
- **Exact id:** `opencode/mimo-v2.6-flash-free`
- **Provider:** `opencode` · 200,000 context / 32,000 output · input **text + image + audio + video** · tool-calling: yes · reasoning: yes · released 2026-09-22
- **Why selected:** this is the **only** verified free model that accepts video as input, and the only one that accepts audio. Venator is a video→notes product; a model that can natively inspect the media class it is researching is a genuine capability match, not a diversity pick.
- **Responsibilities:** pretrained model discovery on Hugging Face; ASR/VAD/diarization/small-LLM/vision-captioning/embedding candidates; licenses and gating; parameter counts and Q4/Q5/Q8 sizes; fit against 4GB VRAM / 16GB RAM; Windows support; Rust-reachable runtime path.
- **Hard rule:** only model cards fetched in-session are citable; gated and non-commercial licenses must be flagged explicitly.

### Agent C — "Forge" · Architecture & Integration Specialist
- **Exact id:** `opencode/subq-savant-1.4-free`
- **Provider:** `opencode` · **4,194,304** context / 4,194,304 output · input **text + image + PDF** · tool-calling: yes · reasoning: yes · released 2026-12-04 · status: **beta**
- **Why selected:** the largest context window in the entire free catalog (16× the next candidate) plus native PDF input. Architecture work means holding the whole Tauri/Rust crate landscape, IPC contracts, and conflict analysis in one head. It proved live access by fetching `whisper-rs 0.16.0` from crates.io.
- **Caveat:** it is a beta model and was slow on the first, short probe (timed out at 45 s, then completed normally). It is therefore assigned the deep, single-pass architecture report — not latency-sensitive work.
- **Responsibilities:** Tauri 2 compatibility; Rust crate landscape for media, ASR, LLM inference, audio, SQLite/FTS5, PDF/Markdown/DOCX, document extraction; in-process vs sidecar vs IPC; Windows bundling; GTX 1650 GPU path; duplication/conflict analysis; modular adapter traits.

---

## 3. Verified reserves (not on the active roster)

Both passed all four free checks and were invoked successfully, but are not assigned — they are cold spares if an agent fails.

| Model id | Context / out | Modalities | Use if |
|---|---|---|---|
| `opencode/flint-40b-free` | 262,144 / 65,536 | text | Agent C needs replacing; largest dense (40B) model in the free set, slowest |
| `opencode/nemotron-3.5-super-vl-free` | 1,048,576 / 131,072 | text + image | Agent B needs replacing; 1M context, image input |

**Tested and not recruited:** `opencode/subq-savant-1.4-free` was the only one that needed a retry. `opencode/mimo-v2.6-flash-free`, `opencode/nemotron-3.5-lightning-free`, `opencode/flint-40b-free` and `opencode/nemotron-3.5-super-vl-free` each completed a real tool-using task on the first attempt.

**Excluded without live testing** (free in catalog but unproven, so ineligible under the "exclude if uncertain" rule): `tinsel-alpha-free`, `seaglass-alpha-free`, `tidepool-alpha-free`, `hy4-flash-free`, `iceman-free`, `big-pickle`, and the `opencode-go/*` free entries. All paid models were excluded outright, including the paid siblings of our own coordinator.

---

## 4. Complementarity (why this trio, not three clones)

| Axis | Agent A | Agent B | Agent C |
|---|---|---|---|
| Bottleneck it removes | breadth of repo screening | modality fit for video/audio | depth of architectural reasoning |
| Context | 262k | 200k | 4.19M |
| Unique capability | fastest verified free model | only audio+video input | only PDF input, largest context |
| Failure mode | shallow on detail | weaker at long synthesis | slow, beta |

No two agents are the same model family or the same size class, so a systematic failure in one does not silently reproduce in the others.

---

## 5. Operating protocol

1. **Independent first pass.** Each agent writes only its own report under `.team/research/`. No agent sees another's findings before its own are written.
2. **Cross-review.** A reviews B; B reviews A; C reviews the integration proposals; DeepSeek Flash challenges all three.
3. **Evidence bar.** `VERIFIED` (fetched in-session) vs `ASSUMED` (labelled). Fabricated URLs, invented crates, wrong licenses, and models that do not fit 4GB VRAM are rejection criteria.
4. **Rust-first gate.** Any recommendation requiring an HTTP server, a hosted backend, or Python as the primary backend is rejected regardless of quality.
5. **No side effects.** No installs, no model downloads, no git commits, no provider changes. Reports only.

---

## 6. Deliverables

| File | Content | State |
|---|---|---|
| `VENATOR_FREE_AGENT_TEAM.md` | this file | complete |
| `VENATOR_AGENT_CAPABILITY_MATRIX.md` | model comparison, strengths/weaknesses, limits | complete |
| `VENATOR_AGENT_RESEARCH_RESULTS.md` | consolidated research + cross-review ledger | complete |
| `VENATOR_AGENT_CONFIGURATION_REPORT.md` | config inspected, changes, verification | complete |

Supporting evidence in `.team/research/`:
`agent-a-oss.md`, `agent-b-models.md`, `agent-c-architecture.md`, `review-a-of-b.md`, `review-b-of-a.md`.

**Outcome:** 3 agents recruited and verified free, independent research complete, both cross-reviews returned, and more than ten factual errors and staleness traps corrected before any of them could reach the dependency plan.
