# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · **Türkçe** · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![OfflineDNAAnalyzer'ın Köken analizi: ülkeleri, genomun her bir topluluğa ne kadar benzediğine göre renklendirilmiş bir küre](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer, bir tüketici DNA testinden (23andMe, AncestryDNA, MyHeritage ve diğerleri) indirdiğiniz ham DNA dosyasını okur ve kendi bilgisayarınızda yorumlar. Dosyanız hiçbir yere yüklenmez: program internete yalnızca seçtiğiniz kamuya açık bilimsel veri tabanlarını özgün kaynaklarından indirmek ve bunların daha yeni sürümlerinin olup olmadığını denetlemek için bağlanır.

Windows ve Linux için ücretsiz bir masaüstü programıdır; Rust ile ve [Tauri](https://tauri.app/) kullanılarak yazılmıştır. **Programı [offlinednaanalyzer.com](https://offlinednaanalyzer.com/tr/download/) adresinden indirin**; bu deponun [sürümlerinde](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) de bulunur.

> [!IMPORTANT]
> **OfflineDNAAnalyzer bir tıbbi cihaz değildir ve sonuçları bir tanı değildir.** Amacı yalnızca bilgilendirmedir. Tüketici DNA çipleri, özellikle nadir varyantlarda hata yapar. Sağlığınız açısından önem taşıyabilecek her şey, harekete geçmeden önce klinik bir testle doğrulanmalı ve bir hekimle ya da genetik danışmanla konuşulmalıdır. Program olduğu gibi, hiçbir garanti verilmeden sunulur ve yazarları, sonuçlarına dayanılarak alınan kararlardan sorumlu tutulamaz.

## Neyi analiz eder

Programın on bir analizi vardır.

| Analiz | Ne gösterir | Başlıca kaynaklar |
|---|---|---|
| Sağlık | Hastalıklarla ilişkili varyantlar (her sonucun ne kadar güvenilir olduğuna göre sıralanır: Güvenilir, Biraz şüpheli, Güvenilmez) ve APOE, faktör V Leiden, HFE, alfa-1 antitripsin, laktaz ve ABO kan grubu gibi iyi bilinen işaretçiler ile sağlık üzerinde incelenmiş etkisi olan, Neandertallerden miras kalan varyantlar (ağır COVID-19, tip 2 diyabet, ağrı…). Bir rapor, bir hekime götürmek üzere yazdırılabilir veya PDF olarak kaydedilebilir. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3 gen listesi |
| İlaçlar | Varyantlarınızın ilaçlara verilen yanıtı (etkinlik, doz ve yan etkiler) klinik farmakogenetik kılavuzlarda tanımlandığı biçimde nasıl değiştirebileceği. | CPIC, DPWG, ClinPGx, ClinVar |
| Poligenik risk | Varyantlarınızın 32 yaygın hastalık ve özellik için nasıl toplandığı; 1000 Genomes'taki 2.504 kişiyle karşılaştırılır. | PGS Catalog, 1000 Genomes |
| Özellikler | HIrisPlex-S modelleriyle saç ve cilt rengi ile birkaç gene bağlı özellikler (kafein, alkol, acı tat, kulak kiri ve diğerleri); her birinin kanıt gücüyle birlikte. | HIrisPlex-S, GWAS Catalog |
| Neandertal ve Denisova | DNA'nızın kabaca ne kadarının Neandertallerden ve Denisovalılardan geldiği, taşıdığınız arkaik bölgeler ve etkisi incelenmiş arkaik varyantlar (sağlıkla ilgili olanlar Sağlık'tadır). | Sprime sonuçları, Vindija ve Denisova genomları |
| Köken | Genomunuzun, dünyanın günümüzdeki halk gruplarının her birine ne kadar benzediği ve size en çok benzeyen halklar, bir küre üzerinde. | 1000 Genomes, HGDP, SGDP |
| Antik topluluklar | Batılı avcı-toplayıcılardan, Anadolu çiftçilerinden ve bozkır çobanlarından payınız; DNA'sı sizinkine en çok benzeyen antik gruplar ve kişiler, tarihleri ve yerleriyle bir küre üzerinde. Benzemek, onlardan gelmek demek değildir. | Allen Ancient DNA Resource (AADR) |
| Özelliklerinizin tarihi | Görünür etkisi olan, iyi incelenmiş varyantlar (gözler, cilt, laktaz, beslenme, bağışıklık) için taşıdıklarınız; makalelere göre her alelin dünyanın her bölgesine ne zaman ve hangi halklarla ulaştığı ve antik genomlarda her dönemde ne kadar yaygın olduğu. | AADR, 1000 Genomes, yayımlanmış çalışmalar |
| Haplogruplar | Dosyada bu işaretçiler varsa anne (mitokondriyal) ve baba (Y kromozomu) soyları; her ana dalın nerede ortaya çıktığı bir küre üzerinde gösterilir. | PhyloTree, YFull YTree, YBrowse |
| Aile ve eş | Size izin vermiş başka kişilerin (eşiniz, anne babanız, kardeşleriniz veya diğer akrabalarınız) dosyalarıyla: aynı çekinik hastalıkların taşıyıcıları, birbirinden ayrılmış iki kopyanız ve her ikilinin akrabalığı ile paylaştığı DNA. | ClinVar, ClinGen, GenCC |
| Ekstralar | Akraba evliliği (homozigotluk bölgeleri), eşey kromozomları, imputasyonun eklediği şeyler ve yeni bir ClinVar sürümünde sizin için nelerin değiştiği. | Diğer analizlerin veri tabanları, HapMap genetik haritası |

