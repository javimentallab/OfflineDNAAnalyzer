# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Deutsch**

OfflineDNAAnalyzer liest die DNA-Rohdatei, die Sie von einem DNA-Test für Verbraucher herunterladen (23andMe, AncestryDNA, MyHeritage und andere), und wertet sie auf Ihrem eigenen Computer aus. Ihre Datei wird nirgendwohin hochgeladen: Das Programm verbindet sich nur mit dem Internet, um die öffentlichen wissenschaftlichen Datenbanken, die Sie auswählen, von ihren Originalquellen herunterzuladen und um zu prüfen, ob es neuere Versionen davon gibt.

Es ist ein Desktop-Programm für Windows, geschrieben in Rust mit [Tauri](https://tauri.app/). Eine Linux-Version ist geplant.

> [!IMPORTANT]
> **OfflineDNAAnalyzer ist kein Medizinprodukt, und seine Ergebnisse sind keine Diagnose.** DNA-Chips für Verbraucher machen Fehler, vor allem bei seltenen Varianten. Alles, was für Ihre Gesundheit wichtig sein könnte, muss durch einen klinischen Test bestätigt und mit einer Ärztin, einem Arzt oder einer genetischen Beratung besprochen werden, bevor Sie danach handeln. Das Programm wird so bereitgestellt, wie es ist, ohne jede Gewährleistung, und seine Autoren übernehmen keine Haftung für Entscheidungen, die auf Grundlage seiner Ergebnisse getroffen werden.

## Was es analysiert

Das Programm hat zehn Analysen.

| Analyse | Status | Was sie zeigt | Hauptquellen |
|---|---|---|---|
| Gesundheit | Verfügbar | Mit Krankheiten zusammenhängende Varianten, danach sortiert, wie zuverlässig jedes Ergebnis ist (Zuverlässig, Gewisse Zweifel, Unzuverlässig), und bekannte Marker wie APOE, Faktor-V-Leiden, HFE, Alpha-1-Antitrypsin, Laktase und die AB0-Blutgruppe sowie von Neandertalern geerbte Varianten mit untersuchter Wirkung auf die Gesundheit (schweres COVID-19, Typ-2-Diabetes, Schmerz…). Ein Bericht kann gedruckt oder als PDF gespeichert werden, um ihn zur Ärztin oder zum Arzt mitzunehmen. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, Genliste ACMG SF v3.3 |
| Medikamente | Verfügbar | Wie Ihre Varianten das Ansprechen auf Medikamente (Wirksamkeit, Dosis und Nebenwirkungen) verändern können, wie es klinische pharmakogenetische Leitlinien beschreiben. | CPIC, DPWG, ClinPGx, ClinVar |
| Polygenes Risiko | Verfügbar | Wie sich Ihre Varianten für 32 häufige Krankheiten und Merkmale summieren, verglichen mit den 2.504 Menschen von 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Merkmale | Verfügbar | Augen-, Haar- und Hautfarbe mit den HIrisPlex-S-Modellen sowie Merkmale, die von wenigen Genen abhängen (Koffein, Alkohol, bitterer Geschmack, Ohrenschmalz und andere), jeweils mit der Stärke ihrer Evidenz. | HIrisPlex-S, GWAS Catalog |
| Neandertaler und Denisova-Mensch | Verfügbar | Etwa wie viel Ihrer DNA von Neandertalern und Denisova-Menschen stammt, die archaischen Abschnitte, die Sie tragen, und untersuchte archaische Varianten mit ihrer Wirkung (die zur Gesundheit stehen unter Gesundheit). | Sprime-Ergebnisse, Genome von Vindija und Denisova |
| Extras | Verfügbar | Verwandtenehe (Runs of Homozygosity), Geschlechtschromosomen, Verwandtschaft mit der Datei eines Verwandten, was die Imputation hinzufügt, und was sich bei einer neuen ClinVar-Version für Sie geändert hat. | Die Datenbanken der anderen Analysen, genetische Karte von HapMap |
| Herkunft | Verfügbar | Wie stark Ihr Genom jeder Gruppe heutiger Völker der Welt ähnelt und welche Völker Ihnen am ähnlichsten sind, auf einem Globus. | 1000 Genomes, HGDP, SGDP |
| Alte Populationen | Verfügbar | Ihre Anteile westlicher Jäger und Sammler, anatolischer Bauern und Steppenhirten sowie die alten Gruppen und Menschen, deren DNA der Ihren am ähnlichsten ist, mit Datum und Ort auf einem Globus. Ähnlichkeit bedeutet nicht, von ihnen abzustammen. | Allen Ancient DNA Resource (AADR) |
| Ihre Merkmale in der Geschichte | Verfügbar | Für gut untersuchte Varianten mit sichtbarer Wirkung (Augen, Haut, Laktase, Ernährung, Immunität): was Sie tragen, wann und mit welchen Völkern jedes Allel laut den Artikeln jede Region der Welt erreichte und wie häufig es in jeder Epoche in alten Genomen war. | AADR, 1000 Genomes, veröffentlichte Studien |
| Haplogruppen | Verfügbar | Mütterliche (mitochondriale) und väterliche (Y-Chromosom) Linien, wenn die Datei diese Marker enthält, mit dem Ort, an dem jeder Hauptast entstand, auf einem Globus. | PhyloTree, YFull YTree, YBrowse |

Jede Analyse außer Haplogruppen kann auch mit **Imputation** laufen, die die Positionen, die Ihr Chip nicht liest, aus den Referenzgenomen von 1000 Genomes ableitet. Sie ist optional und langsamer, und alles Abgeleitete ist als solches gekennzeichnet und gilt als unzuverlässig.

## Ihre Datei

Das Programm öffnet die Rohdatendateien von 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA und LivingDNA, VCF-Dateien und einfache Tabellen mit vier oder fünf Spalten: unkomprimiert, mit gzip komprimiert (`.gz`) oder in einer `.zip`-Datei, so, wie Sie sie heruntergeladen haben. Es erkennt das Referenzgenom der Datei (GRCh36, GRCh37 oder GRCh38) und überträgt mit den Umrechnungstabellen des UCSC die Positionen auf GRCh37, wo eine Analyse es braucht.

## Datenschutz und Internetverbindung

- Ihre DNA-Datei wird auf Ihrem Computer gelesen und nie irgendwohin gesendet.
- Das Programm verbindet sich nur mit dem Internet, um die von Ihnen gewählten Datenbanken herunterzuladen und zu prüfen, ob es neue Versionen davon gibt. Das Fenster des Programms selbst hat keinen Netzwerkzugriff.
- Wenn Sie möchten, behält das Programm die geöffnete Datei und ihre Ergebnisse zwischen den Sitzungen, damit Sie sie nicht erneut analysieren müssen. Sie werden unverschlüsselt im Einstellungsordner des Programms gespeichert. Wenn Sie eine andere Datei öffnen, diese schließen oder die Option ausschalten, werden sie gelöscht.

## Datenbanken

Keine Datenbank wird mit dem Programm geliefert. Auf der Seite **Datenbanken** führt jede Analyse die öffentlichen Datenbanken auf, die sie verwendet; Sie laden jede von ihrer Originalquelle nur herunter, wenn Sie diese Analyse wollen, und das Programm verarbeitet sie auf Ihrem Computer. Jede Datenbank kann in einem eigenen Ordner auf einer beliebigen Festplatte aufbewahrt werden.

Die Größen unterscheiden sich stark. Die Datenbanken, die die meisten Analysen brauchen, sind klein, von wenigen bis zu einigen Hundert Megabyte. Polygenes Risiko und Imputation brauchen die Referenzgenome von 1000 Genomes, etwa 15 GB zum Herunterladen und 3 GB nach der Verarbeitung. Die größten optionalen Datenbanken (CADD, gnomAD und die archaischen Genome) umfassen je 50 bis 85 GB zum Herunterladen und sind nach der Verarbeitung viel kleiner.

Manche Datenbanken erlauben nur die nichtkommerzielle Nutzung (CADD) oder verbieten den Verkauf ihrer Daten (ClinPGx, auch für die von ihm veröffentlichten DPWG-Leitlinien). Das Programm weist vor jedem Download darauf hin. Die Lizenz jeder Datenbank steht in [NOTICE](NOTICE).

## Sprachen

Die Oberfläche gibt es in 26 Sprachen. Sie folgt der Systemsprache und lässt sich auf der ersten Seite ändern. Einige Texte aus den Datenbanken erscheinen auf Englisch.

## Aus dem Quellcode bauen

Es gibt noch keine fertigen Installationsprogramme. Um das Programm unter Windows zu bauen, brauchen Sie:

- Windows 11 (das einzige System, auf dem es bisher getestet wurde), das die Laufzeitumgebung Microsoft Edge WebView2 enthält;
- die Microsoft C++ Build Tools (die Workload „Desktopentwicklung mit C++“);
- [Rust](https://rustup.rs/) über rustup: Das Repository legt die Version (1.99.0) in `rust-toolchain.toml` fest, und rustup installiert sie bei der ersten Verwendung;
- [Node.js](https://nodejs.org/) 22.12 oder neuer.

Dann, im Hauptverzeichnis des Repositorys, in PowerShell:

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

Um das Installationsprogramm zu bauen (`src-tauri/tauri.conf.json` listet die Ziele auf):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Lizenz

OfflineDNAAnalyzer ist Quellcode, der unter der [PolyForm Noncommercial License 1.0.0](LICENSE) verfügbar ist: Sie dürfen ihn für jeden nichtkommerziellen Zweck verwenden, ändern und weitergeben. Die Lizenzen der Bibliotheken, Daten und Datenbanken, die es verwendet, stehen in [NOTICE](NOTICE).
