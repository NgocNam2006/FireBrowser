# FireBrowser (`com.firebrowser`)

**FireBrowser** là trình duyệt di động mã nguồn mở dành cho Android được viết **100% bằng Rust** (bao gồm cả core mạng, HTML/CSS/Layout, custom renderer và vòng đời Android `NativeActivity` — **0% Kotlin, 0% Java, 0% Gradle**).

- **Phiên bản hiện tại:** `v0.0.1-beta.1`
- **Package Name:** `com.firebrowser`
- **Giấy phép:** `Apache-2.0`

## Tính năng nổi bật (v0.0.1-beta.1)
- **100% Rust Core & Custom Renderer:**
  - `crates/fire-net`: HTTP/HTTPS thuần Rust (`ureq` + `rustls`), tích hợp sẵn **AdBlock** chặn quảng cáo/tracker, chuyển đổi User-Agent (Di động / Máy tính), tải file, và luồng **Google OAuth 2.0 PKCE**.
  - `crates/fire-dom`: HTML5 parser (`html5ever`), lọc phần tử quảng cáo trên DOM, **Chế độ đọc (Reader Mode)**, **Tìm trong trang**, và bộ xuất **PDF thuần Rust**.
  - `crates/fire-style`: CSS parser (`cssparser`) + Flexbox/Block Layout (`taffy`) + `DisplayList`.
  - `crates/fire-core`: Quản lý đa thẻ, thẻ ẩn danh, thẻ gần đây, lịch sử, dấu trang, tệp tải về, lối tắt, khóa trình duyệt (PIN), đầy đủ menu mở rộng và màn hình Cài đặt.
  - `crates/fire-render`: Custom renderer thuần Rust (`tiny-skia` + `fontdue`) với nút **AdBlock ở góc trên bên trái cạnh thanh URL/Tìm kiếm**, bộ chọn nhanh công cụ tìm kiếm (**Google**, **Brave**, **Bing**), bottom-sheet menu và màn hình Cài đặt.
  - `crates/fire-app`: Entry point Android `NativeActivity` (`android-activity` + `ndk` `NativeWindow`), biên dịch thành `libfire_browser.so`.

## Kiểm thử & Phát triển

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Bảo mật & GitHub Secrets

Các dữ liệu nhạy cảm phục vụ ký APK và đăng nhập Google được cấu hình qua **GitHub Actions Secrets** (tuyệt đối không commit vào mã nguồn):

- `ANDROID_KEYSTORE_BASE64`: File keystore ký APK đã mã hóa Base64
- `ANDROID_KEYSTORE_PASSWORD`: Mật khẩu keystore
- `ANDROID_KEY_ALIAS`: Alias của key
- `ANDROID_KEY_PASSWORD`: Mật khẩu của key
- `GOOGLE_OAUTH_CLIENT_ID`: OAuth 2.0 Client ID cho tính năng đăng nhập bằng Google
