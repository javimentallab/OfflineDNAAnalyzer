# OfflineDNAAnalyzer

**English** · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

OfflineDNAAnalyzer reads the raw DNA file you download from a consumer DNA test (23andMe, AncestryDNA, MyHeritage and others) and interprets it on your own computer. Your file is never uploaded anywhere: the program connects to the internet only to download the public scientific databases you choose, from their original sources, and to check whether there are newer versions of them.

It is a desktop program for Windows, written in Rust with [Tauri](https://tauri.app/). A Linux version is planned.

> [!IMPORTANT]
> **OfflineDNAAnalyzer is not a medical device and its results are not a diagnosis.** Consumer DNA chips make mistakes, above all with rare variants. Anything that could matter for your health must be confirmed with a clinical test and discussed with a doctor or genetic counsellor before you act on it. The program is provided as it is, without any warranty, and its authors accept no liability for decisions taken on the basis of its results.

## What it analyses

The program has ten analyses.

| Analysis | Status | What it shows | Main sources |
|---|---|---|---|
| Health | Available | Variants related to disease, sorted by how reliable each result is (Reliable, Some doubt, Unreliable), and well-known markers such as APOE, factor V Leiden, HFE, alpha-1 antitrypsin, lactase and the ABO blood group, and variants inherited from Neanderthals with a studied effect on health (severe COVID-19, type 2 diabetes, pain…). A report can be printed or saved as PDF to take to a doctor. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3 gene list |
| Medicines | Available | How your variants may change the response to medicines (efficacy, dose and side effects), as described by clinical pharmacogenetic guidelines. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygenic risk | Available | How your variants add up for 32 common diseases and traits, compared with the 2 504 people of 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Traits | Available | Eye, hair and skin colour with the HIrisPlex-S models, and traits that depend on a few genes (caffeine, alcohol, bitter taste, earwax and others), each with the strength of its evidence. | HIrisPlex-S, GWAS Catalog |
| Neanderthal and Denisovan | Available | Roughly how much of your DNA comes from Neanderthals and Denisovans, the archaic stretches you carry and studied archaic variants with their effect (those about health are in Health). | Sprime results, Vindija and Denisova genomes |
| Extras | Available | Consanguinity (runs of homozygosity), sex chromosomes, kinship with a relative's file, what imputation adds, and what changed for you in a new ClinVar release. | The databases of the other analyses, HapMap genetic map |
| Ancestry | Available | How much of your genome resembles each group of present-day peoples of the world, and the peoples most like you, on a globe. | 1000 Genomes, HGDP, SGDP |
| Ancient populations | Available | Your shares of western hunter-gatherers, Anatolian farmers and steppe herders, and the ancient groups and people whose DNA is most like yours, with their date and place on a globe. Being alike is not descending from them. | Allen Ancient DNA Resource (AADR) |
| Your traits in history | Available | For well-studied variants with a visible effect (eyes, skin, lactase, diet, immunity), what you carry, when and with which people each allele reached each region of the world according to the articles, and how common it was in each period in ancient genomes. | AADR, 1000 Genomes, published studies |
| Haplogroups | Available | Maternal (mitochondrial) and paternal (Y chromosome) lineages, when the file has those markers, with where each main branch arose on a globe. | PhyloTree, YFull YTree, YBrowse |

Every analysis except Haplogroups can also run with **imputation**, which deduces the positions your chip does not read from the 1000 Genomes reference genomes. It is optional and slower, and everything deduced is marked as such and counted as unreliable.

## Your file

The program opens the raw data files of 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA and LivingDNA, VCF files and simple four- or five-column tables: plain, compressed with gzip (`.gz`) or inside a `.zip`, as you downloaded them. It recognises the reference genome of the file (GRCh36, GRCh37 or GRCh38) and, with the UCSC conversion tables, moves positions to GRCh37 where an analysis needs it.

## Privacy and the internet connection

- Your DNA file is read on your computer and is never sent anywhere.
- The program connects to the internet only to download the databases you choose and to check whether they have new versions. The program's window itself has no network access.
- If you want, the program keeps the open file and its results between sessions, so you do not have to analyse it again. They are stored unencrypted in the program's settings folder. Opening another file, closing this one or turning the option off deletes them.

## Databases

No database comes with the program. On the **Databases** page each analysis lists the public databases it uses; you download each one, from its original source, only when you want that analysis, and the program processes it on your computer. Each database can be kept in its own folder, on any disk.

Sizes vary a lot. The databases most analyses need are small, from a few megabytes to a few hundred. Polygenic risk and imputation need the 1000 Genomes reference genomes, about 15 GB to download and 3 GB once processed. The largest optional databases (CADD, gnomAD and the archaic genomes) are 50 to 85 GB each to download, and much smaller once processed.

Some databases allow only non-commercial use (CADD) or forbid selling their data (ClinPGx, also for the DPWG guidelines it publishes). The program says so before each download. The licence of every database is listed in [NOTICE](NOTICE).

## Languages

The interface is available in 26 languages. It uses your system language, and you can change it on the first page. Some texts from the databases are shown in English.

## Building from source

There are no ready-made installers yet. To build the program on Windows you need:

- Windows 11 (the only system it has been tested on so far), which includes the Microsoft Edge WebView2 runtime;
- the Microsoft C++ Build Tools (the "Desktop development with C++" workload);
- [Rust](https://rustup.rs/) through rustup: the repository fixes the version (1.99.0) in `rust-toolchain.toml`, and rustup installs it on first use;
- [Node.js](https://nodejs.org/) 22.12 or later.

Then, from the root of the repository, in PowerShell:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

To run the program in development mode, also from the root of the repository:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

To build the installer (`src-tauri/tauri.conf.json` lists the targets):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Contributing and security

Bugs, ideas and changes: see [CONTRIBUTING.md](CONTRIBUTING.md). Never attach your DNA file or your results to an issue: issues are public. Security problems go privately through [SECURITY.md](SECURITY.md).

## Licence

OfflineDNAAnalyzer is source code available under the [PolyForm Noncommercial License 1.0.0](LICENSE): you may use, change and share it for any non-commercial purpose. The licences of the libraries, data and databases it uses are listed in [NOTICE](NOTICE), and the licence texts of the libraries built into the program are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), which the installers include.
