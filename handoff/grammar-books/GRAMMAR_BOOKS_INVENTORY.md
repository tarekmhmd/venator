# British English Grammar Books — Inventory

Free / openly licensed English grammar books collected for the BRITISH dataset.
Compiled 2026-12-08. Nothing in this folder is pirated: every file is public
domain, Creative Commons licensed, or otherwise free to redistribute. No
file was obtained by bypassing lending/paywall controls.

- **Mirror root (Google Drive):** `G:\My Drive\BRITISH\datasets\dictionaries\grammar_books\`
- **Local staging copy:** `E:\venator\handoff\grammar-books\staging\`
- **Books:** 18 (17 public-domain + 1 CC BY)
- **Total bytes (18 books):** 270,328,175
- **Verification:** every file's byte size and SHA-256 match the download
  manifests (`download-results*.csv`); all 18 open cleanly (EPUB: `mimetype` +
  `META-INF/container.xml` present; PDF: `%PDF` header + non-zero page count).

## Layout

```
grammar_books/
├── GRAMMAR_BOOKS_INVENTORY.md          <- this file
├── download-results.csv                <- batch 1 manifest
├── download-results-batch2.csv         <- batch 2 manifest
├── download-results-batch3.csv         <- batch 3 manifest (this run)
├── fetch-books.ps1                     <- idempotent fetch script, batch 1
├── fetch-books-batch2.ps1              <- idempotent fetch script, batch 2
├── fetch-books-batch3.ps1              <- idempotent fetch script, batch 3
└── free_and_open/
    └── <slug>/<slug>.<ext>             <- one folder per book
