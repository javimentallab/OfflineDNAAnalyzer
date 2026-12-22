# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![Die Herkunftsanalyse von OfflineDNAAnalyzer: ein Globus mit den Ländern, eingefärbt danach, wie stark das Genom jeder Population ähnelt](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer liest die DNA-Rohdatei, die Sie von einem DNA-Test für Verbraucher herunterladen (23andMe, AncestryDNA, MyHeritage und andere), und wertet sie auf Ihrem eigenen Computer aus. Ihre Datei wird nirgendwohin hochgeladen: Das Programm verbindet sich nur mit dem Internet, um die öffentlichen wissenschaftlichen Datenbanken, die Sie auswählen, von ihren Originalquellen herunterzuladen und um zu prüfen, ob es neuere Versionen davon gibt.

Es ist ein kostenloses Desktop-Programm für Windows und Linux, geschrieben in Rust mit [Tauri](https://tauri.app/). **Laden Sie es von [offlinednaanalyzer.com](https://offlinednaanalyzer.com/de/download/) herunter** oder aus den [Releases](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) dieses Repositorys.

> [!IMPORTANT]
> **OfflineDNAAnalyzer ist kein Medizinprodukt, und seine Ergebnisse sind keine Diagnose.** Es dient ausschließlich Informationszwecken. DNA-Chips für Verbraucher machen Fehler, vor allem bei seltenen Varianten. Alles, was für Ihre Gesundheit wichtig sein könnte, muss durch einen klinischen Test bestätigt und mit einer Ärztin, einem Arzt oder einer genetischen Beratung besprochen werden, bevor Sie danach handeln. Das Programm wird so bereitgestellt, wie es ist, ohne jede Gewährleistung, und seine Autoren übernehmen keine Haftung für Entscheidungen, die auf Grundlage seiner Ergebnisse getroffen werden.

## Was es analysiert

Das Programm hat elf Analysen.

| Analyse | Was sie zeigt | Hauptquellen |
|---|---|---|
| Gesundheit | Mit Krankheiten zusammenhängende Varianten, danach sortiert, wie zuverlässig jedes Ergebnis ist (Zuverlässig, Gewisse Zweifel, Unzuverlässig), und bekannte Marker wie APOE, Faktor-V-Leiden, HFE, Alpha-1-Antitrypsin, Laktase und die AB0-Blutgruppe sowie von Neandertalern geerbte Varianten mit untersuchter Wirkung auf die Gesundheit (schweres COVID-19, Typ-2-Diabetes, Schmerz…). Ein Bericht kann gedruckt oder als PDF gespeichert werden, um ihn zur Ärztin oder zum Arzt mitzunehmen. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, Genliste ACMG SF v3.3 |
| Medikamente | Wie Ihre Varianten das Ansprechen auf Medikamente (Wirksamkeit, Dosis und Nebenwirkungen) verändern können, wie es klinische pharmakogenetische Leitlinien beschreiben. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygenes Risiko | Wie sich Ihre Varianten für 32 häufige Krankheiten und Merkmale summieren, verglichen mit den 2.504 Menschen von 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Merkmale | Haar- und Hautfarbe mit den HIrisPlex-S-Modellen sowie Merkmale, die von wenigen Genen abhängen (Koffein, Alkohol, bitterer Geschmack, Ohrenschmalz und andere), jeweils mit der Stärke ihrer Evidenz. | HIrisPlex-S, GWAS Catalog |
| Neandertaler und Denisova-Mensch | Etwa wie viel Ihrer DNA von Neandertalern und Denisova-Menschen stammt, die archaischen Abschnitte, die Sie tragen, und untersuchte archaische Varianten mit ihrer Wirkung (die zur Gesundheit stehen unter Gesundheit). | Sprime-Ergebnisse, Genome von Vindija und Denisova |
| Herkunft | Wie stark Ihr Genom jeder Gruppe heutiger Völker der Welt ähnelt und welche Völker Ihnen am ähnlichsten sind, auf einem Globus. | 1000 Genomes, HGDP, SGDP |
| Alte Populationen | Ihre Anteile westlicher Jäger und Sammler, anatolischer Bauern und Steppenhirten sowie die alten Gruppen und Menschen, deren DNA der Ihren am ähnlichsten ist, mit Datum und Ort auf einem Globus. Ähnlichkeit bedeutet nicht, von ihnen abzustammen. | Allen Ancient DNA Resource (AADR) |
| Ihre Merkmale in der Geschichte | Für gut untersuchte Varianten mit sichtbarer Wirkung (Augen, Haut, Laktase, Ernährung, Immunität): was Sie tragen, wann und mit welchen Völkern jedes Allel laut den Artikeln jede Region der Welt erreichte und wie häufig es in jeder Epoche in alten Genomen war. | AADR, 1000 Genomes, veröffentlichte Studien |
| Haplogruppen | Mütterliche (mitochondriale) und väterliche (Y-Chromosom) Linien, wenn die Datei diese Marker enthält, mit dem Ort, an dem jeder Hauptast entstand, auf einem Globus. | PhyloTree, YFull YTree, YBrowse |
| Familie und Partner | Mit den Dateien anderer Personen, die Ihnen ihre Erlaubnis gegeben haben (Ihr Partner oder Ihre Partnerin, Eltern, Geschwister oder andere Verwandte): Träger derselben rezessiven Krankheiten, Ihre beiden Kopien getrennt sowie die Verwandtschaft und die DNA, die jedes Paar teilt. | ClinVar, ClinGen, GenCC |
| Extras | Verwandtenehe (Runs of Homozygosity), Geschlechtschromosomen, was die Imputation hinzufügt, und was sich bei einer neuen ClinVar-Version für Sie geändert hat. | Die Datenbanken der anderen Analysen, genetische Karte von HapMap |

Die meisten Analysen können auch mit **Imputation** laufen, die die Positionen, die Ihr Chip nicht liest, aus den Referenzgenomen von 1000 Genomes ableitet. Sie ist optional und langsamer, und alles Abgeleitete ist als solches gekennzeichnet und gilt als unzuverlässig.

## Ihre Datei

Das Programm öffnet die Rohdatendateien von 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA und LivingDNA, VCF-Dateien und einfache Tabellen mit vier oder fünf Spalten: unkomprimiert, mit gzip komprimiert (`.gz`) oder in einer `.zip`-Datei, so, wie Sie sie heruntergeladen haben. Es erkennt das Referenzgenom der Datei (GRCh36, GRCh37 oder GRCh38) und überträgt mit den Umrechnungstabellen des UCSC die Positionen auf GRCh37, wo eine Analyse es braucht.

## Datenschutz und Internetverbindung

- Ihre DNA-Datei wird auf Ihrem Computer gelesen und nie irgendwohin gesendet. Es gibt keine Benutzerkonten, keine Werbung, keine Analysewerkzeuge und keine Telemetrie.
- Das Programm verbindet sich nur mit dem Internet, um die von Ihnen gewählten Datenbanken herunterzuladen und, wenn Sie es verlangen, zu prüfen, ob es neue Versionen davon gibt. Das Fenster des Programms selbst hat keinen Netzwerkzugriff.
- Wenn Sie möchten, behält das Programm die geöffnete Datei und ihre Ergebnisse zwischen den Sitzungen, damit Sie sie nicht erneut analysieren müssen. Sie werden mit einem Passwort verschlüsselt, das Sie wählen (Argon2id und XChaCha20-Poly1305), oder, nur wenn Sie es so festlegen, unverschlüsselt aufbewahrt. Wenn Sie eine andere Datei öffnen, diese schließen oder die Option ausschalten, werden sie gelöscht.

Die [Nutzungsbedingungen](ui/src/legal/de/terms.md) und die [Datenschutzerklärung](ui/src/legal/de/privacy.md) stehen auch im Programm, in jeder Sprache.

## Datenbanken

Keine Datenbank wird mit dem Programm geliefert. Auf der Seite **Datenbanken** führt jede Analyse die öffentlichen Datenbanken auf, die sie verwendet; Sie laden jede von ihrer Originalquelle nur herunter, wenn Sie diese Analyse wollen, und das Programm verarbeitet sie auf Ihrem Computer. Jede Datenbank kann in einem eigenen Ordner auf einer beliebigen Festplatte aufbewahrt werden.

Die Größen unterscheiden sich stark. Die Datenbanken, die die meisten Analysen brauchen, sind klein, von wenigen bis zu einigen Hundert Megabyte. Polygenes Risiko und Imputation brauchen die Referenzgenome von 1000 Genomes, etwa 15 GB zum Herunterladen und 3 GB nach der Verarbeitung. Die größten optionalen Datenbanken (CADD, gnomAD und die archaischen Genome) umfassen je 50 bis 85 GB zum Herunterladen und sind nach der Verarbeitung viel kleiner.

Manche Datenbanken erlauben nur die nichtkommerzielle Nutzung (CADD) oder verbieten den Verkauf ihrer Daten (ClinPGx). Das Programm weist vor jedem Download darauf hin. Die Lizenz jeder Datenbank steht in [NOTICE](NOTICE).

## Sprachen

Die Oberfläche gibt es in 26 Sprachen. Sie folgt der Systemsprache und lässt sich auf der ersten Seite ändern. Einige Texte aus den Datenbanken erscheinen auf Englisch.

## Aus dem Quellcode bauen

Um das Programm zu bauen, brauchen Sie:

- Unter Windows: Windows 11 (das die Laufzeitumgebung Microsoft Edge WebView2 enthält) und die Microsoft C++ Build Tools (die Workload „Desktopentwicklung mit C++“).
- Unter Linux: die Bibliotheken, die Tauri braucht. Unter Debian, Ubuntu oder Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) über rustup: Das Repository legt die Version (1.99.0) in `rust-toolchain.toml` fest, und rustup installiert sie bei der ersten Verwendung.
- [Node.js](https://nodejs.org/) 22.12 oder neuer.

Es wurde unter Windows 11 und Linux Mint getestet. Dann, im Hauptverzeichnis des Repositorys (unter Windows in PowerShell):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Um das Programm im Entwicklungsmodus auszuführen, ebenfalls im Hauptverzeichnis des Repositorys:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Unter Linux `ui/node_modules/.bin/tauri dev`. Um die Installationsprogramme zu bauen (`src-tauri/tauri.conf.json` listet die Ziele auf), verwenden Sie `build` statt `dev`.

## Spenden

OfflineDNAAnalyzer ist kostenlos und enthält keine Werbung. Wenn es Ihnen nützt und Sie helfen möchten, es zu erhalten, können Sie über [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) oder [GitHub Sponsors](https://github.com/sponsors/javimentallab) spenden. Die Spende ist freiwillig und nicht der Preis des Programms: Sie begründet keinen Anspruch auf Funktionen, Unterstützung, Aktualisierungen oder zusätzliche Gewährleistungen.

## Mitwirken und Sicherheit

Fehler, Ideen und Änderungen: siehe [CONTRIBUTING.md](CONTRIBUTING.md). Hängen Sie Ihre DNA-Datei oder Ihre Ergebnisse nie an ein Issue an: Issues sind öffentlich. Sicherheitsprobleme werden vertraulich über [SECURITY.md](SECURITY.md) gemeldet.

## Lizenz

OfflineDNAAnalyzer ist Quellcode, der unter der [PolyForm Noncommercial License 1.0.0](LICENSE) verfügbar ist: Sie dürfen ihn für jeden nichtkommerziellen Zweck verwenden, ändern und weitergeben. Die Lizenzen der Bibliotheken, Daten und Datenbanken, die es verwendet, stehen in [NOTICE](NOTICE), und die Lizenztexte der in das Programm eingebauten Bibliotheken stehen in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), die die Installationsprogramme enthalten.
