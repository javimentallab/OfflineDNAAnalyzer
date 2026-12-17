# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Suomi**

OfflineDNAAnalyzer lukee raa'an DNA-tiedoston, jonka lataat kuluttajille tarkoitetusta DNA-testistä (23andMe, AncestryDNA, MyHeritage ja muut), ja tulkitsee sen omalla tietokoneellasi. Tiedostoasi ei koskaan lähetetä minnekään: ohjelma ottaa yhteyden internetiin vain ladatakseen valitsemasi julkiset tieteelliset tietokannat niiden alkuperäisistä lähteistä ja tarkistaakseen, onko niistä uudempia versioita.

Se on Windowsille tarkoitettu työpöytäohjelma, joka on kirjoitettu Rustilla [Taurin](https://tauri.app/) avulla. Linux-versio on suunnitteilla.

> [!IMPORTANT]
> **OfflineDNAAnalyzer ei ole lääkinnällinen laite, eivätkä sen tulokset ole diagnoosi.** Kuluttajille tarkoitetut DNA-sirut tekevät virheitä, etenkin harvinaisten varianttien kohdalla. Kaikki, millä voi olla merkitystä terveydellesi, on varmistettava kliinisellä testillä ja käytävä läpi lääkärin tai perinnöllisyysneuvojan kanssa ennen kuin toimit sen perusteella. Ohjelma tarjotaan sellaisenaan ilman minkäänlaista takuuta, eivätkä sen tekijät vastaa tulosten perusteella tehdyistä päätöksistä.

## Mitä se analysoi

Ohjelmassa on kymmenen analyysiä.

| Analyysi | Tila | Mitä se näyttää | Pääasialliset lähteet |
|---|---|---|---|
| Terveys | Saatavilla | Sairauksiin liittyvät variantit, lajiteltuna sen mukaan, kuinka luotettava kukin tulos on (Luotettava, Jonkin verran epäilyä, Epäluotettava), sekä tunnetut markkerit kuten APOE, faktori V Leiden, HFE, alfa-1-antitrypsiini, laktaasi ja ABO-veriryhmä, sekä neandertalinihmisiltä peritty variantit, joiden vaikutusta terveyteen on tutkittu (vakava COVID-19, tyypin 2 diabetes, kipu…). Raportin voi tulostaa tai tallentaa PDF-tiedostona vietäväksi lääkärille. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3 -geeniluettelo |
| Lääkkeet | Saatavilla | Miten varianttisi voivat muuttaa lääkkeiden vastetta (teho, annos ja haittavaikutukset), sellaisena kuin kliiniset farmakogenetiikan suositukset sen kuvaavat. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygeeninen riski | Saatavilla | Miten varianttisi summautuvat 32 yleisessä sairaudessa ja ominaisuudessa verrattuna 1000 Genomesin 2 504 ihmiseen. | PGS Catalog, 1000 Genomes |
| Ominaisuudet | Saatavilla | Silmien, hiusten ja ihon väri HIrisPlex-S-malleilla sekä muutamasta geenistä riippuvat ominaisuudet (kofeiini, alkoholi, karvas maku, korvavaha ja muut), kukin näyttönsä vahvuuden kanssa. | HIrisPlex-S, GWAS Catalog |
| Neandertalinihminen ja denisovanihminen | Saatavilla | Likimäärin kuinka suuri osa DNA:stasi on peräisin neandertalinihmisiltä ja denisovanihmisiltä, kantamasi arkaaiset jaksot ja tutkitut arkaaiset variantit vaikutuksineen (terveyttä koskevat ovat Terveys-osiossa). | Sprime-tulokset, Vindijan ja Denisovan genomit |
| Lisäosat | Saatavilla | Sukulaisavioliitto (homotsygotiajaksot), sukupuolikromosomit, sukulaisuus sukulaisen tiedostoon, mitä imputaatio lisää ja mikä muuttui kohdallasi uudessa ClinVar-julkaisussa. | Muiden analyysien tietokannat, HapMapin geneettinen kartta |
| Syntyperä | Saatavilla | Kuinka suuri osa genomistasi muistuttaa kutakin maailman nykykansojen ryhmää, ja sinua eniten muistuttavat kansat maapallolla. | 1000 Genomes, HGDP, SGDP |
| Muinaiset väestöt | Saatavilla | Osuutesi läntisistä metsästäjä-keräilijöistä, Anatolian maanviljelijöistä ja aroalueen paimentolaisista sekä muinaiset ryhmät ja ihmiset, joiden DNA muistuttaa omaasi eniten, päivämäärineen ja paikkoineen maapallolla. Samankaltaisuus ei ole polveutumista heistä. | Allen Ancient DNA Resource (AADR) |
| Ominaisuutesi historiassa | Saatavilla | Hyvin tutkituille, näkyvän vaikutuksen variantteille (silmät, iho, laktaasi, ruokavalio, immuniteetti): mitä kannat, milloin ja minkä kansojen mukana kukin alleeli saapui kullekin maailman alueelle artikkelien mukaan, ja kuinka yleinen se oli kunakin ajanjaksona muinaisissa genomeissa. | AADR, 1000 Genomes, julkaistut tutkimukset |
| Haploryhmät | Saatavilla | Äidinpuoleiset (mitokondrio) ja isänpuoleiset (Y-kromosomi) linjat, kun tiedostossa on nuo markkerit, sekä se, missä kukin päähaara syntyi, maapallolla. | PhyloTree, YFull YTree, YBrowse |

Jokainen analyysi Haploryhmiä lukuun ottamatta voidaan ajaa myös **imputaatiolla**, joka päättelee kohdat, joita siru ei lue, 1000 Genomesin vertailugenomeista. Se on valinnainen ja hitaampi, ja kaikki pääteltyä merkitään sellaiseksi ja lasketaan epäluotettavaksi.

## Tiedostosi

Ohjelma avaa 23andMen, AncestryDNA:n, MyHeritagen, FamilyTreeDNA:n ja LivingDNA:n raakatiedostot, VCF-tiedostot ja yksinkertaiset neli- tai viisisarakkeiset taulukot: pakkaamattomina, gzipillä pakattuina (`.gz`) tai `.zip`-tiedoston sisällä, sellaisina kuin latasit ne. Se tunnistaa tiedoston referenssigenomin (GRCh36, GRCh37 tai GRCh38) ja siirtää UCSC:n muunnostaulukoilla kohdat GRCh37:ään, kun analyysi sitä tarvitsee.

## Yksityisyys ja internet-yhteys

- DNA-tiedostosi luetaan tietokoneellasi, eikä sitä koskaan lähetetä minnekään.
- Ohjelma ottaa yhteyden internetiin vain ladatakseen valitsemasi tietokannat ja tarkistaakseen, onko niistä uusia versioita. Itse ohjelman ikkunalla ei ole verkkoyhteyttä.
- Halutessasi ohjelma säilyttää avoimen tiedoston ja sen tulokset istuntojen välillä, jotta sinun ei tarvitse analysoida sitä uudelleen. Ne tallennetaan salaamattomina ohjelman asetuskansioon. Toisen tiedoston avaaminen, tämän sulkeminen tai valinnan poistaminen käytöstä poistaa ne.

## Tietokannat

Ohjelman mukana ei tule yhtään tietokantaa. **Tietokannat**-sivulla kukin analyysi luettelee käyttämänsä julkiset tietokannat; lataat kunkin alkuperäisestä lähteestään vain, kun haluat kyseisen analyysin, ja ohjelma käsittelee sen tietokoneellasi. Jokaista tietokantaa voi säilyttää omassa kansiossaan millä tahansa levyllä.

Koot vaihtelevat paljon. Useimpien analyysien tarvitsemat tietokannat ovat pieniä, muutamasta megatavusta muutamaan sataan. Polygeeninen riski ja imputaatio tarvitsevat 1000 Genomesin vertailugenomit, noin 15 Gt ladattavaa ja 3 Gt käsittelyn jälkeen. Suurimmat valinnaiset tietokannat (CADD, gnomAD ja arkaaiset genomit) ovat 50–85 Gt kukin ladattavaa, ja paljon pienempiä käsittelyn jälkeen.

Jotkin tietokannat sallivat vain ei-kaupallisen käytön (CADD) tai kieltävät tietojensa myymisen (ClinPGx, myös sen julkaisemille DPWG-suosituksille). Ohjelma kertoo tämän ennen kutakin latausta. Jokaisen tietokannan lisenssi on lueteltu tiedostossa [NOTICE](NOTICE).

## Kielet

Käyttöliittymä on saatavilla 26 kielellä. Se käyttää järjestelmän kieltä, ja kielen voi vaihtaa ensimmäisellä sivulla. Osa tietokantojen teksteistä näytetään englanniksi.

## Kääntäminen lähdekoodista

Valmiita asennusohjelmia ei vielä ole. Ohjelman kääntämiseen Windowsissa tarvitset:

- Windows 11:n (ainoa järjestelmä, jolla sitä on toistaiseksi testattu), johon kuuluu Microsoft Edge WebView2 -ajoympäristö;
- Microsoft C++ Build Toolsin (”Desktop development with C++” -työkuorma);
- [Rustin](https://rustup.rs/) rustupin kautta: repositorio kiinnittää version (1.99.0) tiedostossa `rust-toolchain.toml`, ja rustup asentaa sen ensimmäisellä käyttökerralla;
- [Node.js](https://nodejs.org/) 22.12:n tai uudemman.

Sitten repositorion juuresta PowerShellissä:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Ohjelman ajamiseksi kehitystilassa, myös repositorion juuresta:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Asennusohjelman rakentamiseksi (`src-tauri/tauri.conf.json` luettelee kohteet):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Osallistuminen ja tietoturva

Virheet, ideat ja muutokset: katso [CONTRIBUTING.md](CONTRIBUTING.md). Älä koskaan liitä DNA-tiedostoasi tai tuloksiasi ilmoitukseen (issue): ilmoitukset ovat julkisia. Tietoturvaongelmat ilmoitetaan yksityisesti tiedoston [SECURITY.md](SECURITY.md) kautta.

## Lisenssi

OfflineDNAAnalyzer on lähdekoodina saatavilla [PolyForm Noncommercial License 1.0.0](LICENSE) -lisenssillä: voit käyttää, muuttaa ja jakaa sitä mihin tahansa ei-kaupalliseen tarkoitukseen. Sen käyttämien kirjastojen, aineiston ja tietokantojen lisenssit on lueteltu tiedostossa [NOTICE](NOTICE), ja ohjelmaan sisäänrakennettujen kirjastojen lisenssitekstit ovat tiedostossa [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), jonka asennusohjelmat sisältävät.
