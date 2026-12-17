# Contributing

Thanks for your interest. OfflineDNAAnalyzer has a single maintainer, so replies can take a while.

## Bugs and ideas

Open an [issue](https://github.com/javimentallab/OfflineDNAAnalyzer/issues). Say what you expected, what happened, which version and system you use, and which file format (23andMe, AncestryDNA, MyHeritage, FTDNA, LivingDNA, VCF…). English or Spanish are both fine.

**Never attach your DNA file, your results or screenshots that show them.** They are health data, and issues are public. If a file is needed to reproduce a problem, use one of the public genomes in `testdata/public`.

Security problems go through [SECURITY.md](SECURITY.md), not through issues.

## Changing the code

For anything big, open an issue first so we can agree on the approach. To build and test, see «Building from source» in the [README](README.md):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

- **Tests:** anything important that you add comes with a test.
- **Results:** a change in how a section interprets the DNA cites the article or the guideline it follows, and says how reliable the result is.
- **No network:** the program only connects to download the databases the user chooses. Nothing else goes out: no analytics, no telemetry, no crash reports.
- **Databases:** a new one is downloaded by the user from its original source; its licence and terms go in its card and in [NOTICE](NOTICE).
- **Dependencies:** a new one needs a permissive licence (MIT, BSD, Apache…). Check it before adding it, then run `python -I tools/notice_deps.py` and `python -I tools/third_party_licenses.py`.
- **Private data:** no personal paths, hostnames, IP addresses, tokens or DNA files in the code, the history or the screenshots.
- **Interface text:** new text goes in every language (`ui/src/i18n/locales`), and has to fit on screen in all of them.
- **Licence:** before I accept your code, I will ask you to sign a written agreement assigning me the rights to it (*cesión de derechos*, article 45 of the Spanish Intellectual Property Law), so that I can also distribute it under other terms, including commercial ones.