Çoğu analiz, çipinizin okumadığı konumları 1000 Genomes referans genomlarından çıkaran **imputasyonla** da çalıştırılabilir. İsteğe bağlıdır ve daha yavaştır; çıkarılan her şey bu şekilde işaretlenir ve güvenilmez sayılır.

## Dosyanız

Program 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA ve LivingDNA ham veri dosyalarını, VCF dosyalarını ve dört ya da beş sütunlu basit tabloları açar: düz hâlde, gzip ile sıkıştırılmış (`.gz`) ya da bir `.zip` içinde, indirdiğiniz gibi. Dosyanın referans genomunu (GRCh36, GRCh37 veya GRCh38) tanır ve UCSC dönüştürme tablolarıyla, bir analizin gerektirdiği yerlerde konumları GRCh37'ye taşır.

## Gizlilik ve internet bağlantısı

- DNA dosyanız bilgisayarınızda okunur ve hiçbir yere gönderilmez. Kullanıcı hesapları, reklam, analitik veya telemetri yoktur.
- Program internete yalnızca seçtiğiniz veri tabanlarını indirmek ve siz istediğinizde yeni sürümlerinin olup olmadığını denetlemek için bağlanır. Programın penceresinin kendisinin ağ erişimi yoktur.
- İsterseniz program, dosyayı yeniden analiz etmek zorunda kalmamanız için açık dosyayı ve sonuçlarını oturumlar arasında saklar. Bunlar seçtiğiniz bir parolayla (Argon2id ve XChaCha20-Poly1305) şifrelenir ya da yalnızca siz öyle derseniz şifrelenmeden tutulur. Başka bir dosya açmak, bunu kapatmak ya da seçeneği kapatmak onları siler.

[Kullanım koşulları](ui/src/legal/tr/terms.md) ve [gizlilik politikası](ui/src/legal/tr/privacy.md) programda da, her dilde bulunur.

## Veri tabanları

Programla birlikte hiçbir veri tabanı gelmez. **Veri tabanları** sayfasında her analiz kullandığı kamuya açık veri tabanlarını listeler; her birini, yalnızca o analizi istediğinizde, özgün kaynağından indirirsiniz ve program onları bilgisayarınızda işler. Her veri tabanı, herhangi bir diskte kendi klasöründe tutulabilir.

Boyutlar çok değişir. Çoğu analizin gereksindiği veri tabanları küçüktür: birkaç megabayttan birkaç yüz megabayta kadar. Poligenik risk ve imputasyon, indirilmesi yaklaşık 15 GB olan ve işlendikten sonra 3 GB tutan 1000 Genomes referans genomlarını gerektirir. İsteğe bağlı en büyük veri tabanlarının (CADD, gnomAD ve arkaik genomlar) indirilmesi her biri için 50 ile 85 GB arasındadır ve işlendikten sonra çok daha küçüktür.

Bazı veri tabanları yalnızca ticari olmayan kullanıma izin verir (CADD) ya da verilerinin satılmasını yasaklar (ClinPGx). Program bunu her indirmeden önce belirtir. Her veri tabanının lisansı [NOTICE](NOTICE) dosyasında listelenmiştir.

## Diller

Arayüz 26 dilde kullanılabilir. Sistem dilini kullanır ve ilk sayfadan değiştirebilirsiniz. Veri tabanlarındaki bazı metinler İngilizce gösterilir.

## Kaynaktan derleme

Programı derlemek için şunlar gerekir:

- Windows'ta: Windows 11 (Microsoft Edge WebView2 çalışma zamanını içerir) ve Microsoft C++ Build Tools ("C++ ile masaüstü geliştirme" iş yükü).
- Linux'ta: Tauri'nin gerektirdiği kütüphaneler. Debian, Ubuntu veya Mint'te: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- rustup üzerinden [Rust](https://rustup.rs/): depo sürümü (1.99.0) `rust-toolchain.toml` içinde sabitler ve rustup ilk kullanımda onu kurar.
- [Node.js](https://nodejs.org/) 22.12 veya üstü.

Windows 11 ve Linux Mint'te denenmiştir. Ardından, deponun kök klasöründen (Windows'ta PowerShell'de):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Programı geliştirme kipinde çalıştırmak için, yine deponun kök klasöründen:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Linux'ta `ui/node_modules/.bin/tauri dev`. Kurulum paketlerini derlemek için (hedefler `src-tauri/tauri.conf.json` içinde listelenmiştir) `dev` yerine `build` kullanın.

## Bağışlar

OfflineDNAAnalyzer ücretsizdir ve reklam içermez. İşinize yarıyorsa ve sürdürülmesine yardımcı olmak istiyorsanız [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) veya [GitHub Sponsors](https://github.com/sponsors/javimentallab) üzerinden bağış yapabilirsiniz. Bağış gönüllüdür ve programın bedeli değildir: ek işlev, destek, güncelleme veya ek garanti hakkı vermez.

## Katkı ve güvenlik

Hatalar, fikirler ve değişiklikler için [CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bakın. DNA dosyanızı veya sonuçlarınızı asla bir sorun kaydına (issue) eklemeyin: sorun kayıtları herkese açıktır. Güvenlik sorunları [SECURITY.md](SECURITY.md) üzerinden gizli olarak bildirilir.

## Lisans

OfflineDNAAnalyzer'ın kaynak kodu [PolyForm Noncommercial License 1.0.0](LICENSE) altında erişilebilirdir: ticari olmayan her amaç için kullanabilir, değiştirebilir ve paylaşabilirsiniz. Kullandığı kütüphanelerin, verilerin ve veri tabanlarının lisansları [NOTICE](NOTICE) dosyasında listelenmiştir; programa yerleşik kütüphanelerin lisans metinleri ise kurulum paketlerinin içerdiği [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) dosyasındadır.
