# Chính sách quyền riêng tư
*Cập nhật lần cuối: ngày 22 tháng Mười Hai năm 2026*

## 1. Bên kiểm soát dữ liệu

Chương trình OfflineDNAAnalyzer (sau đây gọi là “Chương trình”) được phân phối bởi Javier Comyn Pérez, có địa chỉ tại Madrid (Tây Ban Nha) (sau đây gọi là “Chủ sở hữu”), với tên nhà phát triển là javimentallab. Chủ sở hữu là bên kiểm soát việc xử lý các dữ liệu cá nhân được nêu tại mục 5, và Người dùng có thể liên hệ với Chủ sở hữu qua jotacomyn@gmail.com.

## 2. Chủ sở hữu không xử lý dữ liệu cá nhân

Chương trình hoạt động trên máy tính của Người dùng. Chương trình không có tài khoản người dùng, quảng cáo, công cụ phân tích, đo từ xa hay hệ thống báo cáo lỗi. Tệp dữ liệu di truyền của Người dùng, các tệp của những người khác mà Người dùng mở và kết quả của các phân tích không được gửi đến Chủ sở hữu hay đến bất kỳ máy chủ nào, và Chủ sở hữu không có quyền truy cập vào chúng. Việc xử lý các dữ liệu đó do chính Người dùng thực hiện trên máy tính của mình.

## 3. Kết nối internet

Chương trình chỉ kết nối internet để:

- **Tải về các cơ sở dữ liệu** mà Người dùng lựa chọn, từ máy chủ của chủ sở hữu các cơ sở dữ liệu đó, được nêu trong thẻ thông tin của từng cơ sở dữ liệu. Trong số đó có máy chủ của National Center for Biotechnology Information (Hoa Kỳ), European Bioinformatics Institute (Vương quốc Anh), Google Cloud Storage, Đại học Washington, Đại học California tại Santa Cruz và Đại học Stanford.
- **Kiểm tra xem có phiên bản mới** của các cơ sở dữ liệu đó hay không, chỉ khi Người dùng yêu cầu. Chương trình không tự tìm kiếm hay tải về bất cứ thứ gì.

Trong các kết nối này, các máy chủ nhận được địa chỉ IP của Người dùng, yêu cầu tải tệp và thông tin nhận dạng “OfflineDNAAnalyzer” kèm số phiên bản của Chương trình. Các máy chủ đó không bao giờ nhận được dữ liệu di truyền hay kết quả. Các bên vận hành những máy chủ đó, một số đặt ngoài Liên minh châu Âu, xử lý các dữ liệu này theo điều khoản riêng của họ; Chủ sở hữu không truy cập vào các dữ liệu đó.

Cửa sổ của Chương trình chặn mọi kết nối khác. Các liên kết đến trang web bên ngoài chỉ được mở trong trình duyệt của Người dùng khi Người dùng nhấp vào chúng.

## 4. Dữ liệu được lưu trên máy tính của Người dùng

Chương trình lưu trong thư mục cài đặt của Người dùng: ngôn ngữ, thư mục chứa cơ sở dữ liệu, việc chấp nhận thông báo ban đầu và các tùy chọn đã chọn. Các cơ sở dữ liệu đã tải về được lưu trong thư mục do Người dùng chọn.

Nếu Người dùng bật tùy chọn “Giữ phân tích trên máy tính này”, Chương trình còn lưu vị trí của các tệp đã mở và kết quả của các phân tích, được mã hóa bằng mật khẩu do Người dùng chọn (Argon2id và XChaCha20-Poly1305), hoặc không mã hóa nếu Người dùng lựa chọn rõ ràng như vậy. Mật khẩu không được lưu ở bất cứ đâu và, nếu không có mật khẩu, phân tích đã lưu không thể khôi phục được. Phân tích đã lưu bị xóa khi mở một tệp khác, khi đóng tệp đang mở hoặc khi tắt tùy chọn. Khi tùy chọn bị tắt, kết quả chỉ được giữ trong bộ nhớ của máy tính khi Chương trình đang mở.

## 5. Liên lạc với Chủ sở hữu

Nếu Người dùng liên hệ với Chủ sở hữu qua thư điện tử hoặc thông qua một báo cáo sự cố (issue) trên GitHub, Chủ sở hữu sẽ xử lý các dữ liệu mà Người dùng cung cấp (tên hoặc bí danh, địa chỉ thư điện tử và nội dung tin nhắn).

Theo yêu cầu của Điều 13 của Quy định (EU) 2016/679 của Nghị viện châu Âu và Hội đồng ngày 27 tháng Tư năm 2016 về bảo vệ dữ liệu chung, xin nêu rõ như sau:

- **Mục đích:** giải đáp câu hỏi hoặc xử lý báo cáo sự cố.
- **Cơ sở pháp lý:** sự đồng ý của Người dùng khi liên hệ với Chủ sở hữu (Điều 6.1.a của Quy định chung về bảo vệ dữ liệu).
- **Thời hạn lưu trữ:** mức tối thiểu cần thiết để giải đáp câu hỏi; sau đó, dữ liệu bị xóa. Các báo cáo sự cố trên GitHub là công khai và chịu sự điều chỉnh của điều khoản của GitHub.
- **Bên nhận:** dữ liệu không được chuyển giao cho bên thứ ba, trừ khi có nghĩa vụ pháp lý.

Trong các liên lạc với Chủ sở hữu, Người dùng không được đưa vào dữ liệu di truyền hay dữ liệu sức khỏe, cũng như các dữ liệu cá nhân khác không cần thiết để giải đáp câu hỏi, chẳng hạn như địa chỉ nơi ở hoặc số giấy tờ tùy thân.

## 6. Quyền của Người dùng

Người dùng có thể thực hiện các quyền truy cập, chỉnh sửa, xóa, hạn chế xử lý, phản đối và di chuyển dữ liệu, theo các điều kiện quy định tại các Điều 15 đến 22 của Quy định chung về bảo vệ dữ liệu, bằng cách liên hệ với Chủ sở hữu qua jotacomyn@gmail.com. Ngoài ra, Người dùng có thể nộp khiếu nại lên Cơ quan Bảo vệ Dữ liệu Tây Ban Nha (Agencia Española de Protección de Datos) (www.aepd.es).

## 7. Liên hệ

Các câu hỏi liên quan đến chính sách này có thể được gửi đến Chủ sở hữu qua jotacomyn@gmail.com hoặc thông qua một báo cáo sự cố tại https://github.com/javimentallab/OfflineDNAAnalyzer/issues.

## 8. Ngôn ngữ

Văn bản này được soạn thảo bằng tiếng Tây Ban Nha. Các phiên bản bằng ngôn ngữ khác là bản dịch; trong trường hợp có sự khác biệt giữa phiên bản tiếng Tây Ban Nha và bản dịch, phiên bản tiếng Tây Ban Nha được ưu tiên áp dụng.