```

## Labels

| Label | Meaning |
|---|---|
| `DOWNLOADED` | Verified file present in this folder |
| `ALREADY_AVAILABLE` | Was already present before this collection run |
| `NOT_FOUND` | No legally free full-text copy exists (or none could be verified) |
| `DOWNLOAD_FAILED` | A source existed but the file could not be retrieved/validated |

## Downloaded books

| Label | Slug | Title | Author | Edition / year | Publisher | Language variety | Format | Size (bytes) | SHA-256 | Source URL | IA / PG identifier | Licence / access status |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `DOWNLOADED` | `the_kings_english` | The King's English | H. W. Fowler and F. G. Fowler | 1906 (3rd ed. 1931) | Oxford: Clarendon Press | British English | EPUB | 606459 | `23A5D1BDA15F52D009524AECF5871D8FF05A512D23AD09106962283DC11E20A4` | https://www.gutenberg.org/ebooks/75439.epub3.images | Project Gutenberg #75439 | Public domain (UK/US); PG terms of use |
| `DOWNLOADED` | `lowth_short_introduction` | A Short Introduction to English Grammar: With Critical Notes | Robert Lowth | 1762 | London: A. Millar / R. and J. Dodsley | British English | EPUB | 325478 | `5FE51AFDE6C6E11A362E0D973EF77E04B5699597CBB85A9B6369A27934B20BBA` | https://www.gutenberg.org/ebooks/72554.epub3.images | Project Gutenberg #72554 | Public domain; PG terms of use |
| `DOWNLOADED` | `johnson_grammar_english_tongue` | A Grammar of the English Tongue | Samuel Johnson | 1755 | London | British English | EPUB | 130622 | `51C3277497B1482F34CEEF80C8EFD930804DCF24533A94233C0A85EDB2DE5976` | https://www.gutenberg.org/ebooks/15097.epub3.images | Project Gutenberg #15097 | Public domain; PG terms of use |
| `DOWNLOADED` | `cobbett_grammar_english_language` | A Grammar of the English Language, in a Series of Letters | William Cobbett | 1829 | London: William Cobbett | British English | PDF | 11389905 | `D38EEB3983B0B6088E885C3372C84F0E26AB5D2CB77E12B00F51ACEF37082890` | https://archive.org/download/grammarofenglis00cobbuoft/grammarofenglis00cobbuoft.pdf | Internet Archive `grammarofenglis00cobbuoft` | Public domain (pre-1929 scan); IA full download |
| `DOWNLOADED` | `sweet_short_historical_grammar` | A Short Historical English Grammar | Henry Sweet | 1892 | Oxford: Clarendon Press | British English | PDF | 10367552 | `0E650F81695A27CBCBD366DCA3F1E79870CF9649203CFCFE463E2EF11BD2F2F6` | https://archive.org/download/shorthistoricale00sweeuoft/shorthistoricale00sweeuoft.pdf | Internet Archive `shorthistoricale00sweeuoft` | Public domain; IA full download |
| `DOWNLOADED` | `nesfield_manual_english_grammar` | Manual of English Grammar and Composition | J. C. Nesfield | 1907 | London: Macmillan | British English | PDF | 30452715 | `A67EC2E567E03425BD15C4D25E3970B90DB4DE6968D9648268D9B5B4878F6B09` | https://archive.org/download/in.ernet.dli.2015.44179/2015.44179.Manual-Of-English-Grammar-And-Composition.pdf | Internet Archive `in.ernet.dli.2015.44179` | Public domain; IA full download |
| `DOWNLOADED` | `notting_hill_summary_grammar` | Summary of English Grammar, Compiled for the Use of Notting Hill High School | Notting Hill High School (anon.) | 1885 | London | British English | PDF | 2473274 | `09C4E39F4EFD1B6EFC18F491058FE75F5EAE721B2DFE0BBA5A3666BFD577E80A` | https://archive.org/download/summaryenglishg00gramgoog/summaryenglishg00gramgoog.pdf | Internet Archive `summaryenglishg00gramgoog` | Public domain; IA full download |
| `DOWNLOADED` | `murray_english_grammar_simplified` | Murray's English Grammar Simplified | Lindley Murray; rev. Allen Fisk | 1822 | New York: F. Adancourt | British text, US edition | PDF | 11615485 | `FDACED2F413B453E1E454E15E02AC12357DE7A626E53413E853C8AF64DDB10F7` | https://archive.org/download/murraysenglishg00murrgoog/murraysenglishg00murrgoog.pdf | Internet Archive `murraysenglishg00murrgoog` | Public domain; IA full download |
| `DOWNLOADED` | `brown_grammar_of_english_grammars` | The Grammar of English Grammars | Goold Brown | 1851 | New York: Samuel S. and William Wood | American English | EPUB | 2629691 | `4E1ED9AD7CE9B2FD19EFAEB9E4E55567306553BC079FF64F13EEE203DB7F09F1` | https://www.gutenberg.org/ebooks/11615.epub3.images | Project Gutenberg #11615 | Public domain; PG terms of use |
| `DOWNLOADED` | `leigh_comic_english_grammar` | The Comic English Grammar: A New and Facetious Introduction to the English Tongue | Percival Leigh | 1840 | London: Richard Bentley | British English | EPUB | 21723647 | `5DC80B94DC3B83FE1805ED89D1BF2AC9A756D9F82E4C69DF6CBBEE1932237B2A` | https://www.gutenberg.org/ebooks/44802.epub3.images | Project Gutenberg #44802 | Public domain; PG terms of use |
| `DOWNLOADED` | `nesbitt_grammar_land` | Grammar-Land; or, Grammar in Fun for the Children of Schoolroom-shire | M. L. Nesbitt | 1877 | London: Henry Holt | British English | EPUB | 5681654 | `A3A9E2498AABB9975B285682285D9C6A47CC682717B8AC9B1F75D90A9DF7D98A` | https://www.gutenberg.org/ebooks/66712.epub3.images | Project Gutenberg #66712 | Public domain; PG terms of use |
| `DOWNLOADED` | `jespersen_modern_english_grammar` | A Modern English Grammar on Historical Principles (Part I: Sounds and Spellings) | Otto Jespersen | 1909 | Heidelberg: Carl Winter | British English (described) | PDF | 110944394 | `615FE8C1E61748FE1E19E59BF5AD1D7765B7E617EB7DE61F1DB35A543454BFF3` | https://archive.org/download/modernenglishgra06jesp/modernenglishgra06jesp.pdf | Internet Archive `modernenglishgra06jesp` | Public domain; IA full download |
| `DOWNLOADED` | `nesfield_english_grammar_past_present` | English Grammar, Past and Present | J. C. Nesfield | 1898 | London: Macmillan | British English | EPUB | 1547320 | `9566DF37C3411D57DFBC9A6786FED46C53341EF3A00C96060A1392D39AB3CA64` | https://archive.org/download/englishgrammarpa00nesfuoft/englishgrammarpa00nesfuoft.epub | Internet Archive `englishgrammarpa00nesfuoft` | Public domain; IA full download |
| `DOWNLOADED` | `mason_english_grammar` | English Grammar: Including Grammatical Analysis | Charles Peter Mason | 1886 | London | British English | PDF | 11792841 | `506A4300F5D83E2167F27F6640EEDA46EAE3DEF3FCB550A3A181F0C574F40DDF` | https://archive.org/download/englishgrammari00masogoog/englishgrammari00masogoog.pdf | Internet Archive `englishgrammari00masogoog` | Public domain; IA full download |
| `DOWNLOADED` | `bain_higher_english_grammar` | A Higher English Grammar | Alexander Bain | 1884 | London: Longmans, Green & Co. | British English | PDF | 13536387 | `B228B068E1E1519CB82EF3AB04730592CD82F9FFD46D9887C9A965892507ECC4` | https://archive.org/download/in.ernet.dli.2015.501007/2015.501007.A-higher.pdf | Internet Archive `in.ernet.dli.2015.501007` | Public domain; IA full download |
| `DOWNLOADED` | `alford_queens_english` | The Queen's English: Stray Notes on Speaking and Spelling | Henry Alford | 1864 | London: A. Strahan | British English | PDF | 20943844 | `D509C9CF614798729C430708566AAF19B37E8125E9A93725CCEB2DA99FE645DA` | https://archive.org/download/queensenglishstr00alfouoft/queensenglishstr00alfouoft.pdf | Internet Archive `queensenglishstr00alfouoft` | Public domain; IA full download |
| `DOWNLOADED` | `kpu_english_grammar_academic_purposes` | English Grammar for Academic Purposes | Kwantlen Polytechnic University (student-authored) | 2024 | KPU Pressbooks | English (Canadian) | PDF | 13601861 | `FAB72A5BDABA8F80CE16012A3F7CC64BA86B62F42C701F1DEB8CA11607D64C5B` | https://kpu.pressbooks.pub/academicgrammar/open/download?type=pdf | KPU Pressbooks | CC BY 4.0 (redistributable with attribution) |
| `DOWNLOADED` | `mlckrb_english_grammar_style_handbook` | The MLCKRB (Master List Code Key and Rule Book): An English Grammar & Style Handbook | Jared Aragona | n.d. (current online ed.) | Maricopa Open Digital Press | English (US) | PDF | 565046 | `6FD23FDC0B016A56FCA5596216DBC2C38093095032F06AD7727945DDFAE200EB` | https://open.maricopa.edu/milkherb/open/download?type=pdf | Maricopa Open Digital Press | CC BY 4.0 (redistributable with attribution) |

## Originally requested commercial titles — NOT_FOUND

All eight are in copyright. None may be downloaded here. Where Internet
Archive holds a copy it is a **Controlled Digital Lending (CDL)** item
(`access-restricted-item: true`): one lending copy at a time, borrowable only
through an IA account, and it must **not** be downloaded or have its lending
controls bypassed. Records below were verified individually against
`https://archive.org/metadata/<id>` on 2026-12-08.

