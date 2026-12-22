# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![L'analisi delle Origini di OfflineDNAAnalyzer: un globo con i paesi colorati in base a quanta parte del genoma somiglia a ciascuna popolazione](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer legge il file di DNA grezzo che scarichi da un test del DNA per il grande pubblico (23andMe, AncestryDNA, MyHeritage e altri) e lo interpreta sul tuo computer. Il tuo file non viene mai caricato da nessuna parte: il programma si connette a internet solo per scaricare i database scientifici pubblici che scegli, dalle loro fonti originali, e per controllare se ne esistono versioni più recenti.

È un programma desktop gratuito per Windows e Linux, scritto in Rust con [Tauri](https://tauri.app/). **Scaricalo da [offlinednaanalyzer.com](https://offlinednaanalyzer.com/it/download/)**, oppure dalle [release](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) di questo repository.

> [!IMPORTANT]
> **OfflineDNAAnalyzer non è un dispositivo medico e i suoi risultati non sono una diagnosi.** La sua finalità è esclusivamente informativa. I chip del DNA per il grande pubblico commettono errori, soprattutto con le varianti rare. Qualsiasi cosa possa riguardare la tua salute va confermata con un test clinico e discussa con un medico o un consulente genetico prima di agire. Il programma viene fornito così com'è, senza alcuna garanzia, e i suoi autori non si assumono alcuna responsabilità per le decisioni prese sulla base dei suoi risultati.

## Cosa analizza

Il programma ha undici analisi.

| Analisi | Cosa mostra | Fonti principali |
|---|---|---|
| Salute | Varianti legate a malattie, ordinate in base all'affidabilità di ogni risultato (Affidabile, Qualche dubbio, Inaffidabile), e marcatori ben noti come APOE, fattore V Leiden, HFE, alfa-1 antitripsina, lattasi e il gruppo sanguigno AB0, e varianti ereditate dai Neanderthal con un effetto studiato sulla salute (COVID-19 grave, diabete di tipo 2, dolore…). Si può stampare un referto o salvarlo come PDF da portare a un medico. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, elenco di geni ACMG SF v3.3 |
| Farmaci | Come le tue varianti possono cambiare la risposta ai farmaci (efficacia, dose ed effetti collaterali), come descritto dalle linee guida cliniche di farmacogenetica. | CPIC, DPWG, ClinPGx, ClinVar |
| Rischio poligenico | Come si sommano le tue varianti per 32 malattie e tratti comuni, rispetto alle 2.504 persone di 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Tratti | Colore di capelli e pelle con i modelli HIrisPlex-S, e tratti che dipendono da pochi geni (caffeina, alcol, gusto amaro, cerume e altri), ciascuno con la solidità della sua evidenza. | HIrisPlex-S, GWAS Catalog |
| Neanderthal e Denisova | Approssimativamente quanta parte del tuo DNA proviene da Neanderthal e Denisova, i tratti arcaici che porti e le varianti arcaiche studiate con il loro effetto (quelle sulla salute sono in Salute). | Risultati di Sprime, genomi di Vindija e di Denisova |
| Origini | Quanta parte del tuo genoma somiglia a ciascun gruppo di popoli attuali del mondo, e i popoli che ti somigliano di più, su un globo. | 1000 Genomes, HGDP, SGDP |
| Popolazioni antiche | Le tue quote di cacciatori-raccoglitori occidentali, agricoltori anatolici e pastori della steppa, e i gruppi e le persone antiche il cui DNA somiglia di più al tuo, con la loro data e il loro luogo su un globo. Somigliare non è discendere da loro. | Allen Ancient DNA Resource (AADR) |
| I tuoi tratti nella storia | Per varianti ben studiate con un effetto visibile (occhi, pelle, lattasi, alimentazione, immunità), cosa porti, quando e con quali popoli ogni allele è arrivato in ogni regione del mondo secondo gli articoli, e quanto era comune in ogni periodo nei genomi antichi. | AADR, 1000 Genomes, studi pubblicati |
| Aplogruppi | Linee materna (mitocondriale) e paterna (cromosoma Y), quando il file ha quei marcatori, con dove è nato ogni ramo principale su un globo. | PhyloTree, YFull YTree, YBrowse |
| Famiglia e partner | Con i file di altre persone che ti hanno dato il loro permesso (il tuo partner, i genitori, i fratelli o altri parenti): portatori delle stesse malattie recessive, le tue due copie separate, e la parentela e il DNA che condivide ogni coppia. | ClinVar, ClinGen, GenCC |
| Extra | Consanguineità (tratti di omozigosi), cromosomi sessuali, cosa aggiunge l'imputazione e cosa è cambiato per te in una nuova versione di ClinVar. | I database delle altre analisi, mappa genetica HapMap |

La maggior parte delle analisi può essere eseguita anche con **imputazione**, che deduce le posizioni che il tuo chip non legge a partire dai genomi di riferimento di 1000 Genomes. È facoltativa e più lenta, e tutto ciò che viene dedotto è contrassegnato come tale e conteggiato come inaffidabile.

## Il tuo file

Il programma apre i file di dati grezzi di 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA e LivingDNA, i file VCF e semplici tabelle di quattro o cinque colonne: semplici, compressi con gzip (`.gz`) o dentro uno `.zip`, così come li hai scaricati. Riconosce il genoma di riferimento del file (GRCh36, GRCh37 o GRCh38) e, con le tabelle di conversione dell'UCSC, sposta le posizioni su GRCh37 dove un'analisi lo richiede.

## Privacy e connessione a internet

- Il tuo file di DNA viene letto sul tuo computer e non viene mai inviato da nessuna parte. Non ci sono account utente, pubblicità, statistiche di utilizzo né telemetria.
- Il programma si connette a internet solo per scaricare i database che scegli e per controllare, quando glielo chiedi, se hanno nuove versioni. La finestra del programma in sé non ha accesso alla rete.
- Se vuoi, il programma conserva il file aperto e i suoi risultati tra una sessione e l'altra, così non devi analizzarlo di nuovo. Vengono cifrati con una password che scegli tu (Argon2id e XChaCha20-Poly1305), oppure conservati senza cifratura solo se lo indichi tu. Aprire un altro file, chiudere questo o disattivare l'opzione li elimina.

Le [condizioni d'uso](ui/src/legal/it/terms.md) e l'[informativa sulla privacy](ui/src/legal/it/privacy.md) si trovano anche nel programma, in tutte le lingue.

## Database

Nessun database viene fornito con il programma. Nella pagina **Database** ogni analisi elenca i database pubblici che usa; ne scarichi ciascuno, dalla sua fonte originale, solo quando vuoi quell'analisi, e il programma lo elabora sul tuo computer. Ogni database può essere conservato nella sua cartella, su qualsiasi disco.

Le dimensioni variano molto. I database di cui hanno bisogno la maggior parte delle analisi sono piccoli, da pochi megabyte a qualche centinaio. Rischio poligenico e imputazione richiedono i genomi di riferimento di 1000 Genomes, circa 15 GB da scaricare e 3 GB una volta elaborati. I database facoltativi più grandi (CADD, gnomAD e i genomi arcaici) richiedono da 50 a 85 GB ciascuno da scaricare, e molto meno una volta elaborati.

Alcuni database consentono solo l'uso non commerciale (CADD) o vietano di vendere i propri dati (ClinPGx). Il programma lo dice prima di ogni download. La licenza di ogni database è elencata in [NOTICE](NOTICE).

## Lingue

L'interfaccia è disponibile in 26 lingue. Segue la lingua del sistema e si può cambiare nella prima pagina. Alcuni testi dei database sono mostrati in inglese.

## Compilare dal codice sorgente

Per compilare il programma servono:

- Su Windows: Windows 11 (che include il runtime Microsoft Edge WebView2) e i Microsoft C++ Build Tools (il carico di lavoro «Sviluppo di applicazioni desktop con C++»).
- Su Linux: le librerie di cui ha bisogno Tauri. Su Debian, Ubuntu o Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) tramite rustup: il repository fissa la versione (1.99.0) in `rust-toolchain.toml`, e rustup la installa al primo utilizzo.
- [Node.js](https://nodejs.org/) 22.12 o successivo.

È stato provato su Windows 11 e Linux Mint. Poi, dalla radice del repository (in PowerShell su Windows):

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

Su Linux, `ui/node_modules/.bin/tauri dev`. Per compilare gli installatori (`src-tauri/tauri.conf.json` elenca i target), usa `build` invece di `dev`.

## Donazioni

OfflineDNAAnalyzer è gratuito e non contiene pubblicità. Se ti è utile e vuoi aiutare a mantenerlo, puoi fare una donazione tramite [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) o [GitHub Sponsors](https://github.com/sponsors/javimentallab). La donazione è volontaria e non è il prezzo del programma: non dà diritto a funzioni, assistenza, aggiornamenti né garanzie aggiuntive.

## Contribuire e sicurezza

Errori, idee e modifiche: vedi [CONTRIBUTING.md](CONTRIBUTING.md). Non allegare mai il tuo file di DNA né i tuoi risultati a una segnalazione: le segnalazioni sono pubbliche. I problemi di sicurezza vanno segnalati in privato tramite [SECURITY.md](SECURITY.md).

## Licenza

OfflineDNAAnalyzer è codice sorgente disponibile con licenza [PolyForm Noncommercial License 1.0.0](LICENSE): puoi usarlo, modificarlo e condividerlo per qualsiasi scopo non commerciale. Le licenze delle librerie, dei dati e dei database che usa sono elencate in [NOTICE](NOTICE), e i testi delle licenze delle librerie integrate nel programma sono in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), che gli installatori includono.
