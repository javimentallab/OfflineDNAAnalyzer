# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · **Tiếng Việt** · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![Phần phân tích Nguồn gốc tổ tiên của OfflineDNAAnalyzer: một quả địa cầu với các quốc gia được tô màu theo mức độ bộ gen giống với từng quần thể](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer đọc tệp dữ liệu thô mà bạn tải về từ một xét nghiệm ADN dành cho người tiêu dùng (23andMe, AncestryDNA, MyHeritage và các hãng khác) và diễn giải nó ngay trên máy tính của bạn. Tệp của bạn không bao giờ được tải lên đâu cả: chương trình chỉ kết nối internet để tải các cơ sở dữ liệu khoa học công khai mà bạn chọn, từ nguồn gốc của chúng, và để kiểm tra xem có phiên bản mới hơn của chúng hay không.

Đây là chương trình máy tính để bàn miễn phí cho Windows và Linux, viết bằng Rust với [Tauri](https://tauri.app/). **Hãy tải về từ [offlinednaanalyzer.com](https://offlinednaanalyzer.com/vi/download/)**, hoặc từ các [bản phát hành](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) của kho mã nguồn này.

> [!IMPORTANT]
> **OfflineDNAAnalyzer không phải là thiết bị y tế và kết quả của nó không phải là chẩn đoán.** Mục đích của nó chỉ nhằm cung cấp thông tin. Các chip ADN dành cho người tiêu dùng có sai sót, nhất là với các biến thể hiếm. Bất cứ điều gì có thể quan trọng đối với sức khỏe của bạn đều phải được xác nhận bằng một xét nghiệm lâm sàng và trao đổi với bác sĩ hoặc chuyên viên tư vấn di truyền trước khi bạn hành động. Chương trình được cung cấp nguyên trạng, không kèm bất kỳ bảo đảm nào, và các tác giả không chịu trách nhiệm về những quyết định được đưa ra dựa trên kết quả của nó.

## Chương trình phân tích gì

Chương trình có mười một phần phân tích.

| Phần phân tích | Hiển thị gì | Nguồn chính |
|---|---|---|
| Sức khỏe | Các biến thể liên quan đến bệnh tật, được sắp xếp theo mức độ đáng tin cậy của từng kết quả (Đáng tin cậy, Còn nghi ngờ, Không đáng tin cậy), cùng các dấu hiệu quen thuộc như APOE, yếu tố V Leiden, HFE, alpha-1 antitrypsin, lactase và nhóm máu ABO, và các biến thể thừa hưởng từ người Neanderthal có tác động đã được nghiên cứu lên sức khỏe (COVID-19 nặng, đái tháo đường típ 2, đau…). Báo cáo có thể in hoặc lưu thành PDF để mang đến bác sĩ. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, danh sách gen ACMG SF v3.3 |
| Thuốc | Các biến thể của bạn có thể làm thay đổi phản ứng với thuốc như thế nào (hiệu quả, liều dùng và tác dụng phụ), theo mô tả của các hướng dẫn dược di truyền lâm sàng. | CPIC, DPWG, ClinPGx, ClinVar |
| Nguy cơ đa gen | Các biến thể của bạn cộng lại ra sao đối với 32 bệnh và đặc điểm thường gặp, so với 2.504 người của 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Đặc điểm | Màu tóc và da theo các mô hình HIrisPlex-S, và các đặc điểm phụ thuộc vào một vài gen (caffeine, rượu, vị đắng, ráy tai và những đặc điểm khác), kèm mức độ mạnh yếu của bằng chứng cho từng đặc điểm. | HIrisPlex-S, GWAS Catalog |
| Neanderthal và Denisovan | Khoảng bao nhiêu ADN của bạn đến từ người Neanderthal và Denisovan, các đoạn cổ đại bạn mang và các biến thể cổ đại đã được nghiên cứu cùng tác động của chúng (những biến thể liên quan đến sức khỏe nằm trong phần Sức khỏe). | Kết quả Sprime, bộ gen Vindija và Denisova |
| Nguồn gốc tổ tiên | Bộ gen của bạn giống từng nhóm dân tộc hiện nay trên thế giới đến mức nào, và những dân tộc giống bạn nhất, hiển thị trên quả địa cầu. | 1000 Genomes, HGDP, SGDP |
| Các quần thể cổ đại | Tỷ lệ của bạn so với những người săn bắt hái lượm miền tây, nông dân Anatolia và người chăn nuôi thảo nguyên, cùng các nhóm và con người cổ đại có ADN giống bạn nhất, với niên đại và nơi chốn trên quả địa cầu. Giống nhau không có nghĩa là hậu duệ của họ. | Allen Ancient DNA Resource (AADR) |
| Đặc điểm của bạn trong lịch sử | Với các biến thể đã được nghiên cứu kỹ và có tác động nhìn thấy được (mắt, da, lactase, chế độ ăn, miễn dịch): bạn mang gì, mỗi alen đến từng vùng trên thế giới khi nào và cùng những dân tộc nào theo các bài báo, và nó phổ biến đến mức nào ở từng thời kỳ trong các bộ gen cổ đại. | AADR, 1000 Genomes, các nghiên cứu đã công bố |
| Nhóm đơn bội | Dòng mẹ (ty thể) và dòng cha (nhiễm sắc thể Y), khi tệp có các dấu hiệu đó, cùng nơi mỗi nhánh chính xuất hiện trên quả địa cầu. | PhyloTree, YFull YTree, YBrowse |
| Gia đình và bạn đời | Với tệp của những người khác đã cho phép bạn (bạn đời, cha mẹ, anh chị em hoặc người thân khác): những người cùng mang gen của một bệnh lặn, hai bản sao của bạn được tách riêng, và quan hệ họ hàng cùng lượng ADN mà mỗi cặp có chung. | ClinVar, ClinGen, GenCC |
| Phần bổ sung | Huyết thống gần (các đoạn đồng hợp tử liên tiếp), nhiễm sắc thể giới tính, phép nội suy bổ sung được gì, và điều gì thay đổi với bạn trong một bản phát hành ClinVar mới. | Các cơ sở dữ liệu của những phần phân tích khác, bản đồ di truyền HapMap |

Hầu hết các phần phân tích cũng có thể chạy với **phép nội suy**, tức là suy ra các vị trí mà chip của bạn không đọc được từ các bộ gen tham chiếu 1000 Genomes. Phép này là tùy chọn và chậm hơn, và mọi thứ được suy ra đều được đánh dấu như vậy và tính là không đáng tin cậy.

## Tệp của bạn

Chương trình mở được các tệp dữ liệu thô của 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA và LivingDNA, các tệp VCF và các bảng đơn giản bốn hoặc năm cột: ở dạng thuần văn bản, nén bằng gzip (`.gz`) hoặc nằm trong tệp `.zip`, đúng như bạn đã tải về. Nó nhận biết bộ gen tham chiếu của tệp (GRCh36, GRCh37 hoặc GRCh38) và, với các bảng chuyển đổi của UCSC, chuyển các vị trí sang GRCh37 khi một phần phân tích cần.

## Quyền riêng tư và kết nối internet

- Tệp ADN của bạn được đọc trên máy tính của bạn và không bao giờ được gửi đi đâu cả. Không có tài khoản người dùng, quảng cáo, phân tích truy cập hay đo từ xa.
- Chương trình chỉ kết nối internet để tải các cơ sở dữ liệu bạn chọn và để kiểm tra, khi bạn yêu cầu, xem chúng có phiên bản mới hay không. Bản thân cửa sổ của chương trình không có quyền truy cập mạng.
- Nếu bạn muốn, chương trình giữ lại tệp đang mở và kết quả của nó giữa các phiên làm việc, để bạn không phải phân tích lại. Chúng được mã hóa bằng mật khẩu do bạn chọn (Argon2id và XChaCha20-Poly1305), hoặc chỉ được lưu không mã hóa nếu bạn chọn như vậy. Mở một tệp khác, đóng tệp này hoặc tắt tùy chọn sẽ xóa chúng.

[Điều khoản sử dụng](ui/src/legal/vi/terms.md) và [chính sách quyền riêng tư](ui/src/legal/vi/privacy.md) cũng có trong chương trình, bằng mọi ngôn ngữ.

## Cơ sở dữ liệu

Chương trình không kèm sẵn cơ sở dữ liệu nào. Ở trang **Cơ sở dữ liệu**, mỗi phần phân tích liệt kê các cơ sở dữ liệu công khai mà nó dùng; bạn tải từng cái, từ nguồn gốc của nó, chỉ khi bạn muốn phần phân tích đó, và chương trình xử lý chúng trên máy tính của bạn. Mỗi cơ sở dữ liệu có thể được lưu trong thư mục riêng, trên bất kỳ ổ đĩa nào.

Dung lượng chênh lệch rất nhiều. Các cơ sở dữ liệu mà hầu hết phần phân tích cần thì nhỏ, từ vài megabyte đến vài trăm. Nguy cơ đa gen và phép nội suy cần các bộ gen tham chiếu 1000 Genomes, khoảng 15 GB khi tải về và 3 GB sau khi xử lý. Các cơ sở dữ liệu tùy chọn lớn nhất (CADD, gnomAD và các bộ gen cổ đại) có dung lượng tải về từ 50 đến 85 GB mỗi cái, và nhỏ hơn nhiều sau khi xử lý.

Một số cơ sở dữ liệu chỉ cho phép dùng phi thương mại (CADD) hoặc cấm bán dữ liệu của chúng (ClinPGx). Chương trình nói rõ điều đó trước mỗi lần tải. Giấy phép của từng cơ sở dữ liệu được liệt kê trong [NOTICE](NOTICE).

## Ngôn ngữ

Giao diện có 26 ngôn ngữ. Giao diện dùng ngôn ngữ của hệ thống và có thể đổi ở trang đầu tiên. Một số nội dung từ cơ sở dữ liệu được hiển thị bằng tiếng Anh.

## Biên dịch từ mã nguồn

Để biên dịch chương trình, bạn cần:

- Trên Windows: Windows 11 (vốn đã có sẵn Microsoft Edge WebView2 runtime) và Microsoft C++ Build Tools (gói "Desktop development with C++").
- Trên Linux: các thư viện mà Tauri cần. Trên Debian, Ubuntu hoặc Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) thông qua rustup: kho mã nguồn cố định phiên bản (1.99.0) trong `rust-toolchain.toml`, và rustup cài đặt nó ở lần dùng đầu tiên.
- [Node.js](https://nodejs.org/) 22.12 trở lên.

Chương trình đã được thử nghiệm trên Windows 11 và Linux Mint. Sau đó, từ thư mục gốc của kho mã nguồn (trong PowerShell trên Windows):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Để chạy chương trình ở chế độ phát triển, cũng từ thư mục gốc của kho mã nguồn:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Trên Linux, `ui/node_modules/.bin/tauri dev`. Để tạo trình cài đặt (`src-tauri/tauri.conf.json` liệt kê các đích), dùng `build` thay cho `dev`.

## Quyên góp

OfflineDNAAnalyzer miễn phí và không có quảng cáo. Nếu bạn thấy chương trình hữu ích và muốn giúp duy trì nó, bạn có thể quyên góp qua [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) hoặc [GitHub Sponsors](https://github.com/sponsors/javimentallab). Khoản quyên góp là tự nguyện và không phải là giá của chương trình: nó không mang lại quyền đối với bất kỳ chức năng, hỗ trợ, bản cập nhật hay bảo đảm bổ sung nào.

## Đóng góp và bảo mật

Lỗi, ý tưởng và thay đổi: xem [CONTRIBUTING.md](CONTRIBUTING.md). Đừng bao giờ đính kèm tệp ADN hay kết quả của bạn vào một issue: các issue là công khai. Các vấn đề bảo mật xin gửi riêng qua [SECURITY.md](SECURITY.md).

## Giấy phép

OfflineDNAAnalyzer có mã nguồn công khai theo [PolyForm Noncommercial License 1.0.0](LICENSE): bạn có thể dùng, thay đổi và chia sẻ nó cho bất kỳ mục đích phi thương mại nào. Giấy phép của các thư viện, dữ liệu và cơ sở dữ liệu mà nó dùng được liệt kê trong [NOTICE](NOTICE), và văn bản giấy phép của các thư viện được tích hợp trong chương trình nằm trong [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), được các trình cài đặt kèm theo.