| Label | Slug | Title | Author / publisher | IA record | `access-restricted-item` | Status |
|---|---|---|---|---|---|---|
| `NOT_FOUND` | `practical_english_usage` | Practical English usage (3rd ed., 2005) | Michael Swan — Oxford University Press | https://archive.org/details/practicalenglish0000swan_p5h7 | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `essential_grammar_in_use` | Essential Grammar in Use (2nd ed., 1997) | Raymond Murphy — Cambridge University Press | https://archive.org/details/essentialgrammar00murp | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `english_grammar_in_use` | English Grammar in Use (2nd ed., 1994) | Raymond Murphy — Cambridge University Press | https://archive.org/details/englishgrammarin0002murp | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `advanced_grammar_in_use` | Advanced Grammar in Use (2nd ed., 2005) | Martin Hewings — Cambridge University Press | https://archive.org/details/advancedgrammari0000hewi | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `learner_english` | Learner English: A Teacher's Guide to Interference and Other Problems (1987) | Michael Swan & Bernard Smith — Cambridge University Press | https://archive.org/details/learnerenglishte00swan | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `how_english_works` | How English Works: A Grammar Practice Book (1997) | Michael Swan & Catherine Walter — Oxford University Press | https://archive.org/details/how-english-works-a-grammar-practice-book | *(absent — not a CDL item; `collection: opensource, community`)* | No verified legal free copy. The only IA upload is an unverified community upload with no lending/rights metadata, so it is not used. |
| `NOT_FOUND` | `cambridge_guide_english_usage` | The Cambridge Guide to English Usage (2004) | Pam Peters — Cambridge University Press | https://archive.org/details/cambridgeguideto00pete_0 | `true` | In copyright. CDL borrow only. |
| `NOT_FOUND` | `collins_cobuild_grammar` | Collins COBUILD English Grammar (1990) | Collins / HarperCollins | https://archive.org/details/collinscobuilden0000unse_t4j9 | `true` | In copyright. CDL borrow only. |

