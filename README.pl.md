# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · **Polski** · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![Analiza Pochodzenie w OfflineDNAAnalyzer: globus z krajami pokolorowanymi według tego, jak bardzo genom przypomina każdą populację](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer odczytuje surowy plik z DNA, który pobierasz po konsumenckim teście DNA (23andMe, AncestryDNA, MyHeritage i inne), i interpretuje go na Twoim własnym komputerze. Twój plik nigdy nie jest nigdzie wysyłany: program łączy się z internetem tylko po to, aby pobrać wybrane przez Ciebie publiczne bazy danych naukowych z ich oryginalnych źródeł i sprawdzić, czy są ich nowsze wersje.

To bezpłatny program na komputery z systemem Windows i Linux, napisany w Rust z użyciem [Tauri](https://tauri.app/). **Pobierz go z [offlinednaanalyzer.com](https://offlinednaanalyzer.com/pl/download/)** lub z [wydań](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) tego repozytorium.

> [!IMPORTANT]
> **OfflineDNAAnalyzer nie jest wyrobem medycznym, a jego wyniki nie stanowią diagnozy.** Ma charakter wyłącznie informacyjny. Konsumenckie chipy DNA popełniają błędy, zwłaszcza przy rzadkich wariantach. Wszystko, co może mieć znaczenie dla Twojego zdrowia, trzeba potwierdzić badaniem klinicznym i omówić z lekarzem lub doradcą genetycznym, zanim cokolwiek zrobisz. Program jest udostępniany w stanie, w jakim jest, bez żadnej gwarancji, a jego autorzy nie ponoszą odpowiedzialności za decyzje podjęte na podstawie jego wyników.

## Co analizuje

Program ma jedenaście analiz.

| Analiza | Co pokazuje | Główne źródła |
|---|---|---|
| Zdrowie | Warianty związane z chorobami, uporządkowane według wiarygodności każdego wyniku (Wiarygodny, Pewne wątpliwości, Niewiarygodny), oraz dobrze znane markery, takie jak APOE, czynnik V Leiden, HFE, alfa-1 antytrypsyna, laktaza i grupa krwi ABO, a także warianty odziedziczone po neandertalczykach o zbadanym wpływie na zdrowie (ciężki COVID-19, cukrzyca typu 2, ból…). Raport można wydrukować lub zapisać jako PDF, aby zanieść go do lekarza. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, lista genów ACMG SF v3.3 |
| Leki | Jak Twoje warianty mogą zmieniać odpowiedź na leki (skuteczność, dawkę i działania niepożądane), zgodnie z klinicznymi wytycznymi farmakogenetycznymi. | CPIC, DPWG, ClinPGx, ClinVar |
| Ryzyko poligeniczne | Jak Twoje warianty sumują się dla 32 częstych chorób i cech, w porównaniu z 2504 osobami z 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Cechy | Kolor włosów i skóry według modeli HIrisPlex-S oraz cechy zależne od kilku genów (kofeina, alkohol, gorzki smak, woskowina i inne), każda z siłą swoich dowodów. | HIrisPlex-S, GWAS Catalog |
| Neandertalczyk i denisowianin | Mniej więcej, ile Twojego DNA pochodzi od neandertalczyków i denisowian, odcinki archaiczne, które nosisz, oraz zbadane warianty archaiczne z ich wpływem (te dotyczące zdrowia są w Zdrowiu). | Wyniki Sprime, genomy z Vindiji i Denisowej |
| Pochodzenie | Jaka część Twojego genomu przypomina każdą grupę współczesnych ludów świata oraz ludy najbardziej do Ciebie podobne, na globusie. | 1000 Genomes, HGDP, SGDP |
| Dawne populacje | Twoje udziały zachodnich łowców-zbieraczy, rolników z Anatolii i pasterzy ze stepu oraz dawne grupy i osoby, których DNA jest najbardziej podobne do Twojego, z ich datą i miejscem na globusie. Bycie podobnym nie oznacza pochodzenia od nich. | Allen Ancient DNA Resource (AADR) |
| Twoje cechy w historii | Dla dobrze zbadanych wariantów o widocznym skutku (oczy, skóra, laktaza, dieta, odporność): co nosisz, kiedy i z którymi ludami każdy allel dotarł do każdego regionu świata według artykułów oraz jak częsty był w każdym okresie w dawnych genomach. | AADR, 1000 Genomes, opublikowane badania |
| Haplogrupy | Linie matczyna (mitochondrialna) i ojcowska (chromosom Y), gdy plik ma te markery, z miejscem powstania każdej głównej gałęzi na globusie. | PhyloTree, YFull YTree, YBrowse |
| Rodzina i partner | Z plikami innych osób, które udzieliły Ci na to zgody (partnera, rodziców, rodzeństwa lub innych krewnych): nosiciele tych samych chorób recesywnych, Twoje dwie kopie rozdzielone oraz pokrewieństwo i DNA, które dzieli każda para. | ClinVar, ClinGen, GenCC |
| Dodatki | Pokrewieństwo rodziców (odcinki homozygotyczności), chromosomy płciowe, co dodaje imputacja i co zmieniło się dla Ciebie w nowym wydaniu ClinVar. | Bazy danych innych analiz, mapa genetyczna HapMap |

Większość analiz może też działać z **imputacją**, która wydedukowuje pozycje, których Twój chip nie odczytuje, na podstawie genomów referencyjnych 1000 Genomes. Jest opcjonalna i wolniejsza, a wszystko, co wydedukowano, jest tak oznaczone i liczone jako niewiarygodne.

## Twój plik

Program otwiera surowe pliki z danymi z 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA i LivingDNA, pliki VCF oraz proste tabele o czterech lub pięciu kolumnach: zwykłe, skompresowane gzipem (`.gz`) lub w pliku `.zip`, w takiej postaci, w jakiej je pobrałeś. Rozpoznaje genom referencyjny pliku (GRCh36, GRCh37 lub GRCh38) i za pomocą tabel konwersji UCSC przenosi pozycje do GRCh37, gdy analiza tego potrzebuje.

## Prywatność i połączenie z internetem

- Twój plik z DNA jest odczytywany na Twoim komputerze i nigdy nigdzie nie jest wysyłany. Nie ma kont użytkowników, reklam, analityki ani telemetrii.
- Program łączy się z internetem tylko po to, aby pobrać wybrane przez Ciebie bazy danych i sprawdzić, gdy o to poprosisz, czy mają nowe wersje. Samo okno programu nie ma dostępu do sieci.
- Jeśli chcesz, program zachowuje otwarty plik i jego wyniki między sesjami, abyś nie musiał analizować go ponownie. Są szyfrowane hasłem, które wybierasz (Argon2id i XChaCha20-Poly1305), a bez szyfrowania są przechowywane tylko wtedy, gdy tak zdecydujesz. Otwarcie innego pliku, zamknięcie tego lub wyłączenie opcji usuwa je.

[Warunki korzystania](ui/src/legal/pl/terms.md) i [polityka prywatności](ui/src/legal/pl/privacy.md) są dostępne również w programie, w każdym języku.

## Bazy danych

Żadna baza danych nie jest dołączona do programu. Na stronie **Bazy danych** każda analiza wymienia publiczne bazy danych, z których korzysta; pobierasz każdą z jej oryginalnego źródła dopiero wtedy, gdy chcesz tej analizy, a program przetwarza ją na Twoim komputerze. Każdą bazę danych można przechowywać w jej własnym folderze, na dowolnym dysku.

Rozmiary bardzo się różnią. Bazy danych potrzebne większości analiz są małe, od kilku do kilkuset megabajtów. Ryzyko poligeniczne i imputacja potrzebują genomów referencyjnych 1000 Genomes, około 15 GB do pobrania i 3 GB po przetworzeniu. Największe opcjonalne bazy danych (CADD, gnomAD i genomy archaiczne) mają od 50 do 85 GB każda do pobrania i są znacznie mniejsze po przetworzeniu.

Niektóre bazy danych zezwalają tylko na użytek niekomercyjny (CADD) lub zabraniają sprzedaży swoich danych (ClinPGx). Program informuje o tym przed każdym pobraniem. Licencja każdej bazy danych jest wymieniona w pliku [NOTICE](NOTICE).

## Języki

Interfejs jest dostępny w 26 językach. Korzysta z języka systemu, a zmienić go można na pierwszej stronie. Niektóre teksty z baz danych są wyświetlane po angielsku.

## Budowanie ze źródeł

Aby zbudować program, potrzebujesz:

- W systemie Windows: Windows 11 (który zawiera środowisko uruchomieniowe Microsoft Edge WebView2) oraz Microsoft C++ Build Tools (zestaw „Programowanie aplikacji klasycznych w języku C++”).
- W systemie Linux: bibliotek, których potrzebuje Tauri. W Debian, Ubuntu lub Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) przez rustup: repozytorium ustala wersję (1.99.0) w `rust-toolchain.toml`, a rustup instaluje ją przy pierwszym użyciu.
- [Node.js](https://nodejs.org/) w wersji 22.12 lub nowszej.

Program testowano w Windows 11 i Linux Mint. Następnie, z głównego katalogu repozytorium (w systemie Windows w PowerShellu):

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

W systemie Linux: `ui/node_modules/.bin/tauri dev`. Aby zbudować instalatory (`src-tauri/tauri.conf.json` wymienia cele), użyj `build` zamiast `dev`.

## Darowizny

OfflineDNAAnalyzer jest bezpłatny i nie zawiera reklam. Jeśli okazał się dla Ciebie przydatny i chcesz pomóc go utrzymać, możesz przekazać darowiznę przez [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) lub [GitHub Sponsors](https://github.com/sponsors/javimentallab). Darowizna jest dobrowolna i nie stanowi ceny programu: nie uprawnia do dodatkowych funkcji, wsparcia, aktualizacji ani gwarancji.

## Współtworzenie i bezpieczeństwo

Błędy, pomysły i zmiany: zobacz [CONTRIBUTING.md](CONTRIBUTING.md). Nigdy nie dołączaj swojego pliku z DNA ani swoich wyników do zgłoszenia: zgłoszenia są publiczne. Problemy z bezpieczeństwem zgłasza się prywatnie zgodnie z [SECURITY.md](SECURITY.md).

## Licencja

OfflineDNAAnalyzer to kod źródłowy dostępny na licencji [PolyForm Noncommercial License 1.0.0](LICENSE): możesz go używać, zmieniać i udostępniać w dowolnym celu niekomercyjnym. Licencje bibliotek, danych i baz danych, z których korzysta, są wymienione w pliku [NOTICE](NOTICE), a teksty licencji bibliotek wbudowanych w program znajdują się w pliku [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), który dołączają instalatory.
