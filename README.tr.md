# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Türkçe**

OfflineDNAAnalyzer, bir tüketici DNA testinden (23andMe, AncestryDNA, MyHeritage ve diğerleri) indirdiğiniz ham DNA dosyasını okur ve kendi bilgisayarınızda yorumlar. Dosyanız hiçbir yere yüklenmez: program internete yalnızca seçtiğiniz kamuya açık bilimsel veri tabanlarını özgün kaynaklarından indirmek ve bunların daha yeni sürümlerinin olup olmadığını denetlemek için bağlanır.

Windows için bir masaüstü programıdır; Rust ile ve [Tauri](https://tauri.app/) kullanılarak yazılmıştır. Bir Linux sürümü planlanıyor.

> [!IMPORTANT]
> **OfflineDNAAnalyzer bir tıbbi cihaz değildir ve sonuçları bir tanı değildir.** Tüketici DNA çipleri, özellikle nadir varyantlarda hata yapar. Sağlığınız açısından önem taşıyabilecek her şey, harekete geçmeden önce klinik bir testle doğrulanmalı ve bir hekimle ya da genetik danışmanla konuşulmalıdır. Program olduğu gibi, hiçbir garanti verilmeden sunulur ve yazarları, sonuçlarına dayanılarak alınan kararlardan sorumlu tutulamaz.

## Neyi analiz eder

Programın on analizi vardır.

| Analiz | Durum | Ne gösterir | Başlıca kaynaklar |
|---|---|---|---|
| Sağlık | Kullanılabilir | Hastalıklarla ilişkili varyantlar (her sonucun ne kadar güvenilir olduğuna göre sıralanır: Güvenilir, Biraz şüpheli, Güvenilmez) ve APOE, faktör V Leiden, HFE, alfa-1 antitripsin, laktaz ve ABO kan grubu gibi iyi bilinen işaretçiler ile sağlık üzerinde incelenmiş etkisi olan, Neandertallerden miras kalan varyantlar (ağır COVID-19, tip 2 diyabet, ağrı…). Bir rapor, bir hekime götürmek üzere yazdırılabilir veya PDF olarak kaydedilebilir. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3 gen listesi |
| İlaçlar | Kullanılabilir | Varyantlarınızın ilaçlara verilen yanıtı (etkinlik, doz ve yan etkiler) klinik farmakogenetik kılavuzlarda tanımlandığı biçimde nasıl değiştirebileceği. | CPIC, DPWG, ClinPGx, ClinVar |
| Poligenik risk | Kullanılabilir | Varyantlarınızın 32 yaygın hastalık ve özellik için nasıl toplandığı; 1000 Genomes'taki 2.504 kişiyle karşılaştırılır. | PGS Catalog, 1000 Genomes |
| Özellikler | Kullanılabilir | HIrisPlex-S modelleriyle göz, saç ve cilt rengi ile birkaç gene bağlı özellikler (kafein, alkol, acı tat, kulak kiri ve diğerleri); her birinin kanıt gücüyle birlikte. | HIrisPlex-S, GWAS Catalog |
| Neandertal ve Denisova | Kullanılabilir | DNA'nızın kabaca ne kadarının Neandertallerden ve Denisovalılardan geldiği, taşıdığınız arkaik bölgeler ve etkisi incelenmiş arkaik varyantlar (sağlıkla ilgili olanlar Sağlık'tadır). | Sprime sonuçları, Vindija ve Denisova genomları |
| Ekstralar | Kullanılabilir | Akraba evliliği (homozigotluk bölgeleri), eşey kromozomları, bir akrabanın dosyasıyla yakınlık, imputasyonun eklediği şeyler ve yeni bir ClinVar sürümünde sizin için nelerin değiştiği. | Diğer analizlerin veri tabanları, HapMap genetik haritası |
| Köken | Kullanılabilir | Genomunuzun, dünyanın günümüzdeki halk gruplarının her birine ne kadar benzediği ve size en çok benzeyen halklar, bir küre üzerinde. | 1000 Genomes, HGDP, SGDP |
| Antik topluluklar | Kullanılabilir | Batılı avcı-toplayıcılardan, Anadolu çiftçilerinden ve bozkır çobanlarından payınız; DNA'sı sizinkine en çok benzeyen antik gruplar ve kişiler, tarihleri ve yerleriyle bir küre üzerinde. Benzemek, onlardan gelmek demek değildir. | Allen Ancient DNA Resource (AADR) |
| Özelliklerinizin tarihi | Kullanılabilir | Görünür etkisi olan, iyi incelenmiş varyantlar (gözler, cilt, laktaz, beslenme, bağışıklık) için taşıdıklarınız; makalelere göre her alelin dünyanın her bölgesine ne zaman ve hangi halklarla ulaştığı ve antik genomlarda her dönemde ne kadar yaygın olduğu. | AADR, 1000 Genomes, yayımlanmış çalışmalar |
| Haplogruplar | Kullanılabilir | Dosyada bu işaretçiler varsa anne (mitokondriyal) ve baba (Y kromozomu) soyları; her ana dalın nerede ortaya çıktığı bir küre üzerinde gösterilir. | PhyloTree, YFull YTree, YBrowse |

