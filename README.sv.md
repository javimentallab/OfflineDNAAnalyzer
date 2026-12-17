# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Svenska**

OfflineDNAAnalyzer läser den rådatafil som du laddar ner från ett DNA-test för konsumenter (23andMe, AncestryDNA, MyHeritage och andra) och tolkar den på din egen dator. Din fil laddas aldrig upp någonstans: programmet ansluter till internet bara för att ladda ner de offentliga vetenskapliga databaser du väljer, från deras ursprungliga källor, och för att kontrollera om det finns nyare versioner av dem.

Det är ett skrivbordsprogram för Windows, skrivet i Rust med [Tauri](https://tauri.app/). En version för Linux är planerad.

> [!IMPORTANT]
> **OfflineDNAAnalyzer är inte en medicinteknisk produkt och dess resultat är ingen diagnos.** DNA-chip för konsumenter gör fel, framför allt vid sällsynta varianter. Allt som kan vara viktigt för din hälsa måste bekräftas med ett kliniskt test och diskuteras med en läkare eller genetisk vägledare innan du agerar på det. Programmet tillhandahålls i befintligt skick, utan någon garanti, och dess upphovspersoner tar inget ansvar för beslut som fattas utifrån resultaten.

## Vad den analyserar

Programmet har tio analyser.

| Analys | Status | Vad den visar | Huvudsakliga källor |
|---|---|---|---|
| Hälsa | Tillgänglig | Varianter som har med sjukdom att göra, sorterade efter hur tillförlitligt varje resultat är (Tillförlitligt, Viss tvekan, Otillförlitligt), och välkända markörer som APOE, faktor V Leiden, HFE, alfa-1-antitrypsin, laktas och ABO-blodgruppen, samt varianter som ärvts från neandertalare med en studerad effekt på hälsan (svår covid-19, typ 2-diabetes, smärta…). En rapport kan skrivas ut eller sparas som PDF för att tas med till en läkare. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, genlistan ACMG SF v3.3 |
| Läkemedel | Tillgänglig | Hur dina varianter kan ändra svaret på läkemedel (effekt, dos och biverkningar), så som kliniska riktlinjer för farmakogenetik beskriver det. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygen risk | Tillgänglig | Hur dina varianter summeras för 32 vanliga sjukdomar och egenskaper, jämfört med de 2 504 personerna i 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Egenskaper | Tillgänglig | Ögon-, hår- och hudfärg med HIrisPlex-S-modellerna, och egenskaper som beror på några få gener (koffein, alkohol, bitter smak, öronvax och andra), var och en med styrkan i sin evidens. | HIrisPlex-S, GWAS Catalog |
| Neandertalare och denisovaner | Tillgänglig | Ungefär hur mycket av ditt DNA som kommer från neandertalare och denisovaner, de arkaiska sträckor du bär och studerade arkaiska varianter med deras effekt (de som rör hälsa finns under Hälsa). | Sprime-resultat, genomen från Vindija och Denisova |
| Extra | Tillgänglig | Släktskap (körningar av homozygositet), könskromosomer, släktskap med en släktings fil, vad imputering tillför och vad som ändrats för dig i en ny ClinVar-version. | Databaserna från de andra analyserna, HapMaps genetiska karta |
| Härkomst | Tillgänglig | Hur mycket av ditt genom som liknar varje grupp av nutida folk i världen, och de folk som liknar dig mest, på en jordglob. | 1000 Genomes, HGDP, SGDP |
| Forntida befolkningar | Tillgänglig | Dina andelar av västeuropeiska jägare-samlare, anatoliska bönder och stäppherdar, och de forntida grupper och människor vars DNA liknar ditt mest, med deras datum och plats på en jordglob. Att vara lik är inte att härstamma från dem. | Allen Ancient DNA Resource (AADR) |
| Dina egenskaper genom historien | Tillgänglig | För väl studerade varianter med en synlig effekt (ögon, hud, laktas, kost, immunitet): vad du bär, när och med vilka folk varje allel nådde varje region i världen enligt artiklarna, och hur vanlig den var under varje period i forntida genom. | AADR, 1000 Genomes, publicerade studier |
| Haplogrupper | Tillgänglig | Moderns (mitokondriella) och faderns (Y-kromosomens) linjer, när filen har de markörerna, med var varje huvudgren uppstod på en jordglob. | PhyloTree, YFull YTree, YBrowse |

Varje analys utom Haplogrupper kan också köras med **imputering**, som härleder de positioner som ditt chip inte läser utifrån referensgenomen i 1000 Genomes. Det är valfritt och långsammare, och allt som härleds markeras som sådant och räknas som otillförlitligt.

## Din fil

Programmet öppnar rådatafilerna från 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA och LivingDNA, VCF-filer och enkla tabeller med fyra eller fem kolumner: vanliga, komprimerade med gzip (`.gz`) eller i en `.zip`, så som du laddade ner dem. Det känner igen filens referensgenom (GRCh36, GRCh37 eller GRCh38) och flyttar, med UCSC:s omvandlingstabeller, positioner till GRCh37 där en analys behöver det.

## Integritet och internetanslutningen

- Din DNA-fil läses på din dator och skickas aldrig någonstans.
- Programmet ansluter till internet bara för att ladda ner de databaser du väljer och för att kontrollera om de har nya versioner. Programmets eget fönster har ingen nätverksåtkomst.
- Om du vill behåller programmet den öppna filen och dess resultat mellan sessioner, så att du slipper analysera den igen. De lagras okrypterade i programmets inställningsmapp. Om du öppnar en annan fil, stänger den här eller stänger av alternativet raderas de.

## Databaser

Ingen databas följer med programmet. På sidan **Databaser** listar varje analys de offentliga databaser den använder; du laddar ner var och en, från dess ursprungliga källa, först när du vill ha den analysen, och programmet bearbetar den på din dator. Varje databas kan förvaras i en egen mapp, på vilken disk som helst.

Storlekarna varierar mycket. De databaser som de flesta analyser behöver är små, från några megabyte till några hundra. Polygen risk och imputering kräver referensgenomen i 1000 Genomes, cirka 15 GB att ladda ner och 3 GB när de är bearbetade. De största valfria databaserna (CADD, gnomAD och de arkaiska genomen) är 50 till 85 GB var att ladda ner, och mycket mindre när de är bearbetade.

Vissa databaser tillåter bara icke-kommersiellt bruk (CADD) eller förbjuder försäljning av sina data (ClinPGx, även för de DPWG-riktlinjer den publicerar). Programmet säger det före varje nedladdning. Licensen för varje databas finns listad i [NOTICE](NOTICE).

## Språk

Gränssnittet finns på 26 språk. Det följer systemets språk och kan ändras på första sidan. Vissa texter från databaserna visas på engelska.

## Bygga från källkod

Det finns ännu inga färdiga installationsprogram. För att bygga programmet i Windows behöver du:

- Windows 11 (det enda system det har testats på hittills), som innehåller körmiljön Microsoft Edge WebView2;
- Microsoft C++ Build Tools (arbetsbelastningen ”Desktop development with C++”);
- [Rust](https://rustup.rs/) via rustup: förvaret fastställer versionen (1.99.0) i `rust-toolchain.toml`, och rustup installerar den vid första användningen;
- [Node.js](https://nodejs.org/) 22.12 eller senare.

Kör sedan, från förvarets rot, i PowerShell:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

För att köra programmet i utvecklingsläge, också från förvarets rot:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

För att bygga installationsprogrammet (`src-tauri/tauri.conf.json` listar målen):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Bidra och säkerhet

Buggar, idéer och ändringar: se [CONTRIBUTING.md](CONTRIBUTING.md). Bifoga aldrig din DNA-fil eller dina resultat till ett ärende: ärenden är offentliga. Säkerhetsproblem skickas privat via [SECURITY.md](SECURITY.md).

## Licens

OfflineDNAAnalyzer är källkod som är tillgänglig under [PolyForm Noncommercial License 1.0.0](LICENSE): du får använda, ändra och dela den för vilket icke-kommersiellt ändamål som helst. Licenserna för de bibliotek, data och databaser den använder finns listade i [NOTICE](NOTICE), och licenstexterna för de bibliotek som är inbyggda i programmet finns i [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), som installationsprogrammen innehåller.
