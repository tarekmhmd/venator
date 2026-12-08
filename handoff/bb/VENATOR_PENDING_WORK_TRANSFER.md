# VENATOR — Pending Work Transfer

> **Status update (2026-12-07): completed.** The steps below were executed after
> this file was written. `cargo test --workspace` is 131/131, clippy and fmt are
> clean, and `target/release/venator.exe` builds. The sections are kept as the
> record of how the work was done and as the checklist for re-verification.
> Remaining owner actions are at the end of this file.

The single purpose of this file: let a bb thread resume the exact in-flight work
without asking the owner to reconstruct anything.

---

## 0. Resume in one sentence

Add `crates/venator-notes` to the Cargo workspace, wire the deterministic note
renderer into `src-tauri/src/pipeline.rs` behind a default-off `llm` flag, and
prove it with fmt + clippy + `cargo test --workspace`.

---

## 1. The in-flight code (untracked, now compiled and tested)

> Updated 2026-12-07: the crate is a workspace member, wired into the pipeline,
> and green (36 crate tests; 131 workspace tests). The original text below is
> kept so the starting point is not lost.

`E:\venator\crates\venator-notes\` — 8 files, written last session, **not a
workspace member and never built**.

| File | Bytes | Purpose |
|---|---|---|
| `Cargo.toml` | 321 | crate manifest; `#![forbid(unsafe_code)]` |
| `src/lib.rs` | 784 | public API re-exports |
| `src/text.rs` | 4,695 | sentence/clause segmentation, normalisation |
| `src/chunk.rs` | 9,782 | transcript chunking with speaker/timestamp preservation |
| `src/extractive.rs` | 6,180 | extractive summary (no model) |
| `src/keyphrase.rs` | 3,708 | in-crate RAKE keyphrases |
| `src/action_items.rs` | 7,214 | cue-phrase action items + decisions |
| `src/render.rs` | 7,870 | Markdown rendering of the note |

There are 42 `#[test]` / `#[cfg(test)]` markers across the sources. They have
**never run**. Treat the test count as intent, not evidence, until the build
passes.

A byte copy is at `handoff/bb/checkpoint/untracked-work-2026-12-07.zip`
(`venator-notes/…` + `fetch-candidates.ps1`). Restore from the zip only if the
working copy is lost; never unzip over existing files blindly.

---

## 2. Step-by-step integration

Order matters. Do not skip step 4 — the current pipeline sends transcript
`text()` and would silently lose timestamps and speakers.

### Step 1 — register the crate

In `E:\venator\Cargo.toml`:

- add `"crates/venator-notes"` to `members`
- add `"crates/venator-notes"` to `default-members` (portable, no Tauri)
- add `venator-notes = { path = "crates/venator-notes" }` to
  `[workspace.dependencies]`

### Step 2 — config flag

In `crates/venator-core/src/config.rs` (`LlmConfig`, ~lines 51–70) add:

```rust
/// Opt-in. The deterministic note engine is the default path.
#[serde(default)]
pub enabled: bool,
```

`Default for LlmConfig` must leave it `false`.

### Step 3 — transcript view

In `crates/venator-core/src/domain.rs`, add:

```rust
impl Transcript {
    /// Prompt-safe view that keeps timestamps and speaker labels.
    pub fn prompt_view(&self) -> String { /* ... */ }
}
```

Keep `text()` unchanged (other call sites depend on plain text).

### Step 4 — pipeline branch

`src-tauri/src/pipeline.rs` is the only LLM call site (`notes_prompt`, ~114–122).
Add an `llm: bool` parameter (or request field) and branch:

```rust
let notes = if llm {
    venator_llm::generate_notes(&transcript.prompt_view(), &cfg)?
} else {
    venator_notes::render(&venator_notes::analyze(&transcript))?
};
```

The request type is `StartJobRequest` in `src-tauri/src/commands.rs`; add:

```rust
#[serde(default)]
pub llm: Option<bool>,
```

and resolve `None` to `LlmConfig::enabled`.

### Step 5 — build evidence

```powershell
$env:Path = "C:\Users\tarek\.cargo\bin;$env:Path"
cd E:\venator
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p venator
```

Record exact pass/fail counts. Do not report "clean" without the output.

---

## 3. Acceptance criteria

- [ ] `venator-notes` compiles as a workspace member with zero warnings.
- [ ] `cargo test --workspace` passes and the new test count is stated.
- [ ] With `llm = false` a job produces a Markdown note from a fixture
      transcript, with timestamps/speakers intact.
- [ ] With `llm = true` and no model present, the job fails with a clear error,
      not a panic.
- [ ] `LlmConfig::enabled` defaults to `false` (prove with a test).
- [ ] No new dependency pulls a model or a network call into the deterministic
      path.

---

## 4. Blocked items — do not silently work around

| Item | State | Needs |
|---|---|---|
| `llama-cpp-2` build | fails: `libclang` not installed | owner approval A1 |
| CUDA backend | toolkit absent | owner approval A2 |
| Qwen3.5-0.8B / 2B candidates | **not on disk**; 2B is a 230 MB partial | owner approval A3 to resume download |
| Qwen3.5-4B SHA256 | unverified (size only) | a hash run, no network |
| Diarization | `pyannote/*` gated | excluded from v1 |

Approval text lives in `VENATOR_EXTENSION_MODEL_DECISION.md`. Do not start a
download or an install on your own initiative.

---

## 5. Model-cache truth (verified this session)

| File | Bytes | Verdict |
|---|---|---|
| `ggml-large-v3-turbo-q5_0.bin` | 574,041,195 | complete, hash verified |
| `qwen2.5-1.5b-instruct-q4_0.gguf` | 1,066,227,232 | complete, hash verified |
| `Qwen3.5-2B-Q4_K_M.gguf` | 230,105,088 | **PARTIAL — unusable** |
| `Qwen3.5-0.8B-Q4_K_M.gguf` | absent | never downloaded |

Location: `G:\My Drive\VENATOR\07_MODEL_CACHE`.

---

## 6. After the build passes

1. Update `VENATOR_ENGINEERING_PROGRESS.md` with the evidence.
2. Ask the owner before `git add` / commit / push.
3. Only then start the blind bake-off harness.
