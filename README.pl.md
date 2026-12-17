# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Polski**

OfflineDNAAnalyzer odczytuje surowy plik z DNA, który pobierasz po konsumenckim teście DNA (23andMe, AncestryDNA, MyHeritage i inne), i interpretuje go na Twoim własnym komputerze. Twój plik nigdy nie jest nigdzie wysyłany: program łączy się z internetem tylko po to, aby pobrać wybrane przez Ciebie publiczne bazy danych naukowych z ich oryginalnych źródeł i sprawdzić, czy są ich nowsze wersje.

To program na komputery z systemem Windows, napisany w Rust z użyciem [Tauri](https://tauri.app/). Wersja dla Linuksa jest planowana.

> [!IMPORTANT]
> **OfflineDNAAnalyzer nie jest wyrobem medycznym, a jego wyniki nie stanowią diagnozy.** Konsumenckie chipy DNA popełniają błędy, zwłaszcza przy rzadkich wariantach. Wszystko, co może mieć znaczenie dla Twojego zdrowia, trzeba potwierdzić badaniem klinicznym i omówić z lekarzem lub doradcą genetycznym, zanim cokolwiek zrobisz. Program jest udostępniany w stanie, w jakim jest, bez żadnej gwarancji, a jego autorzy nie ponoszą odpowiedzialności za decyzje podjęte na podstawie jego wyników.

## Co analizuje

Program ma dziesięć analiz.

| Analiza | Stan | Co pokazuje | Główne źródła |
|---|---|---|---|
| Zdrowie | Dostępna | Warianty związane z chorobami, uporządkowane według wiarygodności każdego wyniku (Wiarygodny, Pewne wątpliwości, Niewiarygodny), oraz dobrze znane markery, takie jak APOE, czynnik V Leiden, HFE, alfa-1 antytrypsyna, laktaza i grupa krwi ABO, a także warianty odziedziczone po neandertalczykach o zbadanym wpływie na zdrowie (ciężki COVID-19, cukrzyca typu 2, ból…). Raport można wydrukować lub zapisać jako PDF, aby zanieść go do lekarza. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, lista genów ACMG SF v3.3 |
| Leki | Dostępna | Jak Twoje warianty mogą zmieniać odpowiedź na leki (skuteczność, dawkę i działania niepożądane), zgodnie z klinicznymi wytycznymi farmakogenetycznymi. | CPIC, DPWG, ClinPGx, ClinVar |
| Ryzyko poligeniczne | Dostępna | Jak Twoje warianty sumują się dla 32 częstych chorób i cech, w porównaniu z 2504 osobami z 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Cechy | Dostępna | Kolor oczu, włosów i skóry według modeli HIrisPlex-S oraz cechy zależne od kilku genów (kofeina, alkohol, gorzki smak, woskowina i inne), każda z siłą swoich dowodów. | HIrisPlex-S, GWAS Catalog |
| Neandertalczyk i denisowianin | Dostępna | Mniej więcej, ile Twojego DNA pochodzi od neandertalczyków i denisowian, odcinki archaiczne, które nosisz, oraz zbadane warianty archaiczne z ich wpływem (te dotyczące zdrowia są w Zdrowiu). | Wyniki Sprime, genomy z Vindiji i Denisowej |
| Dodatki | Dostępna | Pokrewieństwo rodziców (odcinki homozygotyczności), chromosomy płciowe, pokrewieństwo z plikiem krewnego, co dodaje imputacja i co zmieniło się dla Ciebie w nowym wydaniu ClinVar. | Bazy danych innych analiz, mapa genetyczna HapMap |
| Pochodzenie | Dostępna | Jaka część Twojego genomu przypomina każdą grupę współczesnych ludów świata oraz ludy najbardziej do Ciebie podobne, na globusie. | 1000 Genomes, HGDP, SGDP |
| Dawne populacje | Dostępna | Twoje udziały zachodnich łowców-zbieraczy, rolników z Anatolii i pasterzy ze stepu oraz dawne grupy i osoby, których DNA jest najbardziej podobne do Twojego, z ich datą i miejscem na globusie. Bycie podobnym nie oznacza pochodzenia od nich. | Allen Ancient DNA Resource (AADR) |
| Twoje cechy w historii | Dostępna | Dla dobrze zbadanych wariantów o widocznym skutku (oczy, skóra, laktaza, dieta, odporność): co nosisz, kiedy i z którymi ludami każdy allel dotarł do każdego regionu świata według artykułów oraz jak częsty był w każdym okresie w dawnych genomach. | AADR, 1000 Genomes, opublikowane badania |
| Haplogrupy | Dostępna | Linie matczyna (mitochondrialna) i ojcowska (chromosom Y), gdy plik ma te markery, z miejscem powstania każdej głównej gałęzi na globusie. | PhyloTree, YFull YTree, YBrowse |

Każda analiza z wyjątkiem Haplogrup może też działać z **imputacją**, która wydedukowuje pozycje, których Twój chip nie odczytuje, na podstawie genomów referencyjnych 1000 Genomes. Jest opcjonalna i wolniejsza, a wszystko, co wydedukowano, jest tak oznaczone i liczone jako niewiarygodne.

## Twój plik

Program otwiera surowe pliki z danymi z 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA i LivingDNA, pliki VCF oraz proste tabele o czterech lub pięciu kolumnach: zwykłe, skompresowane gzipem (`.gz`) lub w pliku `.zip`, w takiej postaci, w jakiej je pobrałeś. Rozpoznaje genom referencyjny pliku (GRCh36, GRCh37 lub GRCh38) i za pomocą tabel konwersji UCSC przenosi pozycje do GRCh37, gdy analiza tego potrzebuje.

## Prywatność i połączenie z internetem

- Twój plik z DNA jest odczytywany na Twoim komputerze i nigdy nigdzie nie jest wysyłany.
- Program łączy się z internetem tylko po to, aby pobrać wybrane przez Ciebie bazy danych i sprawdzić, czy mają nowe wersje. Samo okno programu nie ma dostępu do sieci.
- Jeśli chcesz, program zachowuje otwarty plik i jego wyniki między sesjami, abyś nie musiał analizować go ponownie. Są przechowywane bez szyfrowania w folderze ustawień programu. Otwarcie innego pliku, zamknięcie tego lub wyłączenie opcji usuwa je.

## Bazy danych

Żadna baza danych nie jest dołączona do programu. Na stronie **Bazy danych** każda analiza wymienia publiczne bazy danych, z których korzysta; pobierasz każdą z jej oryginalnego źródła dopiero wtedy, gdy chcesz tej analizy, a program przetwarza ją na Twoim komputerze. Każdą bazę danych można przechowywać w jej własnym folderze, na dowolnym dysku.

Rozmiary bardzo się różnią. Bazy danych potrzebne większości analiz są małe, od kilku do kilkuset megabajtów. Ryzyko poligeniczne i imputacja potrzebują genomów referencyjnych 1000 Genomes, około 15 GB do pobrania i 3 GB po przetworzeniu. Największe opcjonalne bazy danych (CADD, gnomAD i genomy archaiczne) mają od 50 do 85 GB każda do pobrania i są znacznie mniejsze po przetworzeniu.

Niektóre bazy danych zezwalają tylko na użytek niekomercyjny (CADD) lub zabraniają sprzedaży swoich danych (ClinPGx, także dla wytycznych DPWG, które publikuje). Program informuje o tym przed każdym pobraniem. Licencja każdej bazy danych jest wymieniona w pliku [NOTICE](NOTICE).

## Języki

Interfejs jest dostępny w 26 językach. Korzysta z języka systemu, a zmienić go można na pierwszej stronie. Niektóre teksty z baz danych są wyświetlane po angielsku.

## Budowanie ze źródeł

Nie ma jeszcze gotowych instalatorów. Aby zbudować program w systemie Windows, potrzebujesz:

- Windows 11 (jedyny system, na którym jak dotąd testowano), który zawiera środowisko uruchomieniowe Microsoft Edge WebView2;
- Microsoft C++ Build Tools (zestaw „Desktop development with C++”);
- [Rust](https://rustup.rs/) przez rustup: repozytorium ustala wersję (1.99.0) w `rust-toolchain.toml`, a rustup instaluje ją przy pierwszym użyciu;
- [Node.js](https://nodejs.org/) w wersji 22.12 lub nowszej.

Następnie, z głównego katalogu repozytorium, w PowerShellu:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Aby uruchomić program w trybie deweloperskim, również z głównego katalogu repozytorium:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Aby zbudować instalator (`src-tauri/tauri.conf.json` wymienia cele):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Licencja

OfflineDNAAnalyzer to kod źródłowy dostępny na licencji [PolyForm Noncommercial License 1.0.0](LICENSE): możesz go używać, zmieniać i udostępniać w dowolnym celu niekomercyjnym. Licencje bibliotek, danych i baz danych, z których korzysta, są wymienione w pliku [NOTICE](NOTICE).
