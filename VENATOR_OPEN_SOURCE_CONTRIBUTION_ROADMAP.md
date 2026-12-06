# VENATOR — Open Source Contribution Roadmap

**Generated:** 2026-12-07 · **Policy:** contribute only what Venator actually needs, proven by Venator's own use.

---

## 1. Principles

1. **No cosmetic contributions.** No README tweaks, no whitespace PRs, no "added my name" files. A contribution must fix a defect Venator hit or add a capability Venator needs.
2. **Issue before PR** for anything non-trivial; confirm the maintainer wants it.
3. **Fork ≠ contribution.** A fork is a bookmark. A PR is a separate, deliberate act requiring its own approval.
4. **Upstream-first.** If a patch is only needed because of Venator's own misuse, fix Venator.
5. **License-clean.** Contributions go back under the project's existing license (MIT/Apache-2.0). No license changes.
6. **Evidence.** Every PR cites a failing test, a benchmark, or a reproduction.

---

## 2. Known gaps (candidates, not commitments)

| Project | Gap | Confidence | Venator impact |
|---|---|---|---|
| `findit-studio/fasrt` | ASS/SSA parsing reportedly absent | **UNVERIFIED** — verify before coding | low (YouTube-style captions are VTT) |
| `firecrawl/anydoc` | scanned-PDF OCR is hosted-only; no local OCR path | **HIGH** — README advertises hosted OCR | medium (scanned handouts) |
| `avencera/speakrs` | models fetched at first use; no bundled offline profile | **HIGH** — 567 KB crate, `online` default feature | medium (offline install) |
| `pykeio/earshot` | Windows/`no_std` edge coverage unproven | **UNVERIFIED** | low |
| `yingkitw/pdfrs` | table fidelity in PDF↔Markdown unverified | **UNVERIFIED** | medium |
| `tazz4843/whisper-rs` | turbo model ergonomics/examples | **UNVERIFIED** | low |
| `ggml-org/whisper.cpp` | Windows CUDA build docs for sm_75 | **UNVERIFIED** | medium |

> Do not open an issue claiming a gap until a test reproduces it on this machine.

---

## 3. Staged roadmap

### Stage 0 — Foundation (now → Phase 1 complete)
- Fork the 9 approved repositories (approval pending).
- Add `upstream` remotes with push disabled.
- No PRs. No issues yet.

### Stage 1 — Prove the stack (Phases 2–4)
- Reproduce each gap above with a minimal test.
- File **bug reports** with logs, versions, and a repro, upstream.
- Record maintainer response. Abandon if not wanted.

### Stage 2 — Small, high-value fixes (Phases 4–6)
Likely first candidates, in order:
1. **anydoc** — a documented local-OCR hook or a clear "not supported locally" note.
2. **speakrs** — an offline/bundled model profile or clearer first-run download docs.
3. **earshot** — Windows validation tests.
Each: one PR, one focused change, tests included.

### Stage 3 — Features Venator owns (post-v1)
- ASS/SSA support in `fasrt` **only if** a real user need appears.
- Turbo-model convenience wrappers in `whisper-rs` **only if** upstream agrees.

### Stage 4 — Upstream the generalizable parts
If Venator builds something broadly useful (e.g. a robust FFmpeg sidecar supervisor on Windows, or an FTS5 note schema), propose it as a standalone crate **before** asking anyone to adopt it.

---

## 4. What Venator will *not* do

- No forked "Venator edition" of upstream crates.
- No publishing a crate that shadows an upstream name.
- No PR that only bumps a version or reformats.
- No issue spam across candidate repos.
- No claims of maintained forks without commits.

---

## 5. Metrics that matter

| Metric | Target |
|---|---|
| Forks with a real upstream parent | 100% |
| Forks with fake/empty commits | 0 |
| Issues filed with reproduction | 100% |
| PRs merged / opened | tracked honestly, no floor |
| Vendored upstream code | 0 |

---

## 6. Ownership

- Forks, remotes, SHA records: coordinator.
- Issue/PR drafting: the specialist agent that owns the area (Agent 1 media/docs, Agent 2 models, Agent 3 Rust).
- Final approval before any push or PR: **owner** (campaign §13).
