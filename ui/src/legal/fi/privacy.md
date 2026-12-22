# Tietosuojakäytäntö
*Viimeksi päivitetty: 22. joulukuuta 2026*

## 1. Rekisterinpitäjä

OfflineDNAAnalyzer-ohjelmaa (jäljempänä ”Ohjelma”) jakelee Javier Comyn Pérez, jonka kotipaikka on Madrid (Espanja) (jäljempänä ”Oikeudenhaltija”), kehittäjänimellä javimentallab. Oikeudenhaltija on 5 kohdassa tarkoitettujen henkilötietojen rekisterinpitäjä, ja Käyttäjä voi ottaa häneen yhteyttä osoitteessa jotacomyn@gmail.com.

## 2. Oikeudenhaltija ei käsittele henkilötietoja

Ohjelma toimii Käyttäjän tietokoneella. Siinä ei ole käyttäjätilejä, mainontaa, analytiikkatyökaluja, telemetriaa eikä virheraportointijärjestelmiä. Käyttäjän geneettistä tiedostoa, Käyttäjän avaamia muiden henkilöiden tiedostoja ja analyysien tuloksia ei lähetetä Oikeudenhaltijalle eikä millekään palvelimelle, eikä Oikeudenhaltijalla ole pääsyä niihin. Näitä tietoja käsittelee Käyttäjä itse omalla tietokoneellaan.

## 3. Internetyhteydet

Ohjelma muodostaa yhteyden internetiin ainoastaan seuraaviin tarkoituksiin:

- **Käyttäjän valitsemien tietokantojen lataaminen** niiden omistajien palvelimilta, jotka ilmoitetaan kunkin tietokannan tietosivulla. Niihin kuuluvat seuraavien tahojen palvelimet: National Center for Biotechnology Information (Yhdysvallat), European Bioinformatics Institute (Yhdistynyt kuningaskunta), Google Cloud Storage, Washingtonin yliopisto, Kalifornian yliopisto Santa Cruzissa ja Stanfordin yliopisto.
- **Sen tarkistaminen, onko näistä tietokannoista uusia versioita,** ainoastaan Käyttäjän pyynnöstä. Ohjelma ei etsi eikä lataa mitään omatoimisesti.

Näissä yhteyksissä palvelimet saavat Käyttäjän IP-osoitteen, tiedostopyynnön sekä tunnisteen ”OfflineDNAAnalyzer” ja Ohjelman versionumeron. Ne eivät koskaan saa geneettisiä tietoja eivätkä tuloksia. Näiden palvelimien ylläpitäjät, joista osa sijaitsee Euroopan unionin ulkopuolella, käsittelevät näitä tietoja omien ehtojensa mukaisesti; Oikeudenhaltijalla ei ole pääsyä niihin.

Ohjelman ikkunassa kaikki muut yhteydet on estetty. Ulkoisten sivujen linkit avautuvat Käyttäjän selaimessa vain silloin, kun Käyttäjä napsauttaa niitä.

## 4. Käyttäjän tietokoneelle tallennettavat tiedot

Ohjelma tallentaa Käyttäjän asetuskansioon seuraavat tiedot: kielen, tietokantojen kansion, aloitusilmoituksen hyväksymisen ja valitut asetukset. Ladatut tietokannat tallennetaan Käyttäjän valitsemaan kansioon.

Jos Käyttäjä ottaa käyttöön asetuksen ”Säilytä analyysi tällä tietokoneella”, Ohjelma tallentaa myös avattujen tiedostojen sijainnin ja analyysien tulokset salattuina Käyttäjän valitsemalla salasanalla (Argon2id ja XChaCha20-Poly1305) tai salaamattomina, jos Käyttäjä nimenomaisesti niin valitsee. Salasanaa ei tallenneta mihinkään, eikä tallennettua analyysiä voi palauttaa ilman sitä. Tallennettu analyysi poistetaan, kun avataan toinen tiedosto, kun avoinna oleva tiedosto suljetaan tai kun asetus poistetaan käytöstä. Kun asetus ei ole käytössä, tulokset säilyvät ainoastaan tietokoneen muistissa niin kauan kuin Ohjelma on auki.

## 5. Yhteydenpito Oikeudenhaltijaan

Jos Käyttäjä ottaa yhteyttä Oikeudenhaltijaan sähköpostitse tai GitHubiin tehdyllä ilmoituksella, Oikeudenhaltija käsittelee Käyttäjän antamia tietoja (hänen nimeään tai nimimerkkiään, sähköpostiosoitettaan ja viestin sisältöä).

Euroopan parlamentin ja neuvoston 27 päivänä huhtikuuta 2016 antaman asetuksen (EU) 2016/679 (yleinen tietosuoja-asetus) 13 artiklan edellyttämällä tavalla todetaan seuraavaa:

- **Käyttötarkoitus:** kysymykseen tai ilmoitukseen vastaaminen.
- **Oikeusperuste:** Käyttäjän suostumus, jonka hän antaa ottaessaan yhteyttä Oikeudenhaltijaan (yleisen tietosuoja-asetuksen 6 artiklan 1 kohdan a alakohta).
- **Säilytysaika:** kysymykseen vastaamiseksi välttämätön vähimmäisaika; sen jälkeen tiedot poistetaan. GitHub-ilmoitukset ovat julkisia, ja niihin sovelletaan GitHubin ehtoja.
- **Vastaanottajat:** tietoja ei luovuteta kolmansille osapuolille, paitsi lakisääteisen velvoitteen perusteella.

Käyttäjän ei pidä sisällyttää yhteydenottoihinsa Oikeudenhaltijalle geneettisiä tietoja tai terveystietoja eikä muita henkilötietoja, jotka eivät ole tarpeen kysymykseen vastaamiseksi, kuten kotiosoitettaan tai henkilöllisyystodistuksensa numeroa.

## 6. Käyttäjän oikeudet

Käyttäjä voi käyttää oikeuttaan saada pääsy tietoihin, oikeuttaan tietojen oikaisemiseen, poistamiseen ja käsittelyn rajoittamiseen, vastustamisoikeuttaan sekä oikeuttaan siirtää tiedot järjestelmästä toiseen yleisen tietosuoja-asetuksen 15–22 artiklassa säädetyin edellytyksin ottamalla yhteyttä Oikeudenhaltijaan osoitteessa jotacomyn@gmail.com. Lisäksi Käyttäjä voi tehdä valituksen Espanjan tietosuojavirastolle (Agencia Española de Protección de Datos) (www.aepd.es).

## 7. Yhteystiedot

Tätä tietosuojakäytäntöä koskevat kysymykset voidaan osoittaa Oikeudenhaltijalle osoitteeseen jotacomyn@gmail.com tai ilmoituksella osoitteessa https://github.com/javimentallab/OfflineDNAAnalyzer/issues.

## 8. Kieli

Tämä teksti on laadittu espanjaksi. Muunkieliset versiot ovat käännöksiä; jos espanjankielisen version ja käännöksen välillä on ristiriita, espanjankielinen versio on ratkaiseva.
