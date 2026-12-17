# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Tiếng Việt**

OfflineDNAAnalyzer đọc tệp dữ liệu thô mà bạn tải về từ một xét nghiệm ADN dành cho người tiêu dùng (23andMe, AncestryDNA, MyHeritage và các hãng khác) và diễn giải nó ngay trên máy tính của bạn. Tệp của bạn không bao giờ được tải lên đâu cả: chương trình chỉ kết nối internet để tải các cơ sở dữ liệu khoa học công khai mà bạn chọn, từ nguồn gốc của chúng, và để kiểm tra xem có phiên bản mới hơn của chúng hay không.

Đây là chương trình máy tính để bàn cho Windows, viết bằng Rust với [Tauri](https://tauri.app/). Phiên bản cho Linux đang được lên kế hoạch.

> [!IMPORTANT]
> **OfflineDNAAnalyzer không phải là thiết bị y tế và kết quả của nó không phải là chẩn đoán.** Các chip ADN dành cho người tiêu dùng có sai sót, nhất là với các biến thể hiếm. Bất cứ điều gì có thể quan trọng đối với sức khỏe của bạn đều phải được xác nhận bằng một xét nghiệm lâm sàng và trao đổi với bác sĩ hoặc chuyên viên tư vấn di truyền trước khi bạn hành động. Chương trình được cung cấp nguyên trạng, không kèm bất kỳ bảo đảm nào, và các tác giả không chịu trách nhiệm về những quyết định được đưa ra dựa trên kết quả của nó.

## Chương trình phân tích gì

Chương trình có mười phần phân tích.

| Phần phân tích | Trạng thái | Hiển thị gì | Nguồn chính |
|---|---|---|---|
| Sức khỏe | Có sẵn | Các biến thể liên quan đến bệnh tật, được sắp xếp theo mức độ đáng tin cậy của từng kết quả (Đáng tin cậy, Còn nghi ngờ, Không đáng tin cậy), cùng các dấu hiệu quen thuộc như APOE, yếu tố V Leiden, HFE, alpha-1 antitrypsin, lactase và nhóm máu ABO, và các biến thể thừa hưởng từ người Neanderthal có tác động đã được nghiên cứu lên sức khỏe (COVID-19 nặng, đái tháo đường típ 2, đau…). Báo cáo có thể in hoặc lưu thành PDF để mang đến bác sĩ. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, danh sách gen ACMG SF v3.3 |
| Thuốc | Có sẵn | Các biến thể của bạn có thể làm thay đổi phản ứng với thuốc như thế nào (hiệu quả, liều dùng và tác dụng phụ), theo mô tả của các hướng dẫn dược di truyền lâm sàng. | CPIC, DPWG, ClinPGx, ClinVar |
| Nguy cơ đa gen | Có sẵn | Các biến thể của bạn cộng lại ra sao đối với 32 bệnh và đặc điểm thường gặp, so với 2.504 người của 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Đặc điểm | Có sẵn | Màu mắt, tóc và da theo các mô hình HIrisPlex-S, và các đặc điểm phụ thuộc vào một vài gen (caffeine, rượu, vị đắng, ráy tai và những đặc điểm khác), kèm mức độ mạnh yếu của bằng chứng cho từng đặc điểm. | HIrisPlex-S, GWAS Catalog |
| Neanderthal và Denisovan | Có sẵn | Khoảng bao nhiêu ADN của bạn đến từ người Neanderthal và Denisovan, các đoạn cổ đại bạn mang và các biến thể cổ đại đã được nghiên cứu cùng tác động của chúng (những biến thể liên quan đến sức khỏe nằm trong phần Sức khỏe). | Kết quả Sprime, bộ gen Vindija và Denisova |
| Phần bổ sung | Có sẵn | Huyết thống gần (các đoạn đồng hợp tử liên tiếp), nhiễm sắc thể giới tính, quan hệ họ hàng với tệp của một người thân, phép nội suy bổ sung được gì, và điều gì thay đổi với bạn trong một bản phát hành ClinVar mới. | Các cơ sở dữ liệu của những phần phân tích khác, bản đồ di truyền HapMap |
| Nguồn gốc tổ tiên | Có sẵn | Bộ gen của bạn giống từng nhóm dân tộc hiện nay trên thế giới đến mức nào, và những dân tộc giống bạn nhất, hiển thị trên quả địa cầu. | 1000 Genomes, HGDP, SGDP |
| Các quần thể cổ đại | Có sẵn | Tỷ lệ của bạn so với những người săn bắt hái lượm miền tây, nông dân Anatolia và người chăn nuôi thảo nguyên, cùng các nhóm và con người cổ đại có ADN giống bạn nhất, với niên đại và nơi chốn trên quả địa cầu. Giống nhau không có nghĩa là hậu duệ của họ. | Allen Ancient DNA Resource (AADR) |
| Đặc điểm của bạn trong lịch sử | Có sẵn | Với các biến thể đã được nghiên cứu kỹ và có tác động nhìn thấy được (mắt, da, lactase, chế độ ăn, miễn dịch): bạn mang gì, mỗi alen đến từng vùng trên thế giới khi nào và cùng những dân tộc nào theo các bài báo, và nó phổ biến đến mức nào ở từng thời kỳ trong các bộ gen cổ đại. | AADR, 1000 Genomes, các nghiên cứu đã công bố |
| Nhóm đơn bội | Có sẵn | Dòng mẹ (ty thể) và dòng cha (nhiễm sắc thể Y), khi tệp có các dấu hiệu đó, cùng nơi mỗi nhánh chính xuất hiện trên quả địa cầu. | PhyloTree, YFull YTree, YBrowse |

Mọi phần phân tích trừ Nhóm đơn bội cũng có thể chạy với **phép nội suy**, tức là suy ra các vị trí mà chip của bạn không đọc được từ các bộ gen tham chiếu 1000 Genomes. Phép này là tùy chọn và chậm hơn, và mọi thứ được suy ra đều được đánh dấu như vậy và tính là không đáng tin cậy.

## Tệp của bạn

Chương trình mở được các tệp dữ liệu thô của 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA và LivingDNA, các tệp VCF và các bảng đơn giản bốn hoặc năm cột: ở dạng thuần văn bản, nén bằng gzip (`.gz`) hoặc nằm trong tệp `.zip`, đúng như bạn đã tải về. Nó nhận biết bộ gen tham chiếu của tệp (GRCh36, GRCh37 hoặc GRCh38) và, với các bảng chuyển đổi của UCSC, chuyển các vị trí sang GRCh37 khi một phần phân tích cần.

## Quyền riêng tư và kết nối internet

- Tệp ADN của bạn được đọc trên máy tính của bạn và không bao giờ được gửi đi đâu cả.
- Chương trình chỉ kết nối internet để tải các cơ sở dữ liệu bạn chọn và để kiểm tra xem chúng có phiên bản mới hay không. Bản thân cửa sổ của chương trình không có quyền truy cập mạng.
- Nếu bạn muốn, chương trình giữ lại tệp đang mở và kết quả của nó giữa các phiên làm việc, để bạn không phải phân tích lại. Chúng được lưu không mã hóa trong thư mục cài đặt của chương trình. Mở một tệp khác, đóng tệp này hoặc tắt tùy chọn sẽ xóa chúng.

## Cơ sở dữ liệu

Chương trình không kèm sẵn cơ sở dữ liệu nào. Ở trang **Cơ sở dữ liệu**, mỗi phần phân tích liệt kê các cơ sở dữ liệu công khai mà nó dùng; bạn tải từng cái, từ nguồn gốc của nó, chỉ khi bạn muốn phần phân tích đó, và chương trình xử lý chúng trên máy tính của bạn. Mỗi cơ sở dữ liệu có thể được lưu trong thư mục riêng, trên bất kỳ ổ đĩa nào.

Dung lượng chênh lệch rất nhiều. Các cơ sở dữ liệu mà hầu hết phần phân tích cần thì nhỏ, từ vài megabyte đến vài trăm. Nguy cơ đa gen và phép nội suy cần các bộ gen tham chiếu 1000 Genomes, khoảng 15 GB khi tải về và 3 GB sau khi xử lý. Các cơ sở dữ liệu tùy chọn lớn nhất (CADD, gnomAD và các bộ gen cổ đại) có dung lượng tải về từ 50 đến 85 GB mỗi cái, và nhỏ hơn nhiều sau khi xử lý.

Một số cơ sở dữ liệu chỉ cho phép dùng phi thương mại (CADD) hoặc cấm bán dữ liệu của chúng (ClinPGx, cả với các hướng dẫn DPWG mà nó công bố). Chương trình nói rõ điều đó trước mỗi lần tải. Giấy phép của từng cơ sở dữ liệu được liệt kê trong [NOTICE](NOTICE).

## Ngôn ngữ

Giao diện có 26 ngôn ngữ. Giao diện dùng ngôn ngữ của hệ thống và có thể đổi ở trang đầu tiên. Một số nội dung từ cơ sở dữ liệu được hiển thị bằng tiếng Anh.

## Biên dịch từ mã nguồn

Hiện chưa có trình cài đặt dựng sẵn. Để biên dịch chương trình trên Windows, bạn cần:

- Windows 11 (hệ thống duy nhất đã được thử nghiệm cho đến nay), vốn đã có sẵn Microsoft Edge WebView2 runtime;
- Microsoft C++ Build Tools (gói "Desktop development with C++");
- [Rust](https://rustup.rs/) thông qua rustup: kho mã nguồn cố định phiên bản (1.99.0) trong `rust-toolchain.toml`, và rustup cài đặt nó ở lần dùng đầu tiên;
- [Node.js](https://nodejs.org/) 22.12 trở lên.

Sau đó, từ thư mục gốc của kho mã nguồn, trong PowerShell:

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

Để tạo trình cài đặt (`src-tauri/tauri.conf.json` liệt kê các đích):

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Đóng góp và bảo mật

Lỗi, ý tưởng và thay đổi: xem [CONTRIBUTING.md](CONTRIBUTING.md). Đừng bao giờ đính kèm tệp ADN hay kết quả của bạn vào một issue: các issue là công khai. Các vấn đề bảo mật xin gửi riêng qua [SECURITY.md](SECURITY.md).

## Giấy phép

OfflineDNAAnalyzer là mã nguồn mở theo [PolyForm Noncommercial License 1.0.0](LICENSE): bạn có thể dùng, thay đổi và chia sẻ nó cho bất kỳ mục đích phi thương mại nào. Giấy phép của các thư viện, dữ liệu và cơ sở dữ liệu mà nó dùng được liệt kê trong [NOTICE](NOTICE), và văn bản giấy phép của các thư viện được tích hợp trong chương trình nằm trong [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), được các trình cài đặt kèm theo.
