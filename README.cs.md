# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · **Čeština** · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![Analýza Původ v programu OfflineDNAAnalyzer: glóbus se zeměmi obarvenými podle toho, jak moc se genom podobá každé populaci](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer čte surový soubor s DNA, který si stáhnete z komerčního testu DNA (23andMe, AncestryDNA, MyHeritage a dalších), a vyhodnocuje jej ve vašem vlastním počítači. Váš soubor se nikam nenahrává: program se připojuje k internetu jen proto, aby z původních zdrojů stáhl veřejné vědecké databáze, které si vyberete, a aby zjistil, zda existují jejich novější verze.

Je to bezplatný desktopový program pro Windows a Linux, napsaný v jazyce Rust s [Tauri](https://tauri.app/). **Stáhněte si ho z [offlinednaanalyzer.com](https://offlinednaanalyzer.com/cs/download/)** nebo z [vydání](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) tohoto repozitáře.

> [!IMPORTANT]
> **OfflineDNAAnalyzer není zdravotnický prostředek a jeho výsledky nejsou diagnóza.** Jeho účel je výhradně informativní. Spotřebitelské DNA čipy dělají chyby, především u vzácných variant. Cokoli, co by mohlo mít význam pro vaše zdraví, je třeba potvrdit klinickým testem a probrat s lékařem nebo genetickým poradcem dříve, než podle toho začnete jednat. Program je poskytován tak, jak je, bez jakékoli záruky, a jeho autoři nenesou odpovědnost za rozhodnutí učiněná na základě jeho výsledků.

## Co analyzuje

Program má jedenáct analýz.

| Analýza | Co ukazuje | Hlavní zdroje |
|---|---|---|
| Zdraví | Varianty související s nemocemi, seřazené podle spolehlivosti každého výsledku (Spolehlivé, S určitou pochybností, Nespolehlivé), a dobře známé markery jako APOE, faktor V Leiden, HFE, alfa-1 antitrypsin, laktáza a krevní skupina AB0, a varianty zděděné od neandrtálců se zkoumaným vlivem na zdraví (těžký covid-19, cukrovka 2. typu, bolest…). Zprávu lze vytisknout nebo uložit jako PDF a vzít k lékaři. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, seznam genů ACMG SF v3.3 |
| Léky | Jak vaše varianty mohou měnit odpověď na léky (účinnost, dávku a nežádoucí účinky), jak je popisují klinická farmakogenetická doporučení. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygenní riziko | Jak se vaše varianty sčítají u 32 běžných nemocí a znaků, ve srovnání s 2 504 lidmi z 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Znaky | Barva vlasů a pleti podle modelů HIrisPlex-S a znaky, které závisejí na několika genech (kofein, alkohol, hořká chuť, ušní maz a další), každý se sílou svého důkazu. | HIrisPlex-S, GWAS Catalog |
| Neandrtálci a denisované | Zhruba kolik vaší DNA pochází od neandrtálců a denisovanů, archaické úseky, které nesete, a zkoumané archaické varianty s jejich účinkem (ty, které se týkají zdraví, jsou ve Zdraví). | Výsledky Sprime, genomy z Vindije a Denisovy jeskyně |
| Původ | Jak moc se váš genom podobá každé skupině současných národů světa a kterým národům se podobáte nejvíc, na glóbu. | 1000 Genomes, HGDP, SGDP |
| Dávné populace | Vaše podíly západních lovců a sběračů, anatolských zemědělců a stepních pastevců a dávné skupiny a lidé, jejichž DNA se vaší nejvíce podobá, s datem a místem na glóbu. Podobat se neznamená z nich pocházet. | Allen Ancient DNA Resource (AADR) |
| Vaše znaky v dějinách | U dobře prozkoumaných variant s viditelným účinkem (oči, pleť, laktáza, strava, imunita): co nesete, kdy a s jakými národy dorazila každá alela do každého regionu světa podle článků a jak běžná byla v každém období v dávných genomech. | AADR, 1000 Genomes, publikované studie |
| Haploskupiny | Mateřská (mitochondriální) a otcovská (chromozom Y) linie, pokud má soubor tyto markery, s tím, kde vznikla každá hlavní větev, na glóbu. | PhyloTree, YFull YTree, YBrowse |
| Rodina a partner | Se soubory dalších lidí, kteří vám k tomu dali svolení (partnera, rodičů, sourozenců nebo jiných příbuzných): recesivní nemoci, které nesete vy i druhá osoba, vaše dvě kopie od sebe oddělené a příbuznost a DNA, kterou sdílí každá dvojice. | ClinVar, ClinGen, GenCC |
| Doplňky | Příbuzenství (úseky homozygotnosti), pohlavní chromozomy, co přidává imputace a co se pro vás změnilo v nové verzi ClinVaru. | Databáze ostatních analýz, genetická mapa HapMap |

Většina analýz může běžet také s **imputací**, která odvozuje pozice, jež váš čip nečte, z referenčních genomů 1000 Genomes. Je volitelná a pomalejší a vše odvozené je jako takové označeno a počítá se jako nespolehlivé.

## Váš soubor

Program otevírá surové soubory 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA a LivingDNA, soubory VCF a jednoduché tabulky o čtyřech nebo pěti sloupcích: prosté, komprimované gzipem (`.gz`) nebo uvnitř `.zip`, tak jak jste je stáhli. Rozpozná referenční genom souboru (GRCh36, GRCh37 nebo GRCh38) a pomocí převodních tabulek UCSC přesune pozice na GRCh37, kde to analýza potřebuje.

## Soukromí a připojení k internetu

- Váš soubor s DNA se čte ve vašem počítači a nikdy se nikam neposílá. Nejsou tu uživatelské účty, reklamy, analytika ani telemetrie.
- Program se připojuje k internetu jen proto, aby stáhl databáze, které si vyberete, a zjistil, když o to požádáte, zda mají nové verze. Okno programu samo nemá přístup k síti.
- Pokud chcete, program uchovává otevřený soubor a jeho výsledky mezi relacemi, takže je nemusíte analyzovat znovu. Ukládají se zašifrované heslem, které si zvolíte (Argon2id a XChaCha20-Poly1305), nebo nešifrované, jen pokud o to výslovně požádáte. Otevřením jiného souboru, zavřením tohoto nebo vypnutím volby se smažou.

[Podmínky použití](ui/src/legal/cs/terms.md) a [zásady ochrany osobních údajů](ui/src/legal/cs/privacy.md) jsou také v programu, ve všech jazycích.

## Databáze

Žádná databáze se programem nedodává. Na stránce **Databáze** každá analýza uvádí veřejné databáze, které používá; každou si stáhnete z jejího původního zdroje, jen když tuto analýzu chcete, a program ji zpracuje ve vašem počítači. Každou databázi lze uchovávat ve vlastní složce, na libovolném disku.

Velikosti se hodně liší. Databáze, které potřebuje většina analýz, jsou malé, od několika megabajtů po několik set. Polygenní riziko a imputace potřebují referenční genomy 1000 Genomes, ke stažení asi 15 GB a po zpracování 3 GB. Největší volitelné databáze (CADD, gnomAD a archaické genomy) mají ke stažení 50 až 85 GB každá a po zpracování mnohem méně.

Některé databáze povolují jen nekomerční použití (CADD) nebo zakazují prodej svých dat (ClinPGx). Program to uvede před každým stažením. Licence každé databáze je uvedena v souboru [NOTICE](NOTICE).

## Jazyky

Rozhraní je k dispozici v 26 jazycích. Řídí se jazykem systému a změnit ho lze na první stránce. Některé texty z databází se zobrazují anglicky.

## Sestavení ze zdrojového kódu

K sestavení programu potřebujete:

- Ve Windows: Windows 11 (které obsahují běhové prostředí Microsoft Edge WebView2) a Microsoft C++ Build Tools (úloha „Desktop development with C++“).
- V Linuxu: knihovny, které Tauri potřebuje. V Debianu, Ubuntu nebo Mintu: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) přes rustup: repozitář pevně stanoví verzi (1.99.0) v `rust-toolchain.toml` a rustup ji při prvním použití nainstaluje.
- [Node.js](https://nodejs.org/) 22.12 nebo novější.

Program byl testován ve Windows 11 a v Linux Mintu. Potom z kořene repozitáře (ve Windows v PowerShellu):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Chcete-li program spustit ve vývojovém režimu, také z kořene repozitáře:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

V Linuxu `ui/node_modules/.bin/tauri dev`. Instalátory se sestaví pomocí `build` místo `dev` (cíle uvádí `src-tauri/tauri.conf.json`).

## Dary

OfflineDNAAnalyzer je bezplatný a neobsahuje reklamy. Pokud vám je užitečný a chcete pomoci s jeho údržbou, můžete poslat dar přes [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) nebo [GitHub Sponsors](https://github.com/sponsors/javimentallab). Dar je dobrovolný a není cenou programu: nezakládá nárok na další funkce, podporu, aktualizace ani záruky.

## Přispívání a bezpečnost

Chyby, nápady a změny: viz [CONTRIBUTING.md](CONTRIBUTING.md). Nikdy k hlášení nepřikládejte svůj soubor s DNA ani své výsledky: hlášení jsou veřejná. Bezpečnostní problémy se hlásí soukromě přes [SECURITY.md](SECURITY.md).

## Licence

OfflineDNAAnalyzer je zdrojový kód dostupný pod licencí [PolyForm Noncommercial License 1.0.0](LICENSE): můžete jej používat, měnit a sdílet pro jakýkoli nekomerční účel. Licence knihoven, dat a databází, které používá, jsou uvedeny v souboru [NOTICE](NOTICE) a texty licencí knihoven zabudovaných v programu jsou v [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), které instalátory obsahují.
