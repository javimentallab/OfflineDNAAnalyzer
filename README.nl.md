# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Nederlands** · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![De analyse Afkomst van OfflineDNAAnalyzer: een globe met de landen gekleurd naar hoeveel van het genoom op elke populatie lijkt](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer leest het ruwe DNA-bestand dat je downloadt van een consumenten-DNA-test (23andMe, AncestryDNA, MyHeritage en andere) en interpreteert het op je eigen computer. Je bestand wordt nergens geüpload: het programma maakt alleen verbinding met internet om de openbare wetenschappelijke databases te downloaden die je kiest, van hun oorspronkelijke bronnen, en om te controleren of er nieuwere versies van zijn.

Het is een gratis desktopprogramma voor Windows en Linux, geschreven in Rust met [Tauri](https://tauri.app/). **Download het van [offlinednaanalyzer.com](https://offlinednaanalyzer.com/nl/download/)**, of uit de [releases](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) van deze repository.

> [!IMPORTANT]
> **OfflineDNAAnalyzer is geen medisch hulpmiddel en de resultaten zijn geen diagnose.** Het programma dient uitsluitend ter informatie. DNA-chips voor consumenten maken fouten, vooral bij zeldzame varianten. Alles wat belangrijk kan zijn voor je gezondheid moet je laten bevestigen met een klinische test en bespreken met een arts of een klinisch geneticus voordat je er iets mee doet. Het programma wordt geleverd zoals het is, zonder enige garantie, en de makers aanvaarden geen aansprakelijkheid voor beslissingen die op basis van de resultaten worden genomen.

## Wat het analyseert

Het programma heeft elf analyses.

| Analyse | Wat het toont | Belangrijkste bronnen |
|---|---|---|
| Gezondheid | Varianten die met ziekte te maken hebben, gesorteerd naar hoe betrouwbaar elk resultaat is (Betrouwbaar, Enige twijfel, Onbetrouwbaar), en bekende markers zoals APOE, factor V Leiden, HFE, alfa-1-antitrypsine, lactase en de ABO-bloedgroep, en varianten die van neanderthalers zijn geërfd met een onderzocht effect op de gezondheid (ernstige COVID-19, diabetes type 2, pijn…). Een rapport kan worden afgedrukt of als pdf opgeslagen om mee te nemen naar een arts. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, genenlijst ACMG SF v3.3 |
| Geneesmiddelen | Hoe je varianten de respons op geneesmiddelen kunnen veranderen (werkzaamheid, dosis en bijwerkingen), zoals beschreven in klinische farmacogenetische richtlijnen. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygeen risico | Hoe je varianten optellen voor 32 veelvoorkomende ziekten en eigenschappen, vergeleken met de 2.504 mensen van 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Eigenschappen | Haar- en huidskleur met de HIrisPlex-S-modellen, en eigenschappen die van een paar genen afhangen (cafeïne, alcohol, bittere smaak, oorsmeer en andere), elk met de sterkte van het bewijs. | HIrisPlex-S, GWAS Catalog |
| Neanderthaler en Denisovamens | Ongeveer hoeveel van je DNA van neanderthalers en Denisovamensen komt, de archaïsche stukken die je draagt en onderzochte archaïsche varianten met hun effect (die over gezondheid staan bij Gezondheid). | Sprime-resultaten, genomen van Vindija en Denisova |
| Afkomst | Welk deel van je genoom lijkt op elke groep hedendaagse volkeren van de wereld, en de volkeren die het meest op jou lijken, op een globe. | 1000 Genomes, HGDP, SGDP |
| Oude populaties | Je aandelen van westelijke jager-verzamelaars, Anatolische boeren en steppeherders, en de oude groepen en mensen wier DNA het meest op het jouwe lijkt, met hun datering en plaats op een globe. Lijken is niet afstammen. | Allen Ancient DNA Resource (AADR) |
| Jouw eigenschappen in de geschiedenis | Voor goed onderzochte varianten met een zichtbaar effect (ogen, huid, lactase, voeding, immuniteit): wat je draagt, wanneer en met welke mensen elk allel volgens de artikelen elke regio van de wereld bereikte, en hoe vaak het in elke periode in oude genomen voorkwam. | AADR, 1000 Genomes, gepubliceerde studies |
| Haplogroepen | Moederlijke (mitochondriale) en vaderlijke (Y-chromosoom) lijnen, wanneer het bestand die markers heeft, met op een globe waar elke hoofdtak ontstond. | PhyloTree, YFull YTree, YBrowse |
| Familie en partner | Met de bestanden van andere mensen die je daar toestemming voor hebben gegeven (je partner, ouders, broers en zussen of andere familieleden): dragers van dezelfde recessieve ziekten, je twee kopieën gescheiden, en de verwantschap en het DNA dat elk paar deelt. | ClinVar, ClinGen, GenCC |
| Extra's | Bloedverwantschap (stukken homozygotie), geslachtschromosomen, wat imputatie toevoegt, en wat er voor jou is veranderd in een nieuwe ClinVar-release. | De databases van de andere analyses, genetische kaart van HapMap |

De meeste analyses kunnen ook met **imputatie** draaien, die de posities afleidt die je chip niet leest uit de referentiegenomen van 1000 Genomes. Het is optioneel en langzamer, en alles wat is afgeleid wordt als zodanig gemarkeerd en als onbetrouwbaar geteld.

## Je bestand

Het programma opent de ruwe gegevensbestanden van 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA en LivingDNA, VCF-bestanden en eenvoudige tabellen met vier of vijf kolommen: gewoon, gecomprimeerd met gzip (`.gz`) of in een `.zip`, zoals je ze hebt gedownload. Het herkent het referentiegenoom van het bestand (GRCh36, GRCh37 of GRCh38) en verplaatst met de omzettingstabellen van UCSC posities naar GRCh37 waar een analyse dat nodig heeft.

## Privacy en de internetverbinding

- Je DNA-bestand wordt op je computer gelezen en nergens naartoe gestuurd. Er zijn geen gebruikersaccounts, advertenties, analysediensten of telemetrie.
- Het programma maakt alleen verbinding met internet om de databases te downloaden die je kiest en om, wanneer je erom vraagt, te controleren of ze nieuwe versies hebben. Het venster van het programma zelf heeft geen netwerktoegang.
- Als je wilt, bewaart het programma het geopende bestand en de resultaten tussen sessies, zodat je het niet opnieuw hoeft te analyseren. Ze worden versleuteld met een wachtwoord dat je kiest (Argon2id en XChaCha20-Poly1305), of alleen onversleuteld bewaard als je dat aangeeft. Een ander bestand openen, dit bestand sluiten of de optie uitzetten verwijdert ze.

De [gebruiksvoorwaarden](ui/src/legal/nl/terms.md) en het [privacybeleid](ui/src/legal/nl/privacy.md) staan ook in het programma, in elke taal.

## Databases

Er wordt geen enkele database met het programma meegeleverd. Op de pagina **Databases** staan bij elke analyse de openbare databases die ze gebruikt; je downloadt elke database, van zijn oorspronkelijke bron, alleen wanneer je die analyse wilt, en het programma verwerkt hem op je computer. Elke database kan in een eigen map, op elke schijf, worden bewaard.

De groottes verschillen sterk. De databases die de meeste analyses nodig hebben zijn klein, van een paar megabyte tot een paar honderd. Polygeen risico en imputatie hebben de referentiegenomen van 1000 Genomes nodig, ongeveer 15 GB om te downloaden en 3 GB na verwerking. De grootste optionele databases (CADD, gnomAD en de archaïsche genomen) zijn elk 50 tot 85 GB om te downloaden, en veel kleiner na verwerking.

Sommige databases staan alleen niet-commercieel gebruik toe (CADD) of verbieden het verkopen van hun gegevens (ClinPGx). Het programma zegt dat vóór elke download. De licentie van elke database staat in [NOTICE](NOTICE).

## Talen

De interface is beschikbaar in 26 talen. Ze volgt de systeemtaal en is op de eerste pagina te wijzigen. Sommige teksten uit de databanken worden in het Engels getoond.

## Zelf bouwen

Om het programma te bouwen heb je nodig:

- Op Windows: Windows 11 (dat de Microsoft Edge WebView2-runtime bevat) en de Microsoft C++ Build Tools (de werkbelasting “Desktopontwikkeling met C++”).
- Op Linux: de bibliotheken die Tauri nodig heeft. Op Debian, Ubuntu of Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) via rustup: de repository legt de versie (1.99.0) vast in `rust-toolchain.toml`, en rustup installeert die bij het eerste gebruik.
- [Node.js](https://nodejs.org/) 22.12 of nieuwer.

Het is getest op Windows 11 en Linux Mint. Voer dan, vanuit de hoofdmap van de repository (in PowerShell op Windows), uit:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Om het programma in ontwikkelmodus te draaien, ook vanuit de hoofdmap van de repository:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Op Linux: `ui/node_modules/.bin/tauri dev`. Om de installatieprogramma's te bouwen (`src-tauri/tauri.conf.json` somt de doelen op), gebruik je `build` in plaats van `dev`.

## Donaties

OfflineDNAAnalyzer is gratis en bevat geen advertenties. Als je het nuttig vindt en wilt helpen het te onderhouden, kun je een donatie doen via [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) of [GitHub Sponsors](https://github.com/sponsors/javimentallab). Een donatie is vrijwillig en is niet de prijs van het programma: ze geeft geen recht op functies, ondersteuning, updates of extra garanties.

## Meewerken en beveiliging

Fouten, ideeën en wijzigingen: zie [CONTRIBUTING.md](CONTRIBUTING.md). Voeg nooit je DNA-bestand of je resultaten toe aan een issue: issues zijn openbaar. Beveiligingsproblemen gaan privé via [SECURITY.md](SECURITY.md).

## Licentie

OfflineDNAAnalyzer is broncode die beschikbaar is onder de [PolyForm Noncommercial License 1.0.0](LICENSE): je mag het voor elk niet-commercieel doel gebruiken, wijzigen en delen. De licenties van de bibliotheken, gegevens en databases die het gebruikt staan in [NOTICE](NOTICE), en de licentieteksten van de bibliotheken die in het programma zijn ingebouwd staan in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), dat de installatieprogramma's bevatten.
