# FireBrowser (`com.firebrowser`)

**FireBrowser** là trình duyệt web mã nguồn mở dành cho Android với nhân trình duyệt độc lập viết bằng Rust, hỗ trợ cách ly tiến trình dựng trang trên Android và tích hợp sẵn các công cụ bảo vệ quyền riêng tư.

- **Package Name:** `com.firebrowser`
- **Giấy phép:** [Apache License 2.0](LICENSE)
- **Bản phát hành (APK đã ký sẵn):** [GitHub Releases](https://github.com/NgocNam2006/FireBrowser/releases)
- **Tài liệu bảo mật:** [SECURITY.md](SECURITY.md)

---

## Tính năng chính

- **Nhân trình duyệt độc lập (Rust):** Hỗ trợ HTML5, CSS, bộ bố cục (Layout), JavaScript Engine tích hợp JIT, WebAssembly, WebGL, SVG và phát đa phương tiện.
- **Kiến trúc đa tiến trình trên Android:** Các tiến trình dựng trang chạy ở chế độ cô lập (`isolatedProcess`) tách biệt với tiến trình giao diện chính.
- **Chặn quảng cáo & bảo vệ quyền riêng tư:** Tích hợp sẵn bộ lọc chặn quảng cáo, trình theo dõi và tùy chọn quản lý cookie.
- **Đa dạng công cụ tìm kiếm:** Hỗ trợ sẵn **Google**, **Brave Search**, **Bing**, **DuckDuckGo** và **Startpage**, kèm gợi ý thanh địa chỉ, dấu trang, lịch sử và quản lý tệp tải về.
- **Đóng gói chuẩn Android hiện đại:** Hỗ trợ căn chỉnh 16 KiB cho các thiết bị Android 15+, tự động build và ký APK trên GitHub Actions.

---

## Cài đặt

1. Truy cập trang [Releases](https://github.com/NgocNam2006/FireBrowser/releases).
2. Tải tệp `FireBrowser-*-arm64-v8a.apk` mới nhất (đã được ký sẵn) và kiểm tra mã băm với `SHA256SUMS.txt` nếu cần.
3. Cài đặt trực tiếp trên thiết bị Android (`arm64-v8a`, Android 8.0 / API 26 trở lên).

---

## Biên dịch & Phát triển

### Yêu cầu môi trường
- Rust toolchain (có target `aarch64-linux-android`)
- Android NDK (r27+), Android SDK (`build-tools`, `android.jar`) và JDK (`javac`)

### Build APK Android

```bash
export ANDROID_NDK_HOME="/đường/dẫn/tới/android-ndk"
export BUILD_TOOLS="/đường/dẫn/tới/build-tools/34.0.0"
export ANDROID_JAR="/đường/dẫn/tới/platforms/android-34/android.jar"
export KEYSTORE="/đường/dẫn/tới/release.keystore"
export KS_PASS="mật_khẩu_keystore"
export KEY_ALIAS="firebrowser"
export KEY_PASS="mật_khẩu_key"

bash app-android/build-apk.sh FireBrowser-arm64-v8a.apk
```

---

## Tự động hóa CI/CD & Bảo mật Secrets

Quy trình build và phát hành APK được gộp chung trong một workflow duy nhất tại [.github/workflows/android.yml](.github/workflows/android.yml). Toàn bộ thông tin nhạy cảm dùng để ký APK được lưu trữ an toàn trong **GitHub Actions Secrets** (không bao giờ lưu trong mã nguồn):

- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

---

## Tham khảo & Giấy phép

- Dự án này **được tham khảo** từ kho mã nguồn mở [i234dev/RabbitHoleBrowser](https://github.com/i234dev/RabbitHoleBrowser) (giấy phép Apache-2.0).
- Toàn bộ thông tin giấy phép và ghi nhận các thành phần bên thứ ba được lưu giữ đầy đủ tại [LICENSE](LICENSE), [NOTICE](NOTICE) và [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).

---

## Bản quyền & Miễn trừ trách nhiệm pháp lý

- **Bản quyền:** `Copyright © 2027 NgocNam2006 (FireBrowser)`. Phần mềm được phát hành theo giấy phép mã nguồn mở **Apache License 2.0** (chi tiết tại [LICENSE](LICENSE)).
- **Miễn trừ trách nhiệm pháp lý:** FireBrowser được cung cấp theo nguyên trạng (*"AS IS"*) mà không kèm bất kỳ bảo đảm rõ ràng hay ngụ ý nào. Tác giả không chịu trách nhiệm đối với mọi thiệt hại phát sinh từ việc sử dụng trình duyệt, nội dung trang web của bên thứ ba, hoặc các tiện ích mở rộng do người dùng tự cài đặt từ nguồn bên ngoài hay Cửa hàng Chrome.
- **Nhãn hiệu bên thứ ba:** Google, Brave, Bing, DuckDuckGo, Startpage, Chrome Web Store và GitHub là nhãn hiệu thuộc quyền sở hữu của các chủ sở hữu tương ứng; FireBrowser không có quan hệ đại diện hay liên kết chính thức với các tổ chức này.
