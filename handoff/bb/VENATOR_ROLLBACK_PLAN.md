# VENATOR — Rollback Plan (bb → T3 / OpenCode)

Rollback is cheap because the migration was **additive**. Nothing was replaced,
renamed, moved or deleted. T3 Code and OpenCode were never stopped.

---

## 1. What the migration actually changed

| Change | Type | Reversible by |
|---|---|---|
| `E:\venator\.bb\AGENTS.md` | new file | delete it (no other effect) |
| `E:\venator\handoff\bb\**` | new files | delete the directory |
| `bb` project `proj_up3h5r5t39` | new registry row | remove via bb UI/CLI, or ignore |
| bb threads (validation only) | new thread | archive/delete with approval |
| `.team/`, `crates/`, `src-tauri/`, `manifests/`, `scripts/` | **unchanged** | — |
| Git: branch, HEAD, remotes, worktrees, stashes | **unchanged** | — |
| T3 `statev2.sqlite`, OpenCode data | **read-only access** | — |
| Models on `G:\My Drive` | untouched | — |

No `.bb/AGENTS.md` exists in Git history; it is untracked. Removing it restores
the pre-migration workspace exactly.

---

## 2. When to roll back

- bb cannot start a turn on `acp-opencode` and a retry fails.
- A bb thread corrupts or deletes workspace files (none has).
- The owner decides the migration is not wanted.

Do **not** roll back because of a single provider error — check
`bb provider list`, then retry once with the same explicit model.

---

## 3. Rollback steps (5 minutes)

### 3.1 Stop using bb for work

Do not kill the bb server unless the owner asks. Simply stop creating threads.

### 3.2 Confirm T3 and OpenCode are still alive

```powershell
Get-Process | Where-Object { $_.ProcessName -match 'bb|opencode|T3|Code' } |
  Select-Object ProcessName, Id
Get-NetTCPConnection -State Listen |
  Where-Object { $_.LocalPort -in 3773,28894,55555,38886 } |
  Select-Object LocalAddress, LocalPort, OwningProcess
```

Expected: T3 on `3773`, opencode on `28894` / `55555`. If they were closed at
some point, start T3 Code (Beta) and `opencode` normally — no config was
changed, so they come back as before.

### 3.3 Reopen the original T3 project

Use the T3 Code (Beta) window. The project is the existing `E:\venator` checkout;
T3 state is intact in `C:\Users\tarek\.t3\userdata\statev2.sqlite`.

### 3.4 Remove bb-only artefacts (optional)

Only with owner approval:

```powershell
Remove-Item "E:\venator\.bb" -Recurse -Force          # removes AGENTS.md only
Remove-Item "E:\venator\handoff\bb" -Recurse -Force   # removes migration records
```

Do **not** remove `handoff/` wholesale if other handoff material exists.

### 3.5 Restore untracked work if it was disturbed

The byte-exact copy is `handoff/bb/checkpoint/untracked-work-2026-12-07.zip`,
containing `venator-notes/` and `fetch-candidates.ps1`. Extract into a scratch
directory first, compare, then copy missing files — never unzip over the live
tree blindly.

### 3.6 Verify

```powershell
cd E:\venator
git status --porcelain=v1
git rev-parse HEAD
```

Expected HEAD: `68bbdcb4ca6aae94b45246013cd1ec1c1fbeef83`, branch `master`.
Untracked items after full rollback: `crates/venator-notes/`,
`scripts/fetch-candidates.ps1` (the original pre-migration state).

---

## 4. What rollback must never do

- Force-push, reset, clean, stash-drop, or rewrite history.
- Delete branches, worktrees, or the T3/OpenCode data directories.
- Delete model files from Google Drive.
- Kill the T3 or OpenCode processes as a "cleanup".

---

## 5. Worst case

If the working tree were lost entirely, recovery is:

1. `git clone https://github.com/tarekmhmd/venator.git` at `68bbdcb`.
2. Unzip `handoff/bb/checkpoint/untracked-work-2026-12-07.zip` into the clone.
3. Copy back `handoff/bb/` from any surviving copy.

Everything else in the repo is committed at `68bbdcb` and pushed to
`origin/master`, so nothing else can be lost.
