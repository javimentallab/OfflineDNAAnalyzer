# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · **Magyar** · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![Az OfflineDNAAnalyzer Származás elemzése: egy földgömb, amelyen az országok színe azt mutatja, hogy a genom mekkora része hasonlít az egyes populációkra](web/static/app-ancestry.jpg)

Az OfflineDNAAnalyzer beolvassa a fogyasztói DNS-vizsgálatból (23andMe, AncestryDNA, MyHeritage és mások) letöltött nyers DNS-fájlt, és a saját számítógépén értelmezi. A fájlját soha nem tölti fel sehova: a program csak azért csatlakozik az internetre, hogy letöltse az Ön által választott nyilvános tudományos adatbázisokat az eredeti forrásaikból, és megnézze, van-e belőlük újabb verzió.

Ingyenes asztali program Windowsra és Linuxra, Rustban írva, a [Tauri](https://tauri.app/) felhasználásával. **Töltse le az [offlinednaanalyzer.com](https://offlinednaanalyzer.com/hu/download/) oldalról**, vagy ennek a tárolónak a [kiadásai](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) közül.

> [!IMPORTANT]
> **Az OfflineDNAAnalyzer nem orvostechnikai eszköz, az eredményei nem jelentenek diagnózist.** Kizárólag tájékoztató célt szolgál. A fogyasztói DNS-chipek hibázhatnak, főleg a ritka változatoknál. Minden, ami az egészsége szempontjából számíthat, klinikai vizsgálattal megerősítendő, és orvossal vagy genetikai tanácsadóval meg kell beszélni, mielőtt bármit tenne. A program olyan állapotban érhető el, ahogy van, bármilyen garancia nélkül, és a készítők nem vállalnak felelősséget az eredmények alapján hozott döntésekért.

## Mit elemez

A programnak tizenegy elemzése van.

| Elemzés | Mit mutat | Fő források |
|---|---|---|
| Egészség | Betegséghez kapcsolódó változatok, az egyes eredmények megbízhatósága szerint rendezve (Megbízható, Némi kétség, Megbízhatatlan), valamint jól ismert markerek, például az APOE, a Leiden-faktor, a HFE, az alfa-1-antitripszin, a laktáz és az ABO vércsoport, továbbá a neandervölgyiektől örökölt, egészségre gyakorolt hatásukban tanulmányozott változatok (súlyos COVID-19, 2-es típusú cukorbetegség, fájdalom…). A jelentés kinyomtatható vagy PDF-ként menthető, hogy elvigye az orvoshoz. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, az ACMG SF v3.3 génlistája |
| Gyógyszerek | Hogyan módosíthatják a változatai a gyógyszerekre adott választ (hatékonyság, adag és mellékhatások), ahogy a klinikai farmakogenetikai irányelvek leírják. | CPIC, DPWG, ClinPGx, ClinVar |
| Poligénes kockázat | Hogyan adódnak össze a változatai 32 gyakori betegségnél és tulajdonságnál, az 1000 Genomes 2504 emberéhez hasonlítva. | PGS Catalog, 1000 Genomes |
| Tulajdonságok | Haj- és bőrszín a HIrisPlex-S modellekkel, és néhány génen múló tulajdonságok (koffein, alkohol, keserű íz, fülzsír és mások), mindegyik bizonyítékának erősségével. | HIrisPlex-S, GWAS Catalog |
| Neandervölgyi és denisovai | Nagyjából mekkora része származik a DNS-ének a neandervölgyiektől és denisovaiaktól, az Ön által hordozott archaikus szakaszok, és a tanulmányozott archaikus változatok a hatásukkal (az egészségre vonatkozók az Egészségnél vannak). | Sprime-eredmények, a Vindija és a Denisova genomjai |
| Származás | A genomja mekkora része hasonlít a világ mai népeinek egyes csoportjaira, és mely népekre hasonlít leginkább, egy földgömbön. | 1000 Genomes, HGDP, SGDP |
| Ókori populációk | A nyugati vadászó-gyűjtögetőkből, az anatóliai földművesekből és a sztyeppei pásztorokból való hányadai, valamint azok az ókori csoportok és emberek, akiknek a DNS-e a leginkább hasonlít az Önére, dátumukkal és helyükkel egy földgömbön. A hasonlóság nem leszármazás. | Allen Ancient DNA Resource (AADR) |
| Tulajdonságai a történelemben | Jól tanulmányozott, látható hatású változatoknál (szem, bőr, laktáz, étrend, védekezés): mit hordoz, mikor és mely népekkel jutott el az egyes allél a világ egyes régióiba a cikkek szerint, és mennyire volt gyakori az egyes korszakokban az ókori genomokban. | AADR, 1000 Genomes, közölt vizsgálatok |
| Haplocsoportok | Anyai (mitokondriális) és apai (Y-kromoszóma) vonalak, ha a fájlban megvannak ezek a markerek, egy földgömbön azzal, hogy hol keletkezett az egyes fő ág. | PhyloTree, YFull YTree, YBrowse |
| Család és társ | Más személyek fájljaival, akik ehhez engedélyt adtak Önnek (társa, szülei, testvérei vagy más rokonai): ugyanazon recesszív betegségek hordozói, az Ön két másolata szétválasztva, valamint az egyes párok rokonsága és közös DNS-e. | ClinVar, ClinGen, GenCC |
| Extrák | Vérrokonság (homozigóta szakaszok), nemi kromoszómák, mit ad hozzá az imputálás, és mi változott az Ön számára egy új ClinVar-kiadásban. | A többi elemzés adatbázisai, a HapMap genetikai térképe |

A legtöbb elemzés futtatható **imputálással** is, amely az 1000 Genomes referenciagenomokból kikövetkezteti azokat a pozíciókat, amelyeket a chipje nem olvas. Ez választható és lassabb, és minden kikövetkeztetett jelölve van, és megbízhatatlannak számít.

## A fájlja

A program megnyitja a 23andMe, az AncestryDNA, a MyHeritage, a FamilyTreeDNA és a LivingDNA nyers adatfájljait, a VCF-fájlokat, valamint az egyszerű négy- vagy ötoszlopos táblázatokat: sima, gzip-pel tömörített (`.gz`) vagy `.zip`-be csomagolt formában, ahogy letöltötte őket. Felismeri a fájl referenciagenomját (GRCh36, GRCh37 vagy GRCh38), és az UCSC átváltási táblázataival a pozíciókat a GRCh37-re viszi, ahol egy elemzésnek szüksége van rá.

## Adatvédelem és az internetkapcsolat

- A DNS-fájlját a számítógépén olvassa be a program, és soha nem küldi el sehova. Nincsenek felhasználói fiókok, reklámok, analitika vagy telemetria.
- A program csak az Ön által választott adatbázisok letöltéséhez csatlakozik az internetre, és ahhoz, hogy kérésére megnézze, van-e új verziójuk. Magának a program ablakának nincs hálózati hozzáférése.
- Ha kívánja, a program megőrzi a megnyitott fájlt és az eredményeit a munkamenetek között, hogy ne kelljen újra elemeznie. Az Ön által választott jelszóval titkosítva tárolódnak (Argon2id és XChaCha20-Poly1305), titkosítás nélkül pedig csak akkor, ha így kéri. Másik fájl megnyitása, ennek bezárása vagy az opció kikapcsolása törli őket.

A [Felhasználási feltételek](ui/src/legal/hu/terms.md) és az [Adatvédelmi szabályzat](ui/src/legal/hu/privacy.md) a programban is megtalálhatók, minden nyelven.

## Adatbázisok

Egyetlen adatbázis sincs a programmal. Az **Adatbázisok** oldalon minden elemzés felsorolja a használt nyilvános adatbázisokat; mindegyiket az eredeti forrásából, csak akkor tölti le, ha azt az elemzést akarja, és a program a számítógépén dolgozza fel. Minden adatbázis tartható a saját mappájában, bármelyik lemezen.

A méretek nagyon változóak. A legtöbb elemzéshez szükséges adatbázisok kicsik, néhány megabájttól néhány száz megabájtig. A Poligénes kockázathoz és az imputáláshoz az 1000 Genomes referenciagenomjai kellenek, nagyjából 15 GB letöltés és feldolgozás után 3 GB. A legnagyobb opcionális adatbázisok (CADD, gnomAD és az archaikus genomok) letöltése 50–85 GB egyenként, feldolgozás után sokkal kisebbek.

Egyes adatbázisok csak nem kereskedelmi használatot engedélyeznek (CADD), vagy tiltják az adataik értékesítését (ClinPGx). A program minden letöltés előtt megmondja. Minden adatbázis licence a [NOTICE](NOTICE) fájlban van felsorolva.

## Nyelvek

A felület 26 nyelven érhető el. A rendszer nyelvét használja, és az első oldalon módosítható. Az adatbázisok egyes szövegei angolul jelennek meg.

## Fordítás forráskódból

A program fordításához a következők kellenek:

- Windowson: Windows 11 (amely tartalmazza a Microsoft Edge WebView2 futtatókörnyezetet) és a Microsoft C++ Build Tools („Desktop development with C++” munkaterhelés).
- Linuxon: a Tauri által igényelt könyvtárak. Debianon, Ubuntun vagy Minten: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- A [Rust](https://rustup.rs/) a rustupon keresztül: a tároló a `rust-toolchain.toml` fájlban rögzíti a verziót (1.99.0), és a rustup első használatkor telepíti.
- A [Node.js](https://nodejs.org/) 22.12 vagy újabb.

Windows 11-en és Linux Minten tesztelték. Ezután a tároló gyökeréből (Windowson PowerShellben):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

A program fejlesztői módban való futtatásához, szintén a tároló gyökeréből:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Linuxon `ui/node_modules/.bin/tauri dev`. A telepítők elkészítéséhez (a célokat a `src-tauri/tauri.conf.json` sorolja fel) a `dev` helyett a `build` parancsot használja.

## Adományok

Az OfflineDNAAnalyzer ingyenes, és nem tartalmaz reklámot. Ha hasznos Önnek, és szeretne segíteni a fenntartásában, a [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) vagy a [GitHub Sponsors](https://github.com/sponsors/javimentallab) útján adományozhat. Az adomány önkéntes, és nem a program ára: nem jogosít további funkciókra, támogatásra, frissítésekre vagy garanciákra.

## Közreműködés és biztonság

Hibák, ötletek és módosítások: lásd a [CONTRIBUTING.md](CONTRIBUTING.md) fájlt. Soha ne csatolja a DNS-fájlját vagy az eredményeit egy hibajelentéshez: a hibajelentések nyilvánosak. A biztonsági problémákat privátan a [SECURITY.md](SECURITY.md) útján kell jelenteni.

## Licenc

Az OfflineDNAAnalyzer a [PolyForm Noncommercial License 1.0.0](LICENSE) alatt elérhető forráskód: bármilyen nem kereskedelmi célra használhatja, módosíthatja és megoszthatja. A használt könyvtárak, adatok és adatbázisok licencei a [NOTICE](NOTICE) fájlban vannak felsorolva, a programba épített könyvtárak licencszövegei pedig a [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) fájlban, amelyet a telepítők tartalmaznak.
