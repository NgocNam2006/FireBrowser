# FireBrowser (`com.firebrowser`)

**FireBrowser** là trình duyệt web mã nguồn mở dành cho Android với nhân trình duyệt độc lập viết bằng Rust, giao diện **Neo-Tokyo Cyber** hiện đại (hỗ trợ Sáng/Tối), thuần Tiếng Việt và tích hợp sẵn các công cụ bảo vệ quyền riêng tư, dịch thuật, tiện ích mở rộng và cập nhật OTA ngay trong ứng dụng.

- **Trang giới thiệu & Tải về:** https://ngocnam2006.github.io/FireBrowser/
- **Package Name:** `com.firebrowser`
- **Giấy phép:** [Apache License 2.0](LICENSE)
- **Bản phát hành (APK đã ký sẵn):** [GitHub Releases](https://github.com/NgocNam2006/FireBrowser/releases)
- **Tài liệu bảo mật:** [SECURITY.md](SECURITY.md)

---

## Tính năng nổi bật

- **Nhân trình duyệt độc lập bằng Rust:** Hỗ trợ HTML5, CSS hiện đại, bộ bố cục (Layout), JavaScript Engine tích hợp JIT, WebAssembly, WebGL, SVG và phát đa phương tiện.
- **Giao diện Neo-Tokyo Cyber (Tối / Sáng):** Thiết kế bo tròn thân thiện, tối ưu cho thao tác một tay trên điện thoại, chuyển đổi nhanh **Theo hệ thống / Sáng / Tối** trong 1 chạm.
- **Thuần Tiếng Việt & Vùng Việt Nam (`vi-VN`):** Tự động thiết lập `Accept-Language: vi-VN` và `hl=vi&gl=vn` (Google và các trang web tự hiển thị tiếng Việt), hỗ trợ gõ Tiếng Việt Telex/VNI mượt mà ngay trên thanh tìm kiếm.
- **Dịch trang web tích hợp (Google Dịch):** Dịch nhanh trang web đang xem sang tiếng Việt trực tiếp từ menu chính.
- **Tiện ích mở rộng linh hoạt (`about:extensions`):**
  - Hỗ trợ duyệt và cài tiện ích từ **Cửa hàng Chrome (Chrome Web Store)** với chế độ tương thích Chrome Desktop.
  - Hỗ trợ **nhập trực tiếp tệp tiện ích từ thiết bị** (`.crx`, `.zip`, `.js`, `.user.js`) qua trình chọn tệp Android.
- **Cập nhật OTA qua GitHub ngay trong app (`about:update`):** Kiểm tra phiên bản mới bất đồng bộ trên nền, đọc ghi chú phát hành định dạng Markdown, tải và cài đặt APK trực tiếp bằng `PackageInstaller` của Android.
- **Chặn quảng cáo & Bảo vệ quyền riêng tư:** Tích hợp sẵn trình chặn quảng cáo/theo dõi, quản lý hộp thoại cookie tự động, cửa sổ ẩn danh bảo vệ màn hình (`FLAG_SECURE`) và kiến trúc đa tiến trình cách ly (`isolatedProcess`).
- **Đa dạng công cụ tìm kiếm:** Mặc định **Google**, dễ dàng chuyển đổi sang **Brave Search**, **Bing**, **DuckDuckGo** hoặc **Startpage** trong Cài đặt.
- **Tối ưu hiệu năng Android:** Bật sẵn tiled rendering, GPU compositing (OpenGL ES), cuộn mượt và căn chỉnh 16 KiB cho Android 15+.

---

## Cài đặt

1. Truy cập trang chủ **https://ngocnam2006.github.io/FireBrowser/** hoặc trang [GitHub Releases](https://github.com/NgocNam2006/FireBrowser/releases).
2. Tải tệp `FireBrowser-*-arm64-v8a.apk` mới nhất (đã được ký sẵn) và đối chiếu mã băm với `SHA256SUMS.txt` nếu cần.
3. Cài đặt trực tiếp trên thiết bị Android (`arm64-v8a`, Android 8.0 / API 26 trở lên).
4. Từ các phiên bản sau, bạn có thể cập nhật trực tiếp ngay trong ứng dụng tại **Menu → Cập nhật OTA (GitHub)**.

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
