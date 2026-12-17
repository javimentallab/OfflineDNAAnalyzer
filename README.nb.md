# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Norsk bokmål**

OfflineDNAAnalyzer leser rådatafilen du laster ned fra en DNA-test til forbrukere (23andMe, AncestryDNA, MyHeritage og andre) og tolker den på din egen datamaskin. Filen din lastes aldri opp noe sted: programmet kobler seg bare til internett for å laste ned de offentlige vitenskapelige databasene du velger, fra de opprinnelige kildene, og for å sjekke om det finnes nyere versjoner av dem.

Det er et skrivebordsprogram for Windows, skrevet i Rust med [Tauri](https://tauri.app/). En Linux-versjon er planlagt.

> [!IMPORTANT]
> **OfflineDNAAnalyzer er ikke medisinsk utstyr, og resultatene er ikke en diagnose.** DNA-brikker til forbrukere gjør feil, særlig med sjeldne varianter. Alt som kan ha betydning for helsen din, må bekreftes med en klinisk test og tas opp med en lege eller en genetisk veileder før du handler. Programmet leveres som det er, uten noen garanti, og utviklerne tar ikke ansvar for beslutninger som tas på grunnlag av resultatene.

## Hva det analyserer

Programmet har ti analyser.

| Analyse | Status | Hva den viser | Hovedkilder |
|---|---|---|---|
| Helse | Tilgjengelig | Varianter knyttet til sykdom, sortert etter hvor pålitelig hvert resultat er (Pålitelig, Noe tvil, Upålitelig), og kjente markører som APOE, faktor V Leiden, HFE, alfa-1-antitrypsin, laktase og ABO-blodtypen, samt varianter arvet fra neandertalerne med en studert effekt på helsen (alvorlig covid-19, type 2-diabetes, smerte …). En rapport kan skrives ut eller lagres som PDF for å ta med til legen. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, genlisten ACMG SF v3.3 |
| Legemidler | Tilgjengelig | Hvordan variantene dine kan endre responsen på legemidler (effekt, dose og bivirkninger), slik kliniske farmakogenetiske retningslinjer beskriver det. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygen risiko | Tilgjengelig | Hvordan variantene dine legger seg sammen for 32 vanlige sykdommer og egenskaper, sammenlignet med de 2 504 personene i 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Egenskaper | Tilgjengelig | Øye-, hår- og hudfarge med HIrisPlex-S-modellene, og egenskaper som avhenger av noen få gener (koffein, alkohol, bitter smak, ørevoks og andre), hver med hvor sterke bevisene er. | HIrisPlex-S, GWAS Catalog |
| Neandertaler og denisovan | Tilgjengelig | Omtrent hvor mye av DNA-et ditt som kommer fra neandertalere og denisovanere, de arkaiske stykkene du bærer og studerte arkaiske varianter med effekten deres (de som gjelder helse, står under Helse). | Sprime-resultater, genomene fra Vindija og Denisova |
| Ekstra | Tilgjengelig | Slektskap mellom foreldre (homozygote strekninger), kjønnskromosomer, slektskap med filen til en slektning, hva imputering tilfører, og hva som er endret for deg i en ny ClinVar-utgave. | Databasene til de andre analysene, det genetiske kartet fra HapMap |
| Herkomst | Tilgjengelig | Hvor mye av genomet ditt som ligner hver gruppe av dagens folk i verden, og folkene som ligner mest på deg, på en globus. | 1000 Genomes, HGDP, SGDP |
| Eldgamle befolkninger | Tilgjengelig | Dine andeler av vestlige jegere og sankere, anatoliske bønder og steppegjetere, og de eldgamle gruppene og personene hvis DNA ligner mest på ditt, med datering og sted på en globus. Å ligne er ikke det samme som å stamme fra dem. | Allen Ancient DNA Resource (AADR) |
| Egenskapene dine i historien | Tilgjengelig | For godt studerte varianter med synlig effekt (øyne, hud, laktase, kosthold, immunforsvar): hva du bærer, når og med hvilke folk hvert allel kom til hver region i verden ifølge artiklene, og hvor vanlig det var i hver periode i eldgamle genomer. | AADR, 1000 Genomes, publiserte studier |
| Haplogrupper | Tilgjengelig | Morslinjer (mitokondrie-DNA) og farslinjer (Y-kromosom), når filen har disse markørene, med hvor hver hovedgren oppsto på en globus. | PhyloTree, YFull YTree, YBrowse |

Alle analyser unntatt Haplogrupper kan også kjøres med **imputering**, som utleder posisjonene brikken din ikke leser, fra referansegenomene i 1000 Genomes. Det er valgfritt og tregere, og alt som er utledet, merkes som det og regnes som upålitelig.

## Filen din

Programmet åpner rådatafilene fra 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA og LivingDNA, VCF-filer og enkle tabeller med fire eller fem kolonner: ukomprimerte, komprimert med gzip (`.gz`) eller inne i en `.zip`, slik du lastet dem ned. Det gjenkjenner referansegenomet til filen (GRCh36, GRCh37 eller GRCh38) og flytter, med konverteringstabellene fra UCSC, posisjonene til GRCh37 der en analyse trenger det.

## Personvern og internettforbindelse

- DNA-filen din leses på datamaskinen din og sendes aldri noe sted.
- Programmet kobler seg til internett bare for å laste ned databasene du velger og for å sjekke om de har nye versjoner. Selve programvinduet har ingen nettverkstilgang.
- Hvis du vil, beholder programmet den åpne filen og resultatene mellom øktene, slik at du slipper å analysere den på nytt. De lagres ukryptert i programmets innstillingsmappe. Å åpne en annen fil, lukke denne eller slå av valget sletter dem.

## Databaser

Ingen database følger med programmet. På siden **Databaser** viser hver analyse de offentlige databasene den bruker; du laster ned hver av dem, fra den opprinnelige kilden, bare når du vil ha den analysen, og programmet behandler den på datamaskinen din. Hver database kan lagres i sin egen mappe, på hvilken som helst disk.

Størrelsene varierer mye. Databasene de fleste analysene trenger, er små, fra noen få megabyte til noen hundre. Polygen risiko og imputering trenger referansegenomene i 1000 Genomes, omtrent 15 GB å laste ned og 3 GB etter behandling. De største valgfrie databasene (CADD, gnomAD og de arkaiske genomene) er 50 til 85 GB hver å laste ned, og mye mindre etter behandling.

Noen databaser tillater bare ikke-kommersiell bruk (CADD) eller forbyr salg av dataene sine (ClinPGx, også for DPWG-retningslinjene den publiserer). Programmet sier fra om dette før hver nedlasting. Lisensen til hver database står i [NOTICE](NOTICE).

## Språk

Grensesnittet finnes på 26 språk. Det følger systemspråket og kan endres på den første siden. Noen tekster fra databasene vises på engelsk.

## Bygge fra kildekoden

Det finnes ingen ferdige installasjonsprogrammer ennå. For å bygge programmet på Windows trenger du:

- Windows 11 (det eneste systemet det er testet på så langt), som inneholder kjøretidsmiljøet Microsoft Edge WebView2;
- Microsoft C++ Build Tools (arbeidsbelastningen «Skrivebordsutvikling med C++»);
- [Rust](https://rustup.rs/) via rustup: depotet fastsetter versjonen (1.99.0) i `rust-toolchain.toml`, og rustup installerer den første gang den brukes;
- [Node.js](https://nodejs.org/) 22.12 eller nyere.

Deretter, fra roten av depotet, i PowerShell:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

For å kjøre programmet i utviklingsmodus, også fra roten av depotet:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

For å bygge installasjonsprogrammet (`src-tauri/tauri.conf.json` lister målene):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Lisens

OfflineDNAAnalyzer er kildekode som er tilgjengelig under [PolyForm Noncommercial License 1.0.0](LICENSE): du kan bruke, endre og dele den til alle ikke-kommersielle formål. Lisensene til bibliotekene, dataene og databasene den bruker, står i [NOTICE](NOTICE).
