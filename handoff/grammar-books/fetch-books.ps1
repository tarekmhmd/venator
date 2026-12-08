# fetch-books.ps1
# Downloads legally free (public-domain) British English grammar books
# from Project Gutenberg and Internet Archive, verifies each file, and
# records SHA-256. No account credentials, no borrowing bypass.
$ProgressPreference = 'SilentlyContinue'
$ErrorActionPreference = 'Stop'
$UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) VenatorGrammarFetch/1.0'

$Root    = 'E:\venator\handoff\grammar-books\staging'
$FreeDir = Join-Path $Root 'free_and_open'
New-Item -ItemType Directory -Force -Path $FreeDir | Out-Null

# slug, title, author, edition/year, publisher, url, ext
$Books = @(
  @{ Slug='the_kings_english'; Title="The King's English"; Author='H. W. Fowler and F. G. Fowler'; Year='1906 (3rd ed. 1931)'; Publisher='Oxford: Clarendon Press'; Url='https://www.gutenberg.org/ebooks/75439.epub3.images'; Ext='epub'; Src='Project Gutenberg #75439' },
  @{ Slug='lowth_short_introduction'; Title='A Short Introduction to English Grammar: With Critical Notes'; Author='Robert Lowth'; Year='1762'; Publisher='London: A. Millar / R. and J. Dodsley'; Url='https://www.gutenberg.org/ebooks/72554.epub3.images'; Ext='epub'; Src='Project Gutenberg #72554' },
  @{ Slug='johnson_grammar_english_tongue'; Title='A Grammar of the English Tongue'; Author='Samuel Johnson'; Year='1755'; Publisher='London'; Url='https://www.gutenberg.org/ebooks/15097.epub3.images'; Ext='epub'; Src='Project Gutenberg #15097' },
  @{ Slug='cobbett_grammar_english_language'; Title='A Grammar of the English Language, in a Series of Letters'; Author='William Cobbett'; Year='1829'; Publisher='London: William Cobbett'; Url='https://archive.org/download/grammarofenglis00cobbuoft/grammarofenglis00cobbuoft.pdf'; Ext='pdf'; Src='Internet Archive grammarofenglis00cobbuoft' },
  @{ Slug='sweet_short_historical_grammar'; Title='A Short Historical English Grammar'; Author='Henry Sweet'; Year='1892'; Publisher='Oxford: Clarendon Press'; Url='https://archive.org/download/shorthistoricale00sweeuoft/shorthistoricale00sweeuoft.pdf'; Ext='pdf'; Src='Internet Archive shorthistoricale00sweeuoft' },
  @{ Slug='nesfield_manual_english_grammar'; Title='Manual of English Grammar and Composition'; Author='J. C. Nesfield'; Year='1907'; Publisher='London: Macmillan'; Url='https://archive.org/download/in.ernet.dli.2015.44179/2015.44179.Manual-Of-English-Grammar-And-Composition.pdf'; Ext='pdf'; Src='Internet Archive in.ernet.dli.2015.44179' },
  @{ Slug='notting_hill_summary_grammar'; Title='Summary of English Grammar, Compiled for the Use of Notting Hill High School'; Author='Notting Hill High School (anon.)'; Year='1885'; Publisher='London'; Url='https://archive.org/download/summaryenglishg00gramgoog/summaryenglishg00gramgoog.pdf'; Ext='pdf'; Src='Internet Archive summaryenglishg00gramgoog' },
  @{ Slug='murray_english_grammar_simplified'; Title="Murray's English Grammar Simplified"; Author='Lindley Murray; rev. Allen Fisk'; Year='1822'; Publisher='New York: F. Adancourt'; Url='https://archive.org/download/murraysenglishg00murrgoog/murraysenglishg00murrgoog.pdf'; Ext='pdf'; Src='Internet Archive murraysenglishg00murrgoog' },
  @{ Slug='brown_grammar_of_english_grammars'; Title='The Grammar of English Grammars'; Author='Goold Brown'; Year='1851'; Publisher='New York: Samuel S. and William Wood'; Url='https://www.gutenberg.org/ebooks/11615.epub3.images'; Ext='epub'; Src='Project Gutenberg #11615' },
  @{ Slug='leigh_comic_english_grammar'; Title='The Comic English Grammar: A New and Facetious Introduction to the English Tongue'; Author='Percival Leigh'; Year='1840'; Publisher='London: Richard Bentley'; Url='https://www.gutenberg.org/ebooks/44802.epub3.images'; Ext='epub'; Src='Project Gutenberg #44802' },
  @{ Slug='nesbitt_grammar_land'; Title='Grammar-Land; or, Grammar in Fun for the Children of Schoolroom-shire'; Author='M. L. Nesbitt'; Year='1877'; Publisher='London: Henry Holt'; Url='https://www.gutenberg.org/ebooks/66712.epub3.images'; Ext='epub'; Src='Project Gutenberg #66712' },
  @{ Slug='jespersen_modern_english_grammar'; Title='A Modern English Grammar on Historical Principles (Part I: Sounds and Spellings)'; Author='Otto Jespersen'; Year='1909'; Publisher='Heidelberg: Carl Winter'; Url='https://archive.org/download/modernenglishgra06jesp/modernenglishgra06jesp.pdf'; Ext='pdf'; Src='Internet Archive modernenglishgra06jesp' }
)

