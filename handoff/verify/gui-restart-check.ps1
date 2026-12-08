# gui-restart-check.ps1
# Real-desktop check: launches the release binary against an ISOLATED data
# directory (LOCALAPPDATA override), verifies the window/webview comes up,
# seeds rows, relaunches, and verifies the rows survived the restart.
# The user's real %LOCALAPPDATA%\Venator database is never touched.
$ErrorActionPreference = 'Stop'
$exe = 'E:\venator\target\release\venator.exe'
if (-not (Test-Path $exe)) { throw "missing $exe" }

$root     = Join-Path $env:TEMP ("venator-gui-check-" + [guid]::NewGuid().ToString('N').Substring(0,8))
$appData  = Join-Path $root 'AppData'
$dbPath   = Join-Path $appData 'Venator\venator.db'
New-Item -ItemType Directory -Force -Path $appData | Out-Null
Write-Output ("isolated LOCALAPPDATA = " + $appData)

function Start-App {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.UseShellExecute = $false
    $psi.EnvironmentVariables['LOCALAPPDATA'] = $appData
    $psi.WorkingDirectory = 'E:\venator'
    return [System.Diagnostics.Process]::Start($psi)
}

function Describe-Run($proc, $label) {
    Start-Sleep -Seconds 8
    $alive = -not $proc.HasExited
    $proc.Refresh()
    $title = ''
    try { $title = $proc.MainWindowTitle } catch {}
    $handle = 0
    try { $handle = $proc.MainWindowHandle.ToInt64() } catch {}
    # WebView2 child processes prove the embedded browser actually initialised.
    $wv = @(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" -ErrorAction SilentlyContinue |
            Where-Object { $_.ParentProcessId -eq $proc.Id -or $_.CommandLine -like "*$appData*" })
    Write-Output ("[" + $label + "] alive=" + $alive + " pid=" + $proc.Id +
                  " windowHandle=" + $handle + " title='" + $title + "' webview2Children=" + $wv.Count)
    return @{ Alive = $alive; Handle = $handle; Title = $title; Webview = $wv.Count }
}

# ---------- run 1: cold start creates the database ----------
$p1 = Start-App
$r1 = Describe-Run $p1 'run1 cold start'
if (-not $p1.HasExited) { $p1.Kill(); $p1.WaitForExit(10000) | Out-Null }
Write-Output ("[run1] db created = " + (Test-Path $dbPath))

# ---------- seed rows through SQLite (same file the app just created) ----------
$py = @'
import sqlite3, sys, json
db = sys.argv[1]
mode = sys.argv[2]
con = sqlite3.connect(db)
cur = con.cursor()
NOW = 1780000000000
if mode == "seed":
    cur.execute("INSERT INTO courses (title,description,created_at,updated_at) VALUES (?,?,?,?)",
                ("Restart Test Course", "persistence probe", NOW, NOW))
    cid = cur.lastrowid
    cur.execute("INSERT INTO notes (title,body,created_at,updated_at) VALUES (?,?,?,?)",
                ("Restart Note", "body survives restart", NOW, NOW))
    nid = cur.lastrowid
    cur.execute("INSERT INTO lessons (course_id,title,source_kind,source_uri,source_title,status,note_id,error,progress_pct,created_at,updated_at,section_id,position) "
                "VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (cid, "Restart Lesson", "local_file", "C:/media/restart.mp4", None, "ready", nid, None, 100, NOW, NOW, None, 0))
    lid = cur.lastrowid
    cur.execute("INSERT INTO lesson_progress (lesson_id,completed,last_score,notes,updated_at) VALUES (?,?,?,?,?)",
                (lid, 1, None, "done", NOW))
    cur.execute("INSERT INTO study_items (lesson_id,course_id,kind,front,back,options,answer,provenance,status,created_at,updated_at) "
                "VALUES (?,?,?,?,?,?,?,?,?,?,?)",
                (lid, cid, "flashcard", "Q survives?", "A yes", "[]", "", "user_provided", "active", NOW, NOW))
    con.commit()
con.close()
con = sqlite3.connect(db)
cur = con.cursor()
out = {"user_version": cur.execute("pragma user_version").fetchone()[0]}
for t in ("courses","lessons","notes","study_items","lesson_progress"):
    out[t] = cur.execute(f"select count(*) from {t}").fetchone()[0]
out["lesson_progress_pct"] = cur.execute("select progress_pct from lessons").fetchall()
con.close()
print(json.dumps(out))
'@
$pyFile = Join-Path $root 'dbprobe.py'
Set-Content -Path $pyFile -Value $py -Encoding UTF8

Write-Output ("[seed] " + (python $pyFile $dbPath seed))

# ---------- run 2: restart, rows must still be there ----------
$p2 = Start-App
$r2 = Describe-Run $p2 'run2 restart'
if (-not $p2.HasExited) { $p2.Kill(); $p2.WaitForExit(10000) | Out-Null }
Write-Output ("[after restart] " + (python $pyFile $dbPath read))

# ---------- verdict ----------
$pass = ($r1.Alive -and $r2.Alive -and $r2.Handle -ne 0 -and $r1.Webview -ge 1)
Write-Output ("WINDOW_OK=" + $pass)
Write-Output ("KEEP_DIR=" + $root)