To borrow legitimately: open the record in a browser, sign in to Internet
Archive, and use the "Borrow" button (14-day loan). Downloading the PDF/EPUB
from a CDL item is not permitted and is not done by this collection.

## Additional open items considered (verification log)

| Candidate | Licence | Outcome |
|---|---|---|
| Brehe's Grammar Anatomy (Steven Brehe, University System of Georgia) | CC BY-SA 4.0 | **Rejected** — no downloadable file. Full text is Manifold web reader only; the GALILEO PDF endpoint returns HTTP 403 to non-browser clients. |
| Grammar Essentials (Excelsior Online Writing Lab, via LibreTexts) | CC BY 4.0 | **Rejected** — book is in LibreTexts "Purgatory"; PDF endpoint returns a ~43 KB stub, not the book. |
| College ESL Writers: Applied Grammar and Composing Strategies for Success | CC BY-**NC**-SA 4.0 | **Rejected** — NonCommercial clause, not redistributable for this dataset. |
| Provincial English (Allison Kilgannon, BCcampus) | CC BY-**NC**-SA 4.0 | **Rejected** — NonCommercial. |
| Writing Guide with Handbook (OpenStax) | CC BY 4.0 | Verified downloadable (63.5 MB PDF) but is a composition handbook, not a grammar reference; not added to avoid mislabelling the collection. |
| MLCKRB grammar & style handbook (Maricopa) | CC BY 4.0 | **Added** — see row `mlckrb_english_grammar_style_handbook`. |

## Verification performed

| Check | Method | Result |
|---|---|---|
| Byte size vs manifest | `Get-Item` length vs `size` column | 18/18 match |
| SHA-256 vs manifest | `Get-FileHash -Algorithm SHA256` | 18/18 match |
| Post-copy integrity (Drive) | source vs destination SHA-256 | 20/20 files match at copy time (books + manifests) |
| EPUB structure | zip entry list | 6/6 have `mimetype` (`application/epub+zip`) and `META-INF/container.xml` |
| PDF header + pages | `%PDF` magic bytes, `/Type /Page` + `/Count` scan | 12/12 valid, page counts 162–683 |

Re-verify at any time:

```powershell
# sizes and hashes from the manifests
Get-ChildItem 'G:\My Drive\BRITISH\datasets\dictionaries\grammar_books\download-results*.csv' |
  ForEach-Object { Import-Csv $_.FullName } | ForEach-Object {
    $f = "G:\My Drive\BRITISH\datasets\dictionaries\grammar_books\free_and_open\$($_.slug)\$($_.slug).$($_.ext)"
    "{0,-40} {1} {2}" -f $_.slug, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash
  }
```

## Notes

- Manifests and fetch scripts are idempotent: re-running `fetch-books*.ps1`
  overwrites the same paths and re-emits the same SHA-256 values.
- `brown_grammar_of_english_grammars`, `murray_english_grammar_simplified` and
  `mlckrb_english_grammar_style_handbook` are American-English works kept for
  contrast/reference. The British-variety core is the other 14 titles;
  `kpu_english_grammar_academic_purposes` is Canadian English (British-style
  spelling and usage).
- No package installs, no account automation, no lending-control bypass, no
  git operations were performed for this collection.
