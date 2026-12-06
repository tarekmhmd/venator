<#
.SYNOPSIS
  Project Venator — model downloader with SHA256 verification and resume.
.DESCRIPTION
  Downloads the models listed in E:\venator\manifests\models.json to
  G:\My Drive\VENATOR\07_MODEL_CACHE, verifies SHA256 (Hugging Face LFS oid),
  supports HTTP Range resume, and REFUSES to run without -Confirm:$true.
  Does not install anything. Does not run unless explicitly confirmed.
.EXAMPLE
  .\download-models.ps1 -Confirm:$true
  .\download-models.ps1 -Confirm:$true -Only qwen2.5-1.5b-instruct-q4_0
#>
[CmdletBinding(SupportsShouldProcess = $false)]
param(
    [switch]$Confirm,
    [string]$ManifestPath = "$PSScriptRoot\..\manifests\models.json",
    [string]$Destination = "G:\My Drive\VENATOR\07_MODEL_CACHE",
    [string[]]$Only = @()
)

$ErrorActionPreference = 'Stop'

if (-not $Confirm) {
    Write-Error "Refusing to run: pass -Confirm:`$true to download models (e.g. .\download-models.ps1 -Confirm:`$true)."
    exit 2
}

if (-not (Test-Path -LiteralPath $ManifestPath)) {
    Write-Error "Manifest not found: $ManifestPath"
    exit 1
}
New-Item -ItemType Directory -Force -Path $Destination | Out-Null

$manifest = Get-Content -LiteralPath $ManifestPath -Raw | ConvertFrom-Json
$targets = @($manifest.models)
if ($Only.Count -gt 0) {
    $targets = $targets | Where-Object { $Only -contains $_.id }
}
if (-not $targets -or $targets.Count -eq 0) {
    Write-Error "No models matched. Check manifest ids."
    exit 1
}

function Get-FileSha256([string]$Path) {
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLower()
}

$failures = @()
foreach ($m in $targets) {
    $outFile = Join-Path $Destination $m.file
    $expected = ([string]$m.sha256).ToLower()
    $bytes = [int64]$m.bytes

    Write-Host ("== {0} ({1}) ==" -f $m.id, $m.repo)

    # Already present and valid? Skip.
    if (Test-Path -LiteralPath $outFile) {
        $size = (Get-Item -LiteralPath $outFile).Length
        if ($size -eq $bytes) {
            $hash = Get-FileSha256 $outFile
            if ($hash -eq $expected) {
                Write-Host "  OK (already present, sha256 match): $outFile"
                continue
            }
            Write-Warning "  Hash mismatch on existing file — re-downloading."
            Remove-Item -LiteralPath $outFile -Force
        }
        elseif ($size -gt $bytes) {
            Write-Warning "  Existing file larger than expected — deleting."
            Remove-Item -LiteralPath $outFile -Force
        }
        # else: partial file -> resume below
    }

    $url = $m.url
    if (-not $url) { $url = "https://huggingface.co/$($m.repo)/resolve/main/$($m.file)" }

    $partFile = "$outFile.part"
    $attempt = 0
    $ok = $false
    while ($attempt -lt 5 -and -not $ok) {
        $attempt++
        $existing = 0
        if (Test-Path -LiteralPath $partFile) {
            $existing = (Get-Item -LiteralPath $partFile).Length
            if ($existing -gt $bytes) { Remove-Item -LiteralPath $partFile -Force; $existing = 0 }
        }
        if ($existing -eq $bytes) {
            $hash = Get-FileSha256 $partFile
            if ($hash -eq $expected) {
                Move-Item -LiteralPath $partFile -Destination $outFile -Force
                $ok = $true; break
            }
            Remove-Item -LiteralPath $partFile -Force; $existing = 0
        }
        try {
            if ($existing -gt 0) {
                Write-Host "  Resuming at $existing / $bytes bytes (attempt $attempt)..."
                $req = [System.Net.HttpWebRequest]::Create($url)
                $req.Method = 'GET'
                $req.AddRange($existing)
                $req.Timeout = 60000
                $req.UserAgent = 'venator-download/1.0'
                $resp = $req.GetResponse()
                $stream = $resp.GetResponseStream()
                $fs = [System.IO.File]::Open($partFile, [System.IO.FileMode]::Append)
            }
            else {
                Write-Host "  Downloading from $url (attempt $attempt)..."
                $tmp = Invoke-WebRequest -Uri $url -OutFile $partFile -PassThru -UseBasicParsing
                $fs = $null; $stream = $null
            }
            if ($stream) {
                $buffer = New-Object byte[] 1048576
                $total = $existing
                while (($read = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
                    $fs.Write($buffer, 0, $read)
                    $total += $read
                    if ($total % 104857600 -lt $read) {
                        Write-Host ("  {0:N1} / {1:N1} MB" -f ($total/1MB), ($bytes/1MB))
                    }
                }
                $fs.Close(); $stream.Close(); $resp.Close()
            }
            $finalSize = (Get-Item -LiteralPath $partFile).Length
            if ($finalSize -ne $bytes) {
                throw "Size mismatch: got $finalSize, expected $bytes (will resume)."
            }
            $hash = Get-FileSha256 $partFile
            if ($hash -ne $expected) {
                throw "SHA256 mismatch: got $hash, expected $expected"
            }
            Move-Item -LiteralPath $partFile -Destination $outFile -Force
            $ok = $true
            Write-Host "  VERIFIED sha256 OK -> $outFile"
        }
        catch {
            Write-Warning "  Attempt $attempt failed: $($_.Exception.Message)"
            if ($fs) { try { $fs.Close() } catch {} }
            if ($stream) { try { $stream.Close() } catch {} }
            Start-Sleep -Seconds ([Math]::Min(30, 5 * $attempt))
        }
    }
    if (-not $ok) { $failures += $m.id }
}

if ($failures.Count -gt 0) {
    Write-Warning ("FAILED: " + ($failures -join ', '))
    exit 1
}
Write-Host "All requested models downloaded and verified."
exit 0
