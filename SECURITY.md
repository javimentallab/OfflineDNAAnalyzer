# Security policy

## Reporting a vulnerability

Please don't open a public issue for a security problem. Report it privately through GitHub: [Report a vulnerability](https://github.com/javimentallab/OfflineDNAAnalyzer/security/advisories/new).

Say what you found, how to reproduce it and which version you used. English or Spanish are both fine. Don't send real DNA files: use one of the public genomes in `testdata/public`.

This project has a single maintainer, so replies are best effort. I aim to answer within 14 days.

## What counts

- Anything that sends the DNA file, the results or any other personal data out of the computer.
- Any connection other than the downloads of the databases the user chooses and the search for their new versions.
- Anything that reads the saved analysis without its password, or weakens its encryption (Argon2id and XChaCha20-Poly1305).
- A downloaded or processed database file that makes the program run code, write outside its folders or crash in a way an attacker could use.
- Anything that makes the program show results that are not those of the file and databases used.

## Supported versions

Only the latest release gets security fixes.