Haplogruplar dışındaki her analiz, çipinizin okumadığı konumları 1000 Genomes referans genomlarından çıkaran **imputasyonla** da çalıştırılabilir. İsteğe bağlıdır ve daha yavaştır; çıkarılan her şey bu şekilde işaretlenir ve güvenilmez sayılır.

## Dosyanız

Program 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA ve LivingDNA ham veri dosyalarını, VCF dosyalarını ve dört ya da beş sütunlu basit tabloları açar: düz hâlde, gzip ile sıkıştırılmış (`.gz`) ya da bir `.zip` içinde, indirdiğiniz gibi. Dosyanın referans genomunu (GRCh36, GRCh37 veya GRCh38) tanır ve UCSC dönüştürme tablolarıyla, bir analizin gerektirdiği yerlerde konumları GRCh37'ye taşır.

## Gizlilik ve internet bağlantısı

- DNA dosyanız bilgisayarınızda okunur ve hiçbir yere gönderilmez.
- Program internete yalnızca seçtiğiniz veri tabanlarını indirmek ve yeni sürümlerinin olup olmadığını denetlemek için bağlanır. Programın penceresinin kendisinin ağ erişimi yoktur.
- İsterseniz program, dosyayı yeniden analiz etmek zorunda kalmamanız için açık dosyayı ve sonuçlarını oturumlar arasında saklar. Bunlar, programın ayarlar klasöründe şifrelenmeden tutulur. Başka bir dosya açmak, bunu kapatmak ya da seçeneği kapatmak onları siler.

## Veri tabanları

Programla birlikte hiçbir veri tabanı gelmez. **Veri tabanları** sayfasında her analiz kullandığı kamuya açık veri tabanlarını listeler; her birini, yalnızca o analizi istediğinizde, özgün kaynağından indirirsiniz ve program onları bilgisayarınızda işler. Her veri tabanı, herhangi bir diskte kendi klasöründe tutulabilir.

Boyutlar çok değişir. Çoğu analizin gereksindiği veri tabanları küçüktür: birkaç megabayttan birkaç yüz megabayta kadar. Poligenik risk ve imputasyon, indirilmesi yaklaşık 15 GB olan ve işlendikten sonra 3 GB tutan 1000 Genomes referans genomlarını gerektirir. İsteğe bağlı en büyük veri tabanlarının (CADD, gnomAD ve arkaik genomlar) indirilmesi her biri için 50 ile 85 GB arasındadır ve işlendikten sonra çok daha küçüktür.

Bazı veri tabanları yalnızca ticari olmayan kullanıma izin verir (CADD) ya da verilerinin satılmasını yasaklar (ClinPGx; yayımladığı DPWG kılavuzları için de geçerlidir). Program bunu her indirmeden önce belirtir. Her veri tabanının lisansı [NOTICE](NOTICE) dosyasında listelenmiştir.

## Diller

Arayüz 26 dilde kullanılabilir. Sistem dilini kullanır ve ilk sayfadan değiştirilebilir. Veritabanlarındaki bazı metinler İngilizce gösterilir.

## Kaynaktan derleme

Henüz hazır kurulum paketleri yok. Programı Windows'ta derlemek için şunlar gerekir:

- Windows 11 (şimdiye kadar denenmiş tek sistem); Microsoft Edge WebView2 çalışma zamanını içerir;
- Microsoft C++ Build Tools ("Desktop development with C++" iş yükü);
- rustup üzerinden [Rust](https://rustup.rs/): depo sürümü (1.99.0) `rust-toolchain.toml` içinde sabitler ve rustup ilk kullanımda onu kurar;
- [Node.js](https://nodejs.org/) 22.12 veya üstü.

Ardından, deponun kök klasöründen, PowerShell'de:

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

Kurulum paketini derlemek için (hedefler `src-tauri/tauri.conf.json` içinde listelenmiştir):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Lisans

OfflineDNAAnalyzer'ın kaynak kodu [PolyForm Noncommercial License 1.0.0](LICENSE) altında erişilebilirdir: ticari olmayan her amaç için kullanabilir, değiştirebilir ve paylaşabilirsiniz. Kullandığı kütüphanelerin, verilerin ve veri tabanlarının lisansları [NOTICE](NOTICE) dosyasında listelenmiştir.
