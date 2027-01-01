//! Trang mở đầu `about:home` thuần của FireBrowser.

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
    background: #121418;
    color: #f4f5f7;
    font-family: "RabbitHole UI", system-ui, -apple-system, sans-serif;
  }
  .hero {
    text-align: center;
    padding: 44px 20px 24px 20px;
  }
  .hero svg {
    display: block;
    width: 112px;
    height: 112px;
    margin: 0 auto 16px auto;
  }
  .hero h1 {
    font-family: "RabbitHole Display", "RabbitHole UI", sans-serif;
    font-size: 36px;
    font-weight: 700;
    margin: 0 0 8px 0;
    letter-spacing: -0.5px;
    color: #ffffff;
  }
  .hero p {
    margin: 0 auto;
    max-width: 440px;
    font-size: 15px;
    line-height: 1.5;
    color: #a4acb8;
  }
  .badge {
    display: inline-block;
    background: #1e2229;
    color: #ff8a50;
    border: 1px solid #352924;
    padding: 5px 14px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    margin-top: 16px;
  }
  main {
    max-width: 680px;
    margin: 0 auto;
    padding: 8px 18px 36px 18px;
  }
  .search-box {
    display: flex;
    background: #1c2026;
    border: 1px solid #2c323c;
    border-radius: 26px;
    padding: 6px 8px 6px 18px;
    margin: 8px 0 24px 0;
  }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: #f4f5f7;
    font-size: 15px;
    padding: 8px 4px;
  }
  .search-box button {
    border: none;
    border-radius: 20px;
    background: #f45c24;
    color: #ffffff;
    font-size: 14px;
    font-weight: 600;
    padding: 10px 18px;
  }
  .section-title {
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.6px;
    color: #8b94a3;
    margin: 22px 0 12px 4px;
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
    color: #eef1f5;
  }
  .shortcut-inner {
    background: #1a1e24;
    border: 1px solid #282e38;
    border-radius: 16px;
    padding: 14px 8px;
  }
  .shortcut-icon {
    display: inline-block;
    width: 42px;
    height: 42px;
    line-height: 42px;
    border-radius: 21px;
    font-size: 18px;
    font-weight: 700;
    margin-bottom: 8px;
    color: #ffffff;
  }
  .ic-google { background: #4285f4; }
  .ic-brave { background: #f45c24; }
  .ic-bing { background: #00897b; }
  .ic-github { background: #3b4252; }
  .shortcut-label {
    display: block;
    font-size: 13px;
    font-weight: 500;
    color: #e6eaf0;
  }
  .shield-pill {
    text-align: center;
    background: #17241e;
    border: 1px solid #244734;
    color: #6ee7a0;
    border-radius: 16px;
    padding: 12px 16px;
    margin: 20px 0;
    font-size: 14px;
    font-weight: 500;
  }
  .cards {
    display: flex;
    flex-wrap: wrap;
    margin: 0 -6px;
  }
  .card-wrap {
    width: 50%;
    padding: 6px;
  }
  .card {
    background: #1a1e24;
    border: 1px solid #282e38;
    border-radius: 16px;
    padding: 14px 16px;
    height: 100%;
  }
  .card h3 {
    margin: 0 0 6px 0;
    font-size: 15px;
    color: #ffffff;
  }
  .card p {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #9aa3b2;
  }
  a { color: #ff8a50; text-decoration: none; }
  .footer {
    margin-top: 28px;
    font-size: 12px;
    color: #7d8696;
    text-align: center;
    line-height: 1.6;
  }
  @media (max-width: 520px) {
    .shortcut { width: 50%; }
    .card-wrap { width: 100%; }
  }
</style>
</head>
<body>
<div class="hero">
  "#,
    include_str!("home-symbol.svg"),
    r#"
  <h1>FireBrowser</h1>
  <p>Nhanh gọn, độc lập bằng Rust, chặn quảng cáo và bảo vệ quyền riêng tư của bạn.</p>
  <span class="badge" id="build-version">v"#,
    include_str!(concat!(env!("OUT_DIR"), "/home-version.txt")),
    r#"</span>
</div>
<main>
  <form class="search-box" action="https://www.google.com/search" method="get">
    <input type="text" name="q" placeholder="Tìm kiếm với Google hoặc nhập địa chỉ..." autocomplete="off">
    <button type="submit">Tìm</button>
  </form>

  <div class="section-title">Lối tắt nhanh</div>
  <div class="shortcuts">
    <a class="shortcut" href="https://www.google.com/">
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
    <a class="shortcut" href="https://github.com/NgocNam2006/FireBrowser">
      <div class="shortcut-inner">
        <span class="shortcut-icon ic-github">GH</span>
        <span class="shortcut-label">GitHub</span>
      </div>
    </a>
  </div>

  <div class="shield-pill">Bạn đã được bảo vệ &middot; Chặn quảng cáo &amp; cô lập tiến trình đang bật</div>

  <div class="section-title">Điểm nổi bật</div>
  <div class="cards">
    <div class="card-wrap">
      <div class="card">
        <h3>Nhân trình duyệt Rust</h3>
        <p>Tích hợp bộ đọc HTML5, CSS, Layout, JavaScript JIT, WebAssembly và đồ họa độc lập.</p>
      </div>
    </div>
    <div class="card-wrap">
      <div class="card">
        <h3>Riêng tư &amp; An toàn</h3>
        <p>Tách biệt tiến trình dựng trang trên Android, chặn quảng cáo và trình theo dõi ngay từ lõi.</p>
      </div>
    </div>
  </div>

  <p class="footer">
    FireBrowser &middot; Mã nguồn mở <a href="https://www.apache.org/licenses/LICENSE-2.0">Apache License 2.0</a><br>
    <a href="https://github.com/NgocNam2006/FireBrowser">NgocNam2006/FireBrowser</a>
  </p>
</main>
</body>
</html>
"#
);
