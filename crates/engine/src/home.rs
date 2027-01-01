//! Trang mở đầu `about:home` thuần FireBrowser (Chủ đề Neo-Tokyo Cyber bo tròn).

pub const HOME_HTML: &str = concat!(
    r#"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>FireBrowser</title>
<style>
  * { box-sizing: border-box; }
  body {
    margin: 0;
    background: #0f0626;
    color: #f5f3ff;
    font-family: "RabbitHole UI", system-ui, -apple-system, sans-serif;
  }
  .hero {
    text-align: center;
    padding: 38px 20px 20px 20px;
  }
  .hero img {
    display: block;
    width: 108px;
    height: 108px;
    margin: 0 auto 14px auto;
    border-radius: 26px;
    border: 2px solid #ff2e97;
  }
  .hero h1 {
    font-family: "RabbitHole Display", "RabbitHole UI", sans-serif;
    font-size: 34px;
    font-weight: 700;
    margin: 0 0 8px 0;
    letter-spacing: -0.4px;
    color: #f5f3ff;
  }
  .hero p {
    margin: 0 auto;
    max-width: 440px;
    font-size: 14.5px;
    line-height: 1.5;
    color: #a78bfa;
  }
  .badge {
    display: inline-block;
    background: #200e4d;
    color: #00f5ff;
    border: 1px solid #ff2e97;
    padding: 5px 16px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    margin-top: 14px;
  }
  main {
    max-width: 680px;
    margin: 0 auto;
    padding: 6px 18px 36px 18px;
  }
  .search-box {
    display: flex;
    background: #180a3d;
    border: 1px solid #ff2e97;
    border-radius: 999px;
    padding: 6px 8px 6px 20px;
    margin: 8px 0 22px 0;
  }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: #f5f3ff;
    font-size: 15px;
    padding: 8px 4px;
  }
  .search-box button {
    border: none;
    border-radius: 999px;
    background: #ff2e97;
    color: #0a0318;
    font-size: 14px;
    font-weight: 700;
    padding: 10px 20px;
  }
  .section-title {
    font-size: 12.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: #00f5ff;
    margin: 20px 0 10px 6px;
  }
  .shortcuts {
    display: flex;
    flex-wrap: wrap;
    margin: 0 -6px;
  }
  .shortcut {
    display: block;
    width: 25%;
    padding: 6px;
    text-decoration: none;
    text-align: center;
    color: #f5f3ff;
  }
  .shortcut-inner {
    background: #200e4d;
    border: 1px solid #ff2e9794;
    border-radius: 22px;
    padding: 14px 8px;
  }
  .shortcut-icon {
    display: inline-block;
    width: 44px;
    height: 44px;
    line-height: 44px;
    border-radius: 22px;
    font-size: 18px;
    font-weight: 700;
    margin-bottom: 8px;
    color: #ffffff;
  }
  .ic-google { background: #2563eb; }
  .ic-brave { background: #ff2e97; }
  .ic-bing { background: #00b4d8; }
  .ic-ext { background: #7c3aed; }
  .shortcut-label {
    display: block;
    font-size: 13px;
    font-weight: 600;
    color: #f5f3ff;
  }
  .shield-pill {
    text-align: center;
    background: #180a3d;
    border: 1px solid #00ffa3;
    color: #00ffa3;
    border-radius: 999px;
    padding: 12px 18px;
    margin: 20px 0;
    font-size: 13.5px;
    font-weight: 600;
  }
  .quick-links {
    display: flex;
    flex-wrap: wrap;
    margin: 0 -6px;
  }
  .ql-wrap {
    width: 50%;
    padding: 6px;
  }
  .ql-card {
    display: block;
    background: #200e4d;
    border: 1px solid #00f5ff70;
    border-radius: 20px;
    padding: 14px 16px;
    text-decoration: none;
    color: #f5f3ff;
  }
  .ql-card b { display: block; font-size: 14.5px; color: #00f5ff; margin-bottom: 4px; }
  .ql-card span { font-size: 12.5px; color: #c4b5fd; }
  a { color: #00f5ff; text-decoration: none; }
  .footer {
    margin-top: 28px;
    font-size: 12px;
    color: #a78bfa;
    text-align: center;
    line-height: 1.6;
  }
  @media (prefers-color-scheme: light) {
    body { background: #f4ecff; color: #1b0b3b; }
    .hero h1 { color: #1b0b3b; }
    .hero p { color: #6d28d9; }
    .hero img { border-color: #d90368; }
    .badge { background: #fff2fa; color: #d90368; border-color: #ec4899; }
    .search-box { background: #fff2fa; border-color: #ec4899; }
    .search-box input { color: #1b0b3b; }
    .search-box button { background: #d90368; color: #ffffff; }
    .section-title { color: #0284c7; }
    .shortcut-inner, .ql-card { background: #fff2fa; border-color: #ec489994; color: #1b0b3b; }
    .shortcut-label { color: #1b0b3b; }
    .ql-card b { color: #d90368; }
    .ql-card span { color: #6d28d9; }
    .shield-pill { background: #dff4ff; border-color: #047857; color: #047857; }
    a { color: #0284c7; }
  }
  @media (max-width: 520px) {
    .shortcut { width: 50%; }
    .ql-wrap { width: 100%; }
  }
</style>
</head>
<body>
<div class="hero">
  "#,
    include_str!("home-symbol.svg"),
    r#"
  <h1>FireBrowser</h1>
  <p>Chủ đề Neo-Tokyo Cyber &middot; Duyệt web tốc độ cao bằng Rust, chặn quảng cáo và hỗ trợ tiện ích.</p>
  <span class="badge" id="build-version">FireBrowser v"#,
    include_str!(concat!(env!("OUT_DIR"), "/home-version.txt")),
    r#"</span>
</div>
<main>
  <form class="search-box" action="https://www.google.com/search" method="get">
    <input type="hidden" name="hl" value="vi">
    <input type="hidden" name="gl" value="vn">
    <input type="text" name="q" placeholder="Tìm kiếm với Google hoặc nhập địa chỉ web..." autocomplete="off">
    <button type="submit">Tìm</button>
  </form>

  <div class="section-title">Lối tắt nhanh</div>
  <div class="shortcuts">
    <a class="shortcut" href="https://www.google.com/?hl=vi&amp;gl=vn">
      <div class="shortcut-inner">
        <span class="shortcut-icon ic-google">G</span>
        <span class="shortcut-label">Google</span>
      </div>
    </a>
    <a class="shortcut" href="https://search.brave.com/">
      <div class="shortcut-inner">
        <span class="shortcut-icon ic-brave">B</span>
        <span class="shortcut-label">Brave</span>
      </div>
    </a>
    <a class="shortcut" href="https://www.bing.com/">
      <div class="shortcut-inner">
        <span class="shortcut-icon ic-bing">Bi</span>
        <span class="shortcut-label">Bing</span>
      </div>
    </a>
    <a class="shortcut" href="about:extensions">
      <div class="shortcut-inner">
        <span class="shortcut-icon ic-ext">+</span>
        <span class="shortcut-label">Tiện ích</span>
      </div>
    </a>
  </div>

  <div class="shield-pill">Bạn đã được bảo vệ &middot; Chặn quảng cáo &amp; cô lập tiến trình đang bật</div>

  <div class="section-title">Trung tâm nhanh</div>
  <div class="quick-links">
    <div class="ql-wrap">
      <a class="ql-card" href="about:update">
        <b>Cập nhật OTA (GitHub)</b>
        <span>Đọc nhật ký phát hành Markdown, tải và cài đặt trực tiếp trong app.</span>
      </a>
    </div>
    <div class="ql-wrap">
      <a class="ql-card" href="about:extensions">
        <b>Tiện ích mở rộng</b>
        <span>Cài từ Cửa hàng Chrome hoặc thêm tiện ích JS từ nguồn bên ngoài.</span>
      </a>
    </div>
  </div>

  <p class="footer">
    FireBrowser &middot; <a href="about:legal">Bản quyền &amp; Miễn trừ pháp lý</a> &middot; <a href="about:settings">Cài đặt</a><br>
    <a href="https://github.com/NgocNam2006/FireBrowser">NgocNam2006/FireBrowser</a>
  </p>
</main>
</body>
</html>
"#
);
