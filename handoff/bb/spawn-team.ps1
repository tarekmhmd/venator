<#
  VENATOR - spawn the five bb seats.
  SAFE BY DEFAULT: prints the commands. Nothing is spawned unless -Apply is passed.

  Usage (execution policy blocks plain .ps1 on this machine):
    powershell -NoProfile -ExecutionPolicy Bypass -File .\spawn-team.ps1
    powershell -NoProfile -ExecutionPolicy Bypass -File .\spawn-team.ps1 -Apply
    powershell -NoProfile -ExecutionPolicy Bypass -File .\spawn-team.ps1 -Apply -WithAuditor
#>
[CmdletBinding()]
param(
  [switch]$Apply,
  [switch]$WithAuditor
)

$ErrorActionPreference = "Stop"
$bb      = "C:\Users\tarek\.bb\bin\bb.cmd"
$proj    = "proj_up3h5r5t39"
$ws      = "E:\venator"
$prompts = Join-Path $ws "handoff\bb\prompts"

if (-not (Test-Path $bb))      { throw "bb not found at $bb" }
if (-not (Test-Path $prompts)) { throw "prompt dir not found at $prompts" }

$seats = @(
  @{ title = "VENATOR - A - requirements"; model = "opencode/nemotron-3.5-lightning-free"; file = "agent-a.md" },
  @{ title = "VENATOR - B - models";       model = "opencode/mimo-v2.6-flash-free";          file = "agent-b.md" },
  @{ title = "VENATOR - C - runtime";      model = "opencode/flint-40b-free";                file = "agent-c.md" },
  @{ title = "VENATOR - D - reuse";        model = "opencode/iceman-free";                   file = "agent-d.md" }
)

function Show-Cmd([string]$label, [string[]]$argv) {
  Write-Host ""
  Write-Host "# $label"
  Write-Host ("& `"$bb`" " + ($argv -join " "))
}

$coordArgs = @(
  "thread","spawn","--project",$proj,"--environment",$ws,
  "--provider","acp-opencode","--model","opencode/deepseek-v4.1-flash-free",
  "--reasoning-level","high","--permission-mode","accept-edits",
  "--title","VENATOR - Coordinator",
  "--prompt-file",(Join-Path $prompts "coordinator.md"),"--json"
)

if (-not $Apply) {
  Show-Cmd "coordinator" $coordArgs
  foreach ($s in $seats) {
    Show-Cmd $s.title @(
      "thread","spawn","--project",$proj,"--environment",$ws,
      "--provider","acp-opencode","--model",$s.model,
      "--permission-mode","accept-edits",
      "--parent-thread","<COORDINATOR_THREAD_ID>",
      "--title",$s.title,
      "--prompt-file",(Join-Path $prompts $s.file),"--json"
    )
  }
  if ($WithAuditor) {
    Show-Cmd "auditor" @(
      "thread","spawn","--project",$proj,"--environment",$ws,
      "--provider","acp-opencode","--model","opencode/nemotron-3.5-super-vl-free",
      "--permission-mode","accept-edits","--parent-thread","<COORDINATOR_THREAD_ID>",
      "--title","VENATOR - E - audit",
      "--prompt-file",(Join-Path $prompts "auditor.md"),"--json"
    )
  }
  Write-Host ""
  Write-Host "Dry run only. Re-run with -Apply to spawn."
  exit 0
}

if ($env:BB_PROJECT_ID -ne $proj) { $env:BB_PROJECT_ID = $proj }

Write-Host "Spawning coordinator..."
$coordJson = (& $bb @coordArgs) -join "`n"
if ($LASTEXITCODE -ne 0) { throw "coordinator spawn failed: $coordJson" }
$coord = ($coordJson | ConvertFrom-Json)
$coordId = $coord.id
if (-not $coordId) { throw "no thread id returned: $coordJson" }
Write-Host "Coordinator: $coordId"

foreach ($s in $seats) {
  Write-Host "Spawning $($s.title)..."
  $argv = @(
    "thread","spawn","--project",$proj,"--environment",$ws,
    "--provider","acp-opencode","--model",$s.model,
    "--permission-mode","accept-edits",
    "--parent-thread",$coordId,
    "--title",$s.title,
    "--prompt-file",(Join-Path $prompts $s.file),"--json"
  )
  & $bb @argv
  if ($LASTEXITCODE -ne 0) { Write-Warning "spawn failed for $($s.title)" }
}

if ($WithAuditor) {
  Write-Host "Spawning auditor..."
  & $bb thread spawn --project $proj --environment $ws `
    --provider acp-opencode --model "opencode/nemotron-3.5-super-vl-free" `
    --permission-mode accept-edits --parent-thread $coordId `
    --title "VENATOR - E - audit" `
    --prompt-file (Join-Path $prompts "auditor.md") --json
}

Write-Host ""
Write-Host "Done. Verify with:"
Write-Host "  & `"$bb`" thread list --project $proj --json"
Write-Host "Coordinator id: $coordId"
