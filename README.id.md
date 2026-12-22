# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · **Bahasa Indonesia** · [العربية](README.ar.md) · [עברית](README.he.md)

![Analisis Asal-usul leluhur di OfflineDNAAnalyzer: sebuah globe dengan negara-negara yang diwarnai menurut seberapa mirip genom dengan setiap populasi](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer membaca berkas data mentah DNA yang Anda unduh dari tes DNA konsumen (23andMe, AncestryDNA, MyHeritage, dan lainnya) dan menafsirkannya di komputer Anda sendiri. Berkas Anda tidak pernah diunggah ke mana pun: program hanya tersambung ke internet untuk mengunduh basis data ilmiah publik yang Anda pilih, dari sumber aslinya, dan untuk memeriksa apakah ada versi yang lebih baru.

Ini adalah program desktop gratis untuk Windows dan Linux, ditulis dengan Rust dan [Tauri](https://tauri.app/). **Unduh dari [offlinednaanalyzer.com](https://offlinednaanalyzer.com/id/download/)**, atau dari [rilis](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) repositori ini.

> [!IMPORTANT]
> **OfflineDNAAnalyzer bukan alat medis dan hasilnya bukan diagnosis.** Tujuannya hanya untuk memberi informasi. Chip DNA konsumen bisa membuat kesalahan, terutama pada varian langka. Apa pun yang mungkin penting bagi kesehatan Anda harus dikonfirmasi dengan tes klinis dan dibicarakan dengan dokter atau konselor genetik sebelum Anda bertindak. Program ini disediakan apa adanya, tanpa jaminan apa pun, dan para penulisnya tidak bertanggung jawab atas keputusan yang diambil berdasarkan hasilnya.

## Apa yang dianalisis

Program ini memiliki sebelas analisis.

| Analisis | Apa yang ditampilkan | Sumber utama |
|---|---|---|
| Kesehatan | Varian yang terkait penyakit, diurutkan menurut seberapa andal setiap hasil (Andal, Sedikit ragu, Tidak andal), dan penanda yang sudah dikenal baik seperti APOE, faktor V Leiden, HFE, alfa-1 antitripsin, laktase, dan golongan darah ABO, serta varian warisan Neanderthal dengan pengaruh kesehatan yang telah dipelajari (COVID-19 berat, diabetes tipe 2, nyeri…). Laporan dapat dicetak atau disimpan sebagai PDF untuk dibawa ke dokter. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, daftar gen ACMG SF v3.3 |
| Obat-obatan | Bagaimana varian Anda dapat mengubah respons terhadap obat (kemanjuran, dosis, dan efek samping), seperti dijelaskan pedoman klinis farmakogenetika. | CPIC, DPWG, ClinPGx, ClinVar |
| Risiko poligenik | Bagaimana varian Anda berjumlah pada 32 penyakit dan sifat yang umum, dibandingkan dengan 2.504 orang 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Sifat | Warna rambut dan kulit dengan model HIrisPlex-S, dan sifat yang bergantung pada beberapa gen (kafein, alkohol, rasa pahit, kotoran telinga, dan lainnya), masing-masing dengan kekuatan buktinya. | HIrisPlex-S, GWAS Catalog |
| Neanderthal dan Denisovan | Kira-kira berapa banyak DNA Anda yang berasal dari Neanderthal dan Denisovan, bentangan arkaik yang Anda bawa, dan varian arkaik yang dipelajari beserta pengaruhnya (yang terkait kesehatan ada di Kesehatan). | Hasil Sprime, genom Vindija dan Denisova |
| Asal-usul leluhur | Seberapa banyak genom Anda yang mirip dengan setiap kelompok bangsa masa kini di dunia, dan bangsa mana yang paling mirip dengan Anda, pada sebuah globe. | 1000 Genomes, HGDP, SGDP |
| Populasi kuno | Bagian Anda dari pemburu-pengumpul barat, petani Anatolia, dan penggembala stepa, serta kelompok dan orang kuno yang DNA-nya paling mirip dengan Anda, beserta tanggal dan tempatnya pada sebuah globe. Mirip bukan berarti keturunan. | Allen Ancient DNA Resource (AADR) |
| Sifat Anda dalam sejarah | Untuk varian yang telah dipelajari dengan baik dengan pengaruh yang terlihat (mata, kulit, laktase, pola makan, kekebalan), apa yang Anda bawa, kapan dan bersama bangsa mana setiap alel mencapai setiap wilayah dunia menurut artikel, dan seberapa umum alel itu pada setiap periode dalam genom kuno. | AADR, 1000 Genomes, studi yang diterbitkan |
| Haplogrup | Garis keturunan ibu (mitokondria) dan ayah (kromosom Y), bila berkas memiliki penanda itu, beserta tempat setiap cabang utama muncul pada sebuah globe. | PhyloTree, YFull YTree, YBrowse |
| Keluarga dan pasangan | Dengan berkas orang lain yang telah memberi Anda izin (pasangan, orang tua, saudara kandung, atau kerabat lain): pembawa penyakit resesif yang sama, kedua salinan Anda yang dipisahkan, serta kekerabatan dan DNA yang dimiliki bersama oleh setiap pasangan orang. | ClinVar, ClinGen, GenCC |
| Tambahan | Perkawinan sedarah (runtutan homozigositas), kromosom seks, apa yang ditambahkan imputasi, dan apa yang berubah bagi Anda pada rilis ClinVar baru. | Basis data analisis lain, peta genetik HapMap |

Sebagian besar analisis juga dapat dijalankan dengan **imputasi**, yang menyimpulkan posisi yang tidak dibaca chip Anda dari genom rujukan 1000 Genomes. Ini opsional dan lebih lambat, dan semua yang disimpulkan ditandai demikian dan dihitung sebagai tidak andal.

## Berkas Anda

Program membuka berkas data mentah 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, dan LivingDNA, berkas VCF, dan tabel sederhana empat atau lima kolom: polos, dikompresi dengan gzip (`.gz`) atau di dalam `.zip`, seperti yang Anda unduh. Program mengenali genom rujukan berkas (GRCh36, GRCh37, atau GRCh38) dan, dengan tabel konversi UCSC, memindahkan posisi ke GRCh37 bila sebuah analisis memerlukannya.

## Privasi dan sambungan internet

- Berkas DNA Anda dibaca di komputer Anda dan tidak pernah dikirim ke mana pun. Tidak ada akun pengguna, iklan, analitik, maupun telemetri.
- Program hanya tersambung ke internet untuk mengunduh basis data yang Anda pilih dan untuk memeriksa, bila Anda memintanya, apakah ada versi barunya. Jendela program itu sendiri tidak memiliki akses jaringan.
- Jika Anda mau, program menyimpan berkas yang terbuka dan hasilnya di antara sesi, sehingga Anda tidak perlu menganalisisnya lagi. Keduanya dienkripsi dengan kata sandi yang Anda pilih (Argon2id dan XChaCha20-Poly1305), atau disimpan tanpa enkripsi hanya jika Anda menghendakinya. Membuka berkas lain, menutup berkas ini, atau mematikan opsi itu akan menghapusnya.

[Syarat dan ketentuan penggunaan](ui/src/legal/id/terms.md) dan [Kebijakan privasi](ui/src/legal/id/privacy.md) juga tersedia di dalam program, dalam setiap bahasa.

## Basis data

Tidak ada basis data yang disertakan bersama program. Pada halaman **Basis data**, setiap analisis mencantumkan basis data publik yang dipakainya; Anda mengunduh masing-masing, dari sumber aslinya, hanya saat Anda menginginkan analisis itu, dan program memprosesnya di komputer Anda. Setiap basis data dapat disimpan di foldernya sendiri, pada diska mana pun.

Ukurannya sangat bervariasi. Basis data yang diperlukan sebagian besar analisis berukuran kecil, dari beberapa megabita hingga beberapa ratus. Risiko poligenik dan imputasi memerlukan genom rujukan 1000 Genomes, sekitar 15 GB untuk diunduh dan 3 GB setelah diproses. Basis data opsional terbesar (CADD, gnomAD, dan genom arkaik) masing-masing 50 sampai 85 GB untuk diunduh, dan jauh lebih kecil setelah diproses.

Beberapa basis data hanya mengizinkan penggunaan nonkomersial (CADD) atau melarang penjualan datanya (ClinPGx). Program menyatakannya sebelum setiap unduhan. Lisensi setiap basis data tercantum di [NOTICE](NOTICE).

## Bahasa

Antarmuka tersedia dalam 26 bahasa. Antarmuka mengikuti bahasa sistem dan dapat diubah di halaman pertama. Sebagian teks dari basis data ditampilkan dalam bahasa Inggris.

## Membangun dari kode sumber

Untuk membangun program, Anda memerlukan:

- Di Windows: Windows 11 (yang menyertakan runtime Microsoft Edge WebView2) dan Microsoft C++ Build Tools (beban kerja "Desktop development with C++").
- Di Linux: pustaka yang diperlukan Tauri. Di Debian, Ubuntu, atau Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) melalui rustup: repositori menetapkan versinya (1.99.0) di `rust-toolchain.toml`, dan rustup memasangnya saat pertama kali dipakai.
- [Node.js](https://nodejs.org/) 22.12 atau lebih baru.

Program telah diuji di Windows 11 dan Linux Mint. Lalu, dari akar repositori (di PowerShell pada Windows):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Untuk menjalankan program dalam mode pengembangan, juga dari akar repositori:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Di Linux, `ui/node_modules/.bin/tauri dev`. Untuk membangun pemasang (`src-tauri/tauri.conf.json` mencantumkan targetnya), gunakan `build` sebagai ganti `dev`.

## Donasi

OfflineDNAAnalyzer gratis dan tidak memuat iklan. Jika program ini bermanfaat bagi Anda dan Anda ingin membantu memeliharanya, Anda dapat memberikan donasi melalui [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) atau [GitHub Sponsors](https://github.com/sponsors/javimentallab). Donasi bersifat sukarela dan bukan merupakan harga program: donasi tidak memberikan hak atas fitur, dukungan, pembaruan, maupun jaminan tambahan.

## Berkontribusi dan keamanan

Bug, gagasan, dan perubahan: lihat [CONTRIBUTING.md](CONTRIBUTING.md). Jangan pernah melampirkan berkas DNA atau hasil Anda pada sebuah isu: isu bersifat publik. Masalah keamanan disampaikan secara pribadi melalui [SECURITY.md](SECURITY.md).

## Lisensi

OfflineDNAAnalyzer adalah kode sumber yang tersedia di bawah [PolyForm Noncommercial License 1.0.0](LICENSE): Anda boleh memakai, mengubah, dan membagikannya untuk tujuan nonkomersial apa pun. Lisensi pustaka, data, dan basis data yang dipakainya tercantum di [NOTICE](NOTICE), dan teks lisensi pustaka yang tertanam dalam program ada di [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), yang disertakan pemasang.
