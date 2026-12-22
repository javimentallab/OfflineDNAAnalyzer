# Changelog

## [1.0.3] - 2026-12-22

Legal texts:

- The terms of use and the privacy policy of the program, and the legal notice and the privacy policy of the website, now say in a new last section that they were drafted in Spanish and that, if a translation differs, the Spanish version prevails.

## [1.0.2] - 2026-12-22

Fixes:

- Indonesian: the explanation of the SLC24A4 eye-colour variant no longer starts two sentences in a row with the same words.

## [1.0.1] - 2026-12-22

Security fixes:

- The `zip` library goes from 9.0.4 to 9.0.5, which fixes CVE-2026-115905 (critical): a ZIP archive whose two headers disagree could be read differently from what its checks expect. The program reads DNA files and databases that come as `.zip`. Version 1.0.0, published the same day, has this flaw: please update.

## [1.0.0] - 2026-12-22

First public release.

- Eleven analyses of a raw DNA file, all on your own computer: Health, Medicines, Polygenic risk, Traits, Neanderthal and Denisovan, Ancestry, Ancient populations, Your traits in history, Haplogroups, Family and partner, and Extras.
- Opens the raw data files of 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA and LivingDNA, VCF files and simple tables, plain, `.gz` or `.zip`, in GRCh36, GRCh37 or GRCh38.
- Optional imputation from the 1000 Genomes reference genomes.
- Public databases downloaded only when you ask, from their original sources, and processed locally.
- Reports printed or saved as PDF.
- The analysis can be kept between sessions, encrypted with a password (Argon2id and XChaCha20-Poly1305).
- Terms of use and privacy policy inside the program, accepted at first launch.
- Interface in 26 languages.
- Installers for Windows (`.exe`) and Linux (`.deb` and AppImage).

Security fixes: none (first release).
