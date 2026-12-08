# fetch-books-batch3.ps1 — third wave: additional CC BY open textbooks (verified licence + working PDF endpoint)
$ProgressPreference='SilentlyContinue'
$ErrorActionPreference='Stop'
$UA='Mozilla/5.0 (Windows NT 10.0; Win64; x64) VenatorGrammarFetch/1.0'
$Root='E:\venator\handoff\grammar-books\staging'
$FreeDir=Join-Path $Root 'free_and_open'
New-Item -ItemType Directory -Force -Path $FreeDir | Out-Null

$Books=@(
 @{ Slug='mlckrb_english_grammar_style_handbook'; Title='The MLCKRB (Master List Code Key and Rule Book): An English Grammar & Style Handbook'; Author='Jared Aragona'; Year='n.d. (current online ed.)'; Publisher='Maricopa Open Digital Press'; Url='https://open.maricopa.edu/milkherb/open/download?type=pdf'; Ext='pdf'; Src='Maricopa Open Digital Press (CC BY 4.0)' }
)

function Test-Payload {
  param([string]$Path,[string]$Ext)
  if (-not (Test-Path $Path)) { return @{Ok=$false;Why='file missing'} }
  $len=(Get-Item $Path).Length
  if ($len -lt 50000) { return @{Ok=$false;Why="too small ($len bytes)"} }
  $fs=[System.IO.File]::OpenRead($Path); try { $buf=New-Object byte[] 4; $fs.Read($buf,0,4)|Out-Null } finally { $fs.Dispose() }
  $magic=[System.Text.Encoding]::ASCII.GetString($buf)
  if ($Ext -eq 'pdf' -and -not $magic.StartsWith('%PDF')) { return @{Ok=$false;Why="bad PDF magic '$magic'"} }
  if ($Ext -eq 'epub' -and -not ($magic[0] -eq 0x50 -and $magic[1] -eq 0x4B)) { return @{Ok=$false;Why='bad EPUB magic'} }
  return @{Ok=$true;Why='ok'}
}

$Results=@()
foreach ($b in $Books) {
  $dir=Join-Path $FreeDir $b.Slug; New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $dest=Join-Path $dir ("$($b.Slug).$($b.Ext)")
  Write-Output ("--> "+$b.Slug+"  "+$b.Url)
  $ok=$false
  for ($i=1; $i -le 3 -and -not $ok; $i++) {
    try { Invoke-WebRequest -Uri $b.Url -OutFile $dest -TimeoutSec 900 -UseBasicParsing -Headers @{'User-Agent'=$UA} -MaximumRedirection 10; $ok=$true }
    catch { Write-Output ("    attempt "+$i+" failed: "+$_.Exception.Message); if ($i -lt 3) { Start-Sleep -Seconds (5*$i) } }
  }
  $chk=Test-Payload -Path $dest -Ext $b.Ext
  if ($chk.Ok) {
    $sha=(Get-FileHash $dest -Algorithm SHA256).Hash
    $size=(Get-Item $dest).Length
    Write-Output ("    OK  "+$size+" bytes  sha256="+$sha)
    $Results+=[pscustomobject]@{slug=$b.Slug;status='DOWNLOADED';title=$b.Title;author=$b.Author;year=$b.Year;publisher=$b.Publisher;ext=$b.Ext;size=$size;sha256=$sha;url=$b.Url;src=$b.Src;note=''}
  } else {
    Write-Output ("    FAIL "+$chk.Why)
    $Results+=[pscustomobject]@{slug=$b.Slug;status='DOWNLOAD_FAILED';title=$b.Title;author=$b.Author;year=$b.Year;publisher=$b.Publisher;ext=$b.Ext;size=0;sha256='';url=$b.Url;src=$b.Src;note=$chk.Why}
  }
}
$Results | Export-Csv -Path (Join-Path $Root 'download-results-batch3.csv') -NoTypeInformation -Encoding UTF8
Write-Output ''
$Results | Group-Object status | ForEach-Object { Write-Output ("  "+$_.Name+": "+$_.Count) }
