# VENATOR — bb workspace instructions

Project: **Venator** — a local-first Windows meeting recorder and notes app.
Rust-first. Tauri 2 + React/TypeScript. SQLite (FTS5). No HTTP server, no hosted
backend, no Python in the product path.

These instructions apply to every bb thread that runs in this workspace. Read
them before acting, then read `handoff/bb/VENATOR_PROJECT_CONTEXT_INDEX.md`.

## Non-negotiables

1. **Free models only.** Every thread must run an `opencode/*-free` model.
   Always pass `--provider acp-opencode --model <exact-id>`; bb's catalog
   default is `opencode-go/subq-savant-1.4-free`, which is not the Venator seat
   and must never be inherited by silence.
2. **No paid model, no provider change, no global config change** without the
   owner's explicit approval in the current conversation.
3. **Never destructive Git.** No `reset --hard`, `clean`, `stash drop`,
   `push --force`, history rewrite, branch/worktree deletion, or auto-merge.
   Commits and pushes need explicit approval.
4. **Preserve work.** Treat untracked files, partial downloads and open
   sessions as the owner's property. Do not delete or overwrite them.
5. **Secrets are off-limits.** Never read or print `~/.t3/userdata/secrets`,
   `auth.json`, tokens, or keys.
6. **Ask before:** installing toolchains, CUDA/GPU runs, downloads over ~50 MB,
   deleting sessions/branches/worktrees, or touching system configuration.
   Silence is not approval.
7. **Do not claim verified work you did not verify.** State the command and its
   result, or say "not verified".

## Current product direction

- The note stage is **deterministic first**: `crates/venator-notes` (pure Rust,
  no model, no VRAM) produces the summary, action items, decisions and
  keyphrases. An LLM is opt-in behind `LlmConfig::enabled`, default `false`.
- A blind bake-off of Qwen3.5-0.8B / 2B against real recordings comes later;
  no model becomes the default before that bake-off.
- ASR target: whisper.cpp `large-v3-turbo` q5_0. VAD: Silero. Diarization is
  out of v1 scope.

## Where the truth lives

| Need | File |
|---|---|
| What is done / next | `VENATOR_ENGINEERING_PROGRESS.md` |
| Migration context | `handoff/bb/VENATOR_PROJECT_CONTEXT_INDEX.md` |
| Agent seats + models | `handoff/bb/VENATOR_FIVE_AGENT_IDENTITY_MAP.md` |
| Resume the in-flight code | `handoff/bb/VENATOR_PENDING_WORK_TRANSFER.md` |
| Approvals still owed | `VENATOR_EXTENSION_MODEL_DECISION.md` |

## Working style

- Prefer the smallest change that is verifiable. Run `cargo fmt --check`,
  `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
- Match the surrounding code style; `unsafe_code` is forbidden workspace-wide.
- Report blockers with the exact command, exit code and message.
