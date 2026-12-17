# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Italiano**

OfflineDNAAnalyzer legge il file di DNA grezzo che scarichi da un test del DNA per il grande pubblico (23andMe, AncestryDNA, MyHeritage e altri) e lo interpreta sul tuo computer. Il tuo file non viene mai caricato da nessuna parte: il programma si connette a internet solo per scaricare i database scientifici pubblici che scegli, dalle loro fonti originali, e per controllare se ne esistono versioni più recenti.

È un programma desktop per Windows, scritto in Rust con [Tauri](https://tauri.app/). È prevista una versione per Linux.

> [!IMPORTANT]
> **OfflineDNAAnalyzer non è un dispositivo medico e i suoi risultati non sono una diagnosi.** I chip del DNA per il grande pubblico commettono errori, soprattutto con le varianti rare. Qualsiasi cosa possa riguardare la tua salute va confermata con un test clinico e discussa con un medico o un consulente genetico prima di agire. Il programma viene fornito così com'è, senza alcuna garanzia, e i suoi autori non si assumono alcuna responsabilità per le decisioni prese sulla base dei suoi risultati.

## Cosa analizza

Il programma ha dieci analisi.

| Analisi | Stato | Cosa mostra | Fonti principali |
|---|---|---|---|
| Salute | Disponibile | Varianti legate a malattie, ordinate in base all'affidabilità di ogni risultato (Affidabile, Qualche dubbio, Inaffidabile), e marcatori ben noti come APOE, fattore V Leiden, HFE, alfa-1 antitripsina, lattasi e il gruppo sanguigno AB0, e varianti ereditate dai Neanderthal con un effetto studiato sulla salute (COVID-19 grave, diabete di tipo 2, dolore…). Si può stampare un referto o salvarlo come PDF da portare a un medico. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, elenco di geni ACMG SF v3.3 |
| Farmaci | Disponibile | Come le tue varianti possono cambiare la risposta ai farmaci (efficacia, dose ed effetti collaterali), come descritto dalle linee guida cliniche di farmacogenetica. | CPIC, DPWG, ClinPGx, ClinVar |
| Rischio poligenico | Disponibile | Come si sommano le tue varianti per 32 malattie e tratti comuni, rispetto alle 2.504 persone di 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Tratti | Disponibile | Colore di occhi, capelli e pelle con i modelli HIrisPlex-S, e tratti che dipendono da pochi geni (caffeina, alcol, gusto amaro, cerume e altri), ciascuno con la solidità della sua evidenza. | HIrisPlex-S, GWAS Catalog |
| Neanderthal e Denisova | Disponibile | Approssimativamente quanta parte del tuo DNA proviene da Neanderthal e Denisova, i tratti arcaici che porti e le varianti arcaiche studiate con il loro effetto (quelle sulla salute sono in Salute). | Risultati di Sprime, genomi di Vindija e di Denisova |
| Extra | Disponibile | Consanguineità (tratti di omozigosi), cromosomi sessuali, parentela con il file di un parente, cosa aggiunge l'imputazione e cosa è cambiato per te in una nuova versione di ClinVar. | I database delle altre analisi, mappa genetica HapMap |
| Origini | Disponibile | Quanta parte del tuo genoma somiglia a ciascun gruppo di popoli attuali del mondo, e i popoli che ti somigliano di più, su un globo. | 1000 Genomes, HGDP, SGDP |
| Popolazioni antiche | Disponibile | Le tue quote di cacciatori-raccoglitori occidentali, agricoltori anatolici e pastori della steppa, e i gruppi e le persone antiche il cui DNA somiglia di più al tuo, con la loro data e il loro luogo su un globo. Somigliare non è discendere da loro. | Allen Ancient DNA Resource (AADR) |
| I tuoi tratti nella storia | Disponibile | Per varianti ben studiate con un effetto visibile (occhi, pelle, lattasi, alimentazione, immunità), cosa porti, quando e con quali popoli ogni allele è arrivato in ogni regione del mondo secondo gli articoli, e quanto era comune in ogni periodo nei genomi antichi. | AADR, 1000 Genomes, studi pubblicati |
| Aplogruppi | Disponibile | Linee materna (mitocondriale) e paterna (cromosoma Y), quando il file ha quei marcatori, con dove è nato ogni ramo principale su un globo. | PhyloTree, YFull YTree, YBrowse |

Ogni analisi tranne Aplogruppi può essere eseguita anche con **imputazione**, che deduce le posizioni che il tuo chip non legge a partire dai genomi di riferimento di 1000 Genomes. È facoltativa e più lenta, e tutto ciò che viene dedotto è contrassegnato come tale e conteggiato come inaffidabile.

## Il tuo file

Il programma apre i file di dati grezzi di 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA e LivingDNA, i file VCF e semplici tabelle di quattro o cinque colonne: semplici, compressi con gzip (`.gz`) o dentro uno `.zip`, così come li hai scaricati. Riconosce il genoma di riferimento del file (GRCh36, GRCh37 o GRCh38) e, con le tabelle di conversione dell'UCSC, sposta le posizioni su GRCh37 dove un'analisi lo richiede.

## Privacy e connessione a internet

- Il tuo file di DNA viene letto sul tuo computer e non viene mai inviato da nessuna parte.
- Il programma si connette a internet solo per scaricare i database che scegli e per controllare se hanno nuove versioni. La finestra del programma in sé non ha accesso alla rete.
- Se vuoi, il programma conserva il file aperto e i suoi risultati tra una sessione e l'altra, così non devi analizzarlo di nuovo. Vengono memorizzati senza cifratura nella cartella delle impostazioni del programma. Aprire un altro file, chiudere questo o disattivare l'opzione li elimina.

## Database

Nessun database viene fornito con il programma. Nella pagina **Database** ogni analisi elenca i database pubblici che usa; ne scarichi ciascuno, dalla sua fonte originale, solo quando vuoi quell'analisi, e il programma lo elabora sul tuo computer. Ogni database può essere conservato nella sua cartella, su qualsiasi disco.

Le dimensioni variano molto. I database di cui hanno bisogno la maggior parte delle analisi sono piccoli, da pochi megabyte a qualche centinaio. Rischio poligenico e imputazione richiedono i genomi di riferimento di 1000 Genomes, circa 15 GB da scaricare e 3 GB una volta elaborati. I database facoltativi più grandi (CADD, gnomAD e i genomi arcaici) richiedono da 50 a 85 GB ciascuno da scaricare, e molto meno una volta elaborati.

Alcuni database consentono solo l'uso non commerciale (CADD) o vietano di vendere i propri dati (ClinPGx, anche per le linee guida DPWG che pubblica). Il programma lo dice prima di ogni download. La licenza di ogni database è elencata in [NOTICE](NOTICE).

## Lingue

L'interfaccia è disponibile in 26 lingue. Segue la lingua del sistema e si può cambiare nella prima pagina. Alcuni testi delle banche dati sono mostrati in inglese.

## Compilare dal codice sorgente

Non esistono ancora installatori pronti. Per compilare il programma su Windows servono:

- Windows 11 (l'unico sistema su cui è stato provato finora), che include il runtime Microsoft Edge WebView2;
- i Microsoft C++ Build Tools (il carico di lavoro «Sviluppo di applicazioni desktop con C++»);
- [Rust](https://rustup.rs/) tramite rustup: il repository fissa la versione (1.99.0) in `rust-toolchain.toml`, e rustup la installa al primo utilizzo;
- [Node.js](https://nodejs.org/) 22.12 o successivo.

Poi, dalla radice del repository, in PowerShell:

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Per eseguire il programma in modalità di sviluppo, sempre dalla radice del repository:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Per compilare l'installatore (`src-tauri/tauri.conf.json` elenca i target):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Contribuire e sicurezza

Errori, idee e modifiche: vedi [CONTRIBUTING.md](CONTRIBUTING.md). Non allegare mai il tuo file di DNA né i tuoi risultati a una segnalazione: le segnalazioni sono pubbliche. I problemi di sicurezza vanno segnalati in privato tramite [SECURITY.md](SECURITY.md).

## Licenza

OfflineDNAAnalyzer è codice sorgente disponibile con licenza [PolyForm Noncommercial License 1.0.0](LICENSE): puoi usarlo, modificarlo e condividerlo per qualsiasi scopo non commerciale. Le licenze delle librerie, dei dati e dei database che usa sono elencate in [NOTICE](NOTICE), e i testi delle licenze delle librerie integrate nel programma sono in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), che gli installatori includono.
