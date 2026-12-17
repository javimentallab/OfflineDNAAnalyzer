# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Dansk**

OfflineDNAAnalyzer læser den rå DNA-fil, du henter fra en DNA-test til forbrugere (23andMe, AncestryDNA, MyHeritage og andre), og fortolker den på din egen computer. Din fil uploades aldrig nogen steder: programmet går kun på internettet for at hente de offentlige videnskabelige databaser, du vælger, fra deres oprindelige kilder, og for at tjekke, om der findes nyere versioner af dem.

Det er et skrivebordsprogram til Windows, skrevet i Rust med [Tauri](https://tauri.app/). En Linux-version er planlagt.

> [!IMPORTANT]
> **OfflineDNAAnalyzer er ikke medicinsk udstyr, og resultaterne er ikke en diagnose.** DNA-chips til forbrugere laver fejl, især ved sjældne varianter. Alt, der kan have betydning for din sundhed, skal bekræftes med en klinisk test og drøftes med en læge eller en genetisk rådgiver, før du handler på det. Programmet leveres, som det er, uden nogen form for garanti, og dets ophavsmænd påtager sig intet ansvar for beslutninger, der træffes på grundlag af resultaterne.

## Hvad det analyserer

Programmet har ti analyser.

| Analyse | Status | Hvad den viser | Vigtigste kilder |
|---|---|---|---|
| Sundhed | Tilgængelig | Varianter, der har med sygdom at gøre, sorteret efter, hvor pålideligt hvert resultat er (Pålidelig, Nogen tvivl, Upålidelig), og velkendte markører som APOE, faktor V Leiden, HFE, alfa-1-antitrypsin, laktase og ABO-blodtypen samt varianter arvet fra neandertalere med en undersøgt virkning på sundheden (alvorlig COVID-19, type 2-diabetes, smerte…). En rapport kan udskrives eller gemmes som PDF, så du kan tage den med til en læge. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3-genlisten |
| Medicin | Tilgængelig | Hvordan dine varianter kan ændre responsen på medicin (virkning, dosis og bivirkninger), som beskrevet i kliniske farmakogenetiske retningslinjer. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygen risiko | Tilgængelig | Hvordan dine varianter lægges sammen for 32 almindelige sygdomme og træk, sammenlignet med de 2.504 personer i 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Træk | Tilgængelig | Øjen-, hår- og hudfarve med HIrisPlex-S-modellerne og træk, der afhænger af nogle få gener (koffein, alkohol, bitter smag, ørevoks og andre), hver med styrken af sit belæg. | HIrisPlex-S, GWAS Catalog |
| Neandertaler og denisovaner | Tilgængelig | Omtrent hvor meget af din DNA der stammer fra neandertalere og denisovaner, de arkaiske stykker, du bærer, og undersøgte arkaiske varianter med deres virkning (dem om sundhed findes under Sundhed). | Sprime-resultater, Vindija- og Denisova-genomerne |
| Ekstra | Tilgængelig | Blodsslægtskab (runs af homozygositet), kønskromosomer, slægtskab med en slægtnings fil, hvad imputering tilføjer, og hvad der er ændret for dig i en ny ClinVar-udgivelse. | De andre analysers databaser, HapMaps genetiske kort |
| Herkomst | Tilgængelig | Hvor meget af dit genom der ligner hver gruppe af nutidige folkeslag i verden, og de folkeslag, du ligner mest, på en globus. | 1000 Genomes, HGDP, SGDP |
| Oldtidens befolkninger | Tilgængelig | Dine andele af vestlige jægere og samlere, anatoliske bønder og stepperyttere og -hyrder og de oldtidsgrupper og -personer, hvis DNA ligner din mest, med deres datering og sted på en globus. At ligne er ikke at nedstamme fra dem. | Allen Ancient DNA Resource (AADR) |
| Dine træk gennem historien | Tilgængelig | For veldokumenterede varianter med en synlig virkning (øjne, hud, laktase, kost, immunitet): hvad du bærer, hvornår og med hvilke folk hver allel nåede hver region i verden ifølge artiklerne, og hvor almindelig den var i hver periode i oldtidsgenomer. | AADR, 1000 Genomes, offentliggjorte studier |
| Haplogrupper | Tilgængelig | Mors (mitokondrielle) og fars (Y-kromosomale) slægtslinjer, når filen har disse markører, med hvor hver hovedgren opstod på en globus. | PhyloTree, YFull YTree, YBrowse |

Hver analyse undtagen Haplogrupper kan også køres med **imputering**, som udleder de positioner, din chip ikke aflæser, ud fra referencegenomerne i 1000 Genomes. Den er valgfri og langsommere, og alt udledt er markeret som sådan og regnes som upålideligt.

## Din fil

Programmet åbner de rå datafiler fra 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA og LivingDNA, VCF-filer og enkle tabeller med fire eller fem kolonner: almindelige, komprimeret med gzip (`.gz`) eller inde i en `.zip`, som du hentede dem. Det genkender filens referencegenom (GRCh36, GRCh37 eller GRCh38) og flytter, med UCSC's omregningstabeller, positionerne til GRCh37, hvor en analyse har brug for det.

## Privatliv og internetforbindelsen

- Din DNA-fil læses på din computer og sendes aldrig nogen steder hen.
- Programmet går kun på internettet for at hente de databaser, du vælger, og for at tjekke, om de har nye versioner. Programmets eget vindue har ingen adgang til netværket.
- Hvis du vil, gemmer programmet den åbne fil og dens resultater mellem sessioner, så du ikke behøver analysere den igen. De gemmes ukrypteret i programmets indstillingsmappe. Hvis du åbner en anden fil, lukker denne eller slår indstillingen fra, slettes de.

## Databaser

Ingen database følger med programmet. På siden **Databaser** angiver hver analyse de offentlige databaser, den bruger; du henter hver enkelt, fra dens oprindelige kilde, kun når du vil have den analyse, og programmet behandler den på din computer. Hver database kan gemmes i sin egen mappe på en hvilken som helst disk.

Størrelserne varierer meget. De databaser, de fleste analyser har brug for, er små, fra nogle få megabyte til nogle få hundrede. Polygen risiko og imputering kræver referencegenomerne fra 1000 Genomes, ca. 15 GB at hente og 3 GB efter behandling. De største valgfrie databaser (CADD, gnomAD og de arkaiske genomer) er på 50 til 85 GB hver at hente og meget mindre efter behandling.

Nogle databaser tillader kun ikke-kommerciel brug (CADD) eller forbyder salg af deres data (ClinPGx, også for de DPWG-retningslinjer, den udgiver). Programmet siger det før hver hentning. Licensen for hver database er angivet i [NOTICE](NOTICE).

## Sprog

Brugerfladen findes på 26 sprog. Den følger systemets sprog og kan ændres på den første side. Nogle tekster fra databaserne vises på engelsk.

## Bygning fra kildekoden

Der findes endnu ingen færdige installationsprogrammer. For at bygge programmet på Windows skal du bruge:

- Windows 11 (det eneste system, det hidtil er testet på), som indeholder Microsoft Edge WebView2-runtime;
- Microsoft C++ Build Tools (arbejdsbelastningen »Desktop development with C++«);
- [Rust](https://rustup.rs/) via rustup: repositoriet fastlægger versionen (1.99.0) i `rust-toolchain.toml`, og rustup installerer den ved første brug;
- [Node.js](https://nodejs.org/) 22.12 eller nyere.

Derefter, fra repositoriets rod, i PowerShell:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

For at køre programmet i udviklingstilstand, også fra repositoriets rod:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

For at bygge installationsprogrammet (`src-tauri/tauri.conf.json` angiver målene):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Bidrag og sikkerhed

Fejl, idéer og ændringer: se [CONTRIBUTING.md](CONTRIBUTING.md). Vedhæft aldrig din DNA-fil eller dine resultater til en issue: issues er offentlige. Sikkerhedsproblemer sendes privat via [SECURITY.md](SECURITY.md).

## Licens

OfflineDNAAnalyzer er kildekode, der er tilgængelig under [PolyForm Noncommercial License 1.0.0](LICENSE): du må bruge, ændre og dele den til ethvert ikke-kommercielt formål. Licenserne for de biblioteker, data og databaser, den bruger, er angivet i [NOTICE](NOTICE), og licenstekster for de biblioteker, der er bygget ind i programmet, findes i [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), som installationsprogrammerne medbringer.
