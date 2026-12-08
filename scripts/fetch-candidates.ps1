<#
.SYNOPSIS
    Fetch the LLM candidates listed in manifests/models-candidates.json.

.DESCRIPTION
    Resumable, hash-verified download of the bake-off candidates (Qwen3.5-0.8B and
    Qwen3.5-2B, Q4_K_M). Refuses to run without -Confirm, mirrors the behaviour of
    scripts/download-models.ps1, and never overwrites a file whose hash already matches.

    Nothing is promoted out of the cache directory; that stays a separate, explicit step.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fetch-candidates.ps1 `
        -Confirm -ManifestPath E:\venator\manifests\models-candidates.json `
        -Destination "G:\My Drive\VENATOR\07_MODEL_CACHE"
#>
param(
    [switch]$Confirm,
    [string]$ManifestPath = (Join-Path $PSScriptRoot '..\manifests\models-candidates.json'),
    [string]$Destination = (Join-Path $PSScriptRoot '..\02_MODELS')
)

$ErrorActionPreference = 'Stop'

if (-not $Confirm) {
    Write-Error 'Refusing to download without -Confirm. This fetches ~1.7 GB.'
    exit 2
}

if (-not (Test-Path $ManifestPath)) { Write-Error "manifest not found: $ManifestPath"; exit 2 }
if (-not (Test-Path $Destination)) { New-Item -ItemType Directory -Path $Destination -Force | Out-Null }

$manifest = Get-Content $ManifestPath -Raw | ConvertFrom-Json
$results = @()

foreach ($candidate in $manifest.candidates) {
    $name = $candidate.file
    $target = Join-Path $Destination $name
    $expectedBytes = [int64]$candidate.bytes
    $expectedHash = $candidate.sha256
    $url = "https://huggingface.co/$($candidate.repo)/resolve/main/$name"

    Write-Output "== $($candidate.id) ($($candidate.repo)) =="

    if (Test-Path $target) {
        $have = (Get-Item $target).Length
        if ($have -eq $expectedBytes) {
            $hash = (Get-FileHash $target -Algorithm SHA256).Hash.ToLower()
            if ($hash -eq $expectedHash) {
                Write-Output "  already present and verified -> $target"
                $results += [pscustomobject]@{ Id = $candidate.id; Status = 'cached'; Bytes = $have }
                continue
            }
            Write-Output "  present but hash mismatch; re-downloading"
            Remove-Item $target -Force
        }
        else {
            Write-Output "  resuming: $have / $expectedBytes bytes"
        }
    }

    Write-Output "  downloading $url"
    & curl.exe -L --fail --retry 5 --retry-delay 5 -C - --max-time 14400 -o $target $url
    if ($LASTEXITCODE -ne 0) {
        Write-Error "curl failed with exit $LASTEXITCODE for $name"
        $results += [pscustomobject]@{ Id = $candidate.id; Status = "curl-exit-$LASTEXITCODE"; Bytes = 0 }
        continue
    }

    $size = (Get-Item $target).Length
    if ($size -ne $expectedBytes) {
        Write-Error "size mismatch for $name : got $size, expected $expectedBytes"
        $results += [pscustomobject]@{ Id = $candidate.id; Status = 'size-mismatch'; Bytes = $size }
        continue
    }

    $actual = (Get-FileHash $target -Algorithm SHA256).Hash.ToLower()
    if ($actual -ne $expectedHash) {
        Write-Error "sha256 mismatch for $name : $actual"
        $results += [pscustomobject]@{ Id = $candidate.id; Status = 'sha256-mismatch'; Bytes = $size }
        continue
    }

    Write-Output "  VERIFIED sha256 -> $target"
    $results += [pscustomobject]@{ Id = $candidate.id; Status = 'verified'; Bytes = $size }
}

Write-Output ''
Write-Output '== summary =='
$results | Format-Table -AutoSize | Out-String | Write-Output

if ($results | Where-Object { $_.Status -notin @('verified', 'cached') }) { exit 1 }
exit 0
