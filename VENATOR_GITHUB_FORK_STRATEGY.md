# VENATOR — GitHub Fork Strategy

**Generated:** 2026-12-07 · **Account:** `tarekmhmd` (verified via `gh auth status`; scopes `gist, read:org, repo, workflow`)
**Current state:** 16 repositories plus **9 forks created** (approved by owner, all parent-verified). No commits or pushes were made to any fork.

---

## 0. Execution record

All nine forks below were created with `gh repo fork <upstream> --clone=false` and verified through `gh api repos/tarekmhmd/<name> --jq .parent.full_name`. The exact upstream HEAD SHAs are recorded in `VENATOR_GITHUB_ACQUISITION_MANIFEST.md` §5.

---

## 1. Why fork at all

A fork is a *curated bookmark with history*, not a contribution. Forking is justified when:

1. the project is on Venator's critical path or a likely future dependency;
2. the license permits redistribution and modification;
3. the repository is real and maintained (or small enough that preservation matters);
4. the owner may need to patch, pin, or reference it later.

A fork is **not** justified for a huge general framework consumed unmodified as a dependency (`tauri`, `plugins-workspace`, `candle`), or for a repository that is archived/dead on GitHub.

> **No fork implies authorship.** Fork names stay identical to upstream; history and LICENSE are preserved; upstream attribution remains.

---

## 2. Classification rules

| Class | Meaning | Action |
|---|---|---|
| **A** | Fork under `tarekmhmd` | `gh repo fork <upstream>` — approval required |
| **B** | Direct Cargo dependency | `Cargo.toml` pin; **no fork needed** |
| **C** | Local reference clone | `05_REFERENCE_REPOSITORIES`, read-only |
| **D** | Optional future | recorded, not acquired |
| **E** | Reject | reason recorded |

A repository can be **both A and B** — the fork supports curation/patching, while the crate is consumed normally. In that case the crate is the runtime path, and the fork is not vendored.

---

## 3. Verified upstream table

All rows fetched from the GitHub API in-session.

| Upstream | Stars | License | Default branch | Last push | Class | Rationale |
|---|---|---|---|---|---|---|
| `ggml-org/whisper.cpp` | 55,961 | MIT | `master` | 2026-12-01 | **A + C** | ASR engine; fork + reference clone |
| `utilityai/llama-cpp-rs` | 683 | Apache-2.0 | `main` | 2026-12-01 | **A + B** | LLM binding; crate `llama-cpp-2` |
| `pykeio/earshot` | 264 | Apache-2.0 (GitHub) / MIT+Apache (crates.io) | `main` | 2026-11-28 | **A + B** | core VAD; fork worth patching |
| `firecrawl/anydoc` | 23,878 | MIT | `main` | 2026-11-18 | **A + B** | document→Markdown importer |
| `quickwit-oss/tantivy` | 16,548 | MIT | `main` | 2026-12-04 | **A + D** | FTS engine; only if SQLite FTS5 proves insufficient |
| `CCExtractor/rusty_ffmpeg` | 244 | MIT | `master` | 2026-04-10 | **A + D** | fallback if the sidecar approach is abandoned |
| `avencera/speakrs` | 194 | Apache-2.0 | `master` | 2026-11-23 | **A** | phase-2 diarization |
| `yingkitw/pdfrs` | 9 | Apache-2.0 | `main` | 2026-12-04 | **A** | 9 stars, single maintainer → preservation fork |
| `findit-studio/fasrt` | 4 | Apache-2.0 | `main` | 2026-09-05 | **A** | 4 stars → preservation fork |
| `tauri-apps/tauri` | 113,640 | Apache-2.0 | **`dev`** | 2026-12-06 | **B** | stable dependency; fork adds no value |
| `tauri-apps/plugins-workspace` | — | Apache-2.0 | — | — | **B** | official plugins only |
| `tazz4843/whisper-rs` | — | — | — | — | **E** | GitHub mirror is dead/archived; live repo is **Codeberg** — cannot be forked on GitHub |

> **Trap recorded:** `tauri-apps/tauri`'s default branch is `dev`, not `main`. Any GitHub URL pointing at `tauri/main` is wrong.

---

## 4. Recommended fork set

### Priority (6) — critical path or likely patch target

```
gh repo fork ggml-org/whisper.cpp        --clone=false
gh repo fork utilityai/llama-cpp-rs      --clone=false
gh repo fork pykeio/earshot              --clone=false
gh repo fork firecrawl/anydoc            --clone=false
gh repo fork CCExtractor/rusty_ffmpeg    --clone=false
gh repo fork quickwit-oss/tantivy        --clone=false
```

### Preservation (3) — tiny repos, high bus-factor risk

```
gh repo fork yingkitw/pdfrs              --clone=false
gh repo fork findit-studio/fasrt         --clone=false
gh repo fork avencera/speakrs            --clone=false
```

### Explicitly not forked

| Repo | Why not |
|---|---|
| `tauri-apps/tauri` | 113k-star framework, unmodified dependency; a fork is noise |
| `tauri-apps/plugins-workspace` | same |
| `huggingface/candle` | not in the stack |
| `tazz4843/whisper-rs` | dead GitHub mirror; upstream is Codeberg |
| `openai/whisper` (HF/PyTorch) | Python reference only, not shipped |

---

## 5. Rules applied to every fork

1. **Verify upstream first** — the fork must point at the real repository, not a mirror.
2. **Preserve history** — never squash or re-init.
3. **Keep the name** — no rebranding that implies original authorship.
4. **Upstream remote** configured in any local clone:
   ```
   git remote add upstream https://github.com/<owner>/<repo>.git
   git remote set-url --push upstream DISABLED
   git fetch upstream
   ```
5. **Record the upstream SHA** at fork time in the acquisition manifest.
6. **No vendoring.** A fork does not enter the build graph; crates.io is the runtime source.
7. **No fake activity.** No empty commits, no cosmetic README edits, no PRs invented to look busy.

---

## 6. Deliverable of this phase

- [x] Identity verified
- [x] Upstreams verified (stars, license, branch, activity)
- [x] Classification A–E
- [x] Exact commands prepared
- [x] **Owner approval** — granted
- [x] Fork creation — 9 forks created, parent verified
- [ ] Upstream remotes + SHA records on local clones (only if a clone is created — forks alone need none)