function Test-Payload {
  param([string]$Path, [string]$Ext)
  if (-not (Test-Path $Path)) { return @{ Ok=$false; Why='file missing' } }
  $len = (Get-Item $Path).Length
  if ($len -lt 50000) { return @{ Ok=$false; Why="too small ($len bytes)" } }
  $fs = [System.IO.File]::OpenRead($Path)
  try {
    $buf = New-Object byte[] 4
    $fs.Read($buf, 0, 4) | Out-Null
  } finally { $fs.Dispose() }
  $magic = [System.Text.Encoding]::ASCII.GetString($buf)
  if ($Ext -eq 'pdf' -and -not $magic.StartsWith('%PDF')) {
    return @{ Ok=$false; Why="bad PDF magic '$magic'" }
  }
  if ($Ext -eq 'epub' -and -not ($magic[0] -eq 0x50 -and $magic[1] -eq 0x4B)) {
    return @{ Ok=$false; Why='bad EPUB magic (not a zip)' }
  }
  return @{ Ok=$true; Why='ok'; Size=$len }
}

$Results = @()
foreach ($b in $Books) {
  $dir = Join-Path $FreeDir $b.Slug
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $name = "$($b.Slug).$($b.Ext)"
  $dest = Join-Path $dir $name

  Write-Output ("--> " + $b.Slug + "  " + $b.Url)
  $attempt = 0
  $done = $false
  while ($attempt -lt 3 -and -not $done) {
    $attempt++
    try {
      Invoke-WebRequest -Uri $b.Url -OutFile $dest -TimeoutSec 900 -UseBasicParsing `
        -Headers @{ 'User-Agent' = $UA } -MaximumRedirection 10
      $done = $true
    } catch {
      Write-Output ("    attempt " + $attempt + " failed: " + $_.Exception.Message)
      if ($attempt -ge 3) { break }
      Start-Sleep -Seconds (5 * $attempt)
    }
  }

  $chk = Test-Payload -Path $dest -Ext $b.Ext
  if ($chk.Ok) {
    $sha  = (Get-FileHash -Path $dest -Algorithm SHA256).Hash
    $size = (Get-Item $dest).Length
    Write-Output ("    OK  " + $size + " bytes  sha256=" + $sha)
    $Results += [pscustomobject]@{
      slug=$b.Slug; status='DOWNLOADED'; title=$b.Title; author=$b.Author
      year=$b.Year; publisher=$b.Publisher; ext=$b.Ext; size=$size
      sha256=$sha; url=$b.Url; src=$b.Src; note=''
    }
  } else {
    Write-Output ("    FAIL " + $chk.Why)
    $Results += [pscustomobject]@{
      slug=$b.Slug; status='DOWNLOAD_FAILED'; title=$b.Title; author=$b.Author
      year=$b.Year; publisher=$b.Publisher; ext=$b.Ext; size=0
      sha256=''; url=$b.Url; src=$b.Src; note=$chk.Why
    }
  }
}

$Results | Export-Csv -Path (Join-Path $Root 'download-results.csv') -NoTypeInformation -Encoding UTF8
Write-Output ''
Write-Output '=== SUMMARY ==='
$Results | Group-Object status | ForEach-Object { Write-Output ("  " + $_.Name + ": " + $_.Count) }
$Results | Where-Object status -ne 'DOWNLOADED' | ForEach-Object { Write-Output ("  FAILED " + $_.slug + " -- " + $_.note) }
