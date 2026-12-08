# Build notes

> **Superseded 2026-12-07.** The toolchain and Windows SDK are now installed and
> on PATH; `cargo test --workspace` passes 131/131 and the release app builds.
> The paragraph below records the earlier scaffold state; the layout notes are
> still useful.

Status: **written, never compiled.** `cargo`/`rustc` exist under
`%USERPROFILE%\.cargo\bin` but are not on PATH, and this machine lacks the
Windows SDK import libraries (`kernel32.lib`), so every link step fails; no code
was compiled or tested. What did run successfully: dependency resolution
(the `Cargo.lock` here resolves `tauri 2.13.0`, `rusqlite 0.43.0`,
`thiserror 2.0.21`, `sha2 0.10.9`) and `cargo fmt --all --check`. Nothing was
installed. The coordinator must run the commands below from a Developer
PowerShell (or after `vcvars64.bat`) on a machine with the MSVC C++ workload and
the Windows SDK.

## Layout

```
workspace/
├─ Cargo.toml                 # workspace, shared deps, lints, release profile
├─ rust-toolchain.toml        # stable + rustfmt + clippy
├─ rustfmt.toml
├─ clippy.toml
├─ .gitignore
├─ crates/
│  ├─ venator-core/           # domain types, traits, errors, Cancel, Progress, telemetry
│  ├─ venator-media/          # FfmpegMedia + MockMedia, EnergyVad + MockVad, MarkdownExport + MockExport
│  ├─ venator-asr/            # WhisperAsr stub + MockAsr
│  ├─ venator-llm/            # LlamaLlm stub + MockLlm
│  ├─ venator-store/          # rusqlite (bundled) + FTS5 schema, migrations, temp-DB tests, MockStore
│  └─ venator-models/         # manifest, SHA-256 verification, load/unload state machine
├─ src-tauri/                 # Tauri 2.13 shell: start_job / cancel_job / Channel<JobEvent>
│  ├─ tauri.conf.json
│  ├─ capabilities/default.json
│  └─ icons/                  # generated placeholder PNG/ICO
└─ ui/                        # React + TypeScript stub (Vite)
   └─ dist/index.html         # placeholder so tauri::generate_context! finds frontendDist
```

## Prerequisites (not installed here)

- Rust stable (Tauri 2.13's plugin docs state Rust >= 1.94; the pure crates only
  need 1.85, which is what `rust-version` declares).
- Windows: MSVC C++ Build Tools + WebView2 (Tauri), and a C compiler for
  `rusqlite`'s `bundled` SQLite.
- Node 20+ only for the UI (`npm`).

## Commands to run

From `E:\venator\.team\work\agent3\workspace`:

```powershell
rustup show
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test                 # pure crates only (default-members)
cargo test --workspace     # also builds src-tauri
cargo build -p venator-app
```

UI (optional for Rust compilation because a placeholder `ui/dist/index.html` exists):

```powershell
npm --prefix ui install
npm --prefix ui run build
npm --prefix ui run dev    # serves http://localhost:1420 for `tauri dev`
```

Tauri dev (the CLI is not installed; `cargo install tauri-cli` would be needed):

```powershell
cargo tauri dev
```

## Assumptions and known gaps

1. **No compilation was possible** (the Windows SDK import libraries are
   missing). `rustfmt` parsed every file cleanly, but expect type/borrow fixes
   on first `cargo check`; the risky spots are the Tauri command macro usage,
   trait-object lifetimes and rusqlite pragmas.
2. **Versions are caret-pinned, not locked by hand:** `tauri = "2.13"` (cannot
   resolve to 3.x), `tauri-build = "2"`, `rusqlite = "0.43"` with `bundled`,
   `thiserror = "2"`, `serde = "1"`, `sha2 = "0.10"`, `tracing = "0.1"`,
   `tracing-subscriber = "0.3"`. The generated `Cargo.lock` pins the exact
   resolved versions; keep it for reproducible builds.
3. **FTS5 is assumed to be enabled by rusqlite's `bundled` feature** (the
   project research verified `SQLITE_ENABLE_FTS5`). If it is not, the store
   tests fail with `no such module: fts5`; the fix is to build SQLite with
   FTS5 enabled (or use a system SQLite that has it).
4. `rusqlite` `bundled` compiles SQLite via `cc`, so a C toolchain is required;
   this is the main non-Tauri native dependency.
5. **`ui/dist/index.html` is a placeholder** committed so
   `tauri::generate_context!()` can embed a frontend without Node. `npm run
   build` replaces it (and `.gitignore` ignores `ui/dist/`).
6. `beforeDevCommand`/`beforeBuildCommand` are intentionally omitted: with
   `ui/` as a sibling of `src-tauri/`, the CLI's working directory is ambiguous.
   `devUrl` points at `http://localhost:1420`; start Vite separately.
7. The app shell wires **mock engines** (`MockMedia`, `MockVad`, `MockAsr`,
   `MockLlm`), an **in-memory SQLite store** and an empty manifest. Real
   adapters are compile-only stubs; data is lost when the app exits until a
   data-directory path is added.
8. The export stage reports progress but does not write a file yet; Markdown and
   plain-text exporters exist in `venator-media`, PDF/DOCX return an error.
9. `src-tauri` is excluded from `default-members` and from the workspace lints
   (Tauri macros may expand to `unsafe` code). Every library crate opts into
   `unsafe_code = "forbid"`.
10. Job ids are process-local counters (`job-1`, `job-2`, ...), not persisted.
11. The search layer quotes every user term for FTS5, so operators such as
    `AND`, `NEAR`, `*` are literal text. There is no prefix matching or ranking
    tuning beyond `bm25`.
12. Store uses one mutex-guarded SQLite connection; fine for the scaffold, but a
    connection-per-worker pool is the next step for real concurrency.
13. Model manifest paths must be relative to a model root; checksums are
    streamed SHA-256. The state machine is
    `Unloaded -> Loading -> Loaded -> Unloading -> Unloaded`, with `Failed`
    recoverable by retrying `begin_load`.
14. `bundle.targets = "all"` will require NSIS/WiX when actually bundling; it
    does not affect `cargo build`/`clippy`/`test`.
15. Icons are generated solid-colour placeholders (256 px ICO + PNGs); replace
    them before shipping. No `.icns` is provided (Windows-only scaffold).
16. No model weights are downloaded, no external services are called, no git
    commits were made, and nothing was written outside
    `E:\venator\.team\work\agent3\`.
