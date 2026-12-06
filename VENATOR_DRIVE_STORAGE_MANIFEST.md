# VENATOR — Drive Storage Manifest

**Generated:** 2026-12-07 · **Owner:** coordinator
**Source of truth for the directory tree.** Verified by filesystem inspection, not assumed.

---

## 1. Discovered mounts

| Mount | Contents | Verdict |
|---|---|---|
| `G:\My Drive` | Full personal Drive: `Colab Notebooks`, `medical_ai_project`, `lifeguard_datasets`, `Usus_Linguae*`, many documents | **PRIMARY** — this is the populated account |
| `H:\My Drive` | Sparse: `UsusLinguae_Haru`, `Colab Notebooks`, two `.lnk` files | secondary account, **not used** |
| `E:\venator` | git repo, active development tree | **active source only** |
| `E:\` | 465.8 GB NTFS, **84.3 GB free** | local scratch / build target (not used for storage layout) |

Both Drive mounts report **106.3 GB free**. Drive for desktop presents a *streamed* filesystem (`DriveType` is not a local fixed volume), which matters:

> **Policy:** never place a git working tree, `target/`, or any high-frequency build directory on Drive. Google Drive is for cold artifacts only.

---

## 2. Created structure (additive, nothing deleted)

Root: `G:\My Drive\VENATOR`

| Folder | Purpose | Content policy |
|---|---|---|
| `01_SOURCE` | Release source tarballs / source archives | small, pinned versions |
| `02_MODELS` | Final, verified model files | checksum-recorded |
| `03_DATASETS` | Audio/video test corpora | license-cleared only |
| `04_OPEN_SOURCE_FORKS` | Notes + mirrors of forked repos | no live git trees |
| `05_REFERENCE_REPOSITORIES` | Read-only reference clones | no builds |
| `06_OPEN_SOURCE_ARCHIVES` | `.zip`/`.tar.gz` upstream releases | immutable |
| `07_MODEL_CACHE` | Download target, hash-verified | staging + final |
| `08_BACKUPS` | Project snapshots | dated |
| `09_LICENSES` | License texts, third-party notices | authoritative |
| `10_MANIFESTS` | JSON manifests + checksums | generated |
| `11_RESEARCH` | All research reports | append-only |
| `12_DOWNLOAD_STAGING` | Temporary downloads | cleaned after verify |

**Verification performed:** root exists, all 12 subfolders exist, write test succeeded (`12_DOWNLOAD_STAGING\.write-test` created and removed).

**Research archived:** the four prior research documents were copied to `11_RESEARCH` (4 files, 39,581 bytes total). Originals untouched in `E:\venator`.

---

## 3. Capacity plan

| Item | Size | Destination |
|---|---|---|
| whisper-large-v3-turbo q5_0 | 574,041,195 B (547 MiB) | `07_MODEL_CACHE` → `02_MODELS` |
| Qwen2.5-1.5B-Instruct q4_0 | 1,066,227,232 B (1.0 GiB) | `07_MODEL_CACHE` → `02_MODELS` |
| ffmpeg LGPL win64 | ~100 MB | `07_MODEL_CACHE\ffmpeg` |
| Source archives + reference clones | est. 1–3 GB | `01_SOURCE` / `05_REFERENCE_REPOSITORIES` |
| **Total planned** | **≈ 4.5 GB** | of 106.3 GB free — 4.2% |

---

## 4. Rules enforced

1. **Nothing is written to Drive until its purpose is documented.** No speculative bulk copies.
2. **Checksum before promotion.** Files land in `12_DOWNLOAD_STAGING`, are hashed, then moved to `07_MODEL_CACHE` and finally `02_MODELS`.
3. **Streamed files are not trustworthy until materialised.** Before any build or inference, confirm the file is locally available (`Get-Item` size matches, and a full read completes), because Drive may serve a placeholder.
4. **Active development stays on `E:`.** Drive holds cold copies only.
5. **No git operations on Drive.** Remotes are configured in `E:\venator`.

---

## 5. Open items

- Confirm whether `G:` and `H:` are the same Google account mounted twice or two accounts. `H:` has different content, so they are **different accounts**; only `G:` is used.
- No Drive quota issue: 106.3 GB free against ≈4.5 GB planned.
- `01_SOURCE` and `03_DATASETS` remain empty pending the acquisition manifest.
