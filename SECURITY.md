# Chính sách bảo mật & Báo cáo lỗ hổng

**FireBrowser** là trình duyệt mã nguồn mở đang trong giai đoạn phát triển. Khi kiểm thử hoặc tái hiện lỗi bảo mật, vui lòng sử dụng hồ sơ sạch và tránh dùng tài khoản hoặc dữ liệu cá nhân nhạy cảm.

## Cách liên hệ báo cáo lỗ hổng

Vui lòng mở mục [Security của kho lưu trữ FireBrowser](https://github.com/NgocNam2006/FireBrowser/security) và chọn **Report a vulnerability** để gửi báo cáo riêng tư tới người duy trì dự án.

Nếu nút báo cáo riêng tư chưa hiển thị, bạn có thể [tạo một issue mới](https://github.com/NgocNam2006/FireBrowser/issues/new) với tiêu đề **Yêu cầu kênh liên hệ bảo mật riêng tư** (không đính kèm chi tiết kỹ thuật khai thác trong issue công khai). Vui lòng chờ phản hồi để trao đổi qua kênh riêng tư, vì các issue công khai, pull request và nhật ký CI đều hiển thị với mọi người.

## Thông tin cần cung cấp khi báo cáo riêng tư

- Phiên bản FireBrowser đầy đủ hoặc mã commit, phiên bản Android và kiến trúc CPU (ví dụ `arm64-v8a`).
- Các bước tái hiện cụ thể, hành vi kỳ vọng và hành vi thực tế quan sát được.
- Mức độ ảnh hưởng dự kiến và mẫu dữ liệu kiểm thử tối giản (nếu có).
- Xác nhận xem lỗi có tái hiện được trên hồ sơ mới với cài đặt mặc định hay không.

Vui lòng loại bỏ mật khẩu, cookie, đường dẫn riêng tư, thông tin tài khoản và dữ liệu cá nhân trước khi gửi báo cáo hoặc nhật ký lỗi.

## Phạm vi ưu tiên xử lý

Các báo cáo áp dụng trên bản phát hành mới nhất hoặc nhánh `main` hiện tại sẽ được ưu tiên xem xét, đặc biệt gồm:
- Lỗi vượt rào cản cô lập tiến trình (`isolatedProcess` / sandbox).
- Rò rỉ dữ liệu giữa các trang web khác nguồn (cross-origin).
- Truy cập trái phép tệp cục bộ hoặc lỗi an toàn bộ nhớ.
- Lộ lọt thông tin nhạy cảm trong quy trình build/ký ứng dụng (keystore và secrets phải luôn nằm trong GitHub Secrets, tuyệt đối không đưa vào mã nguồn).

## Cập nhật & Công bố có trách nhiệm

Vui lòng phối hợp công bố lỗ hổng cùng người duy trì để người dùng có thời gian cập nhật lên bản vá mới nhất tại [GitHub Releases](https://github.com/NgocNam2006/FireBrowser/releases).
