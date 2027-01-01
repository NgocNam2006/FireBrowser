//! Trang mở đầu `about:home` thuần FireBrowser (Chủ đề Mùa Đông bo tròn).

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
    background: #0b1626;
    color: #eff6ff;
    font-family: "RabbitHole UI", system-ui, -apple-system, sans-serif;
  }
  .hero {
    text-align: center;
    padding: 40px 20px 22px 20px;
  }
  .hero svg {
    display: block;
    width: 108px;
    height: 108px;
    margin: 0 auto 14px auto;
  }
  .hero h1 {
    font-family: "RabbitHole Display", "RabbitHole UI", sans-serif;
    font-size: 34px;
    font-weight: 700;
    margin: 0 0 8px 0;
    letter-spacing: -0.4px;
    color: #ffffff;
  }
  .hero p {
    margin: 0 auto;
    max-width: 440px;
    font-size: 14.5px;
    line-height: 1.5;
    color: #9ec0df;
  }
  .badge {
    display: inline-block;
    background: #13253d;
    color: #7dd3fc;
    border: 1px solid #26476d;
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
    background: #13253d;
    border: 1px solid #294c73;
    border-radius: 999px;
    padding: 6px 8px 6px 20px;
    margin: 8px 0 22px 0;
  }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: #eff6ff;
    font-size: 15px;
    padding: 8px 4px;
  }
  .search-box button {
    border: none;
    border-radius: 999px;
    background: #0284c7;
    color: #ffffff;
    font-size: 14px;
    font-weight: 600;
    padding: 10px 20px;
  }
  .section-title {
    font-size: 12.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.7px;
    color: #7ea3c7;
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
    color: #eff6ff;
  }
  .shortcut-inner {
    background: #122338;
    border: 1px solid #233f60;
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
  .ic-brave { background: #f97316; }
  .ic-bing { background: #0ea5e9; }
  .ic-github { background: #334155; }
  .shortcut-label {
    display: block;
    font-size: 13px;
    font-weight: 500;
    color: #e2f0fd;
  }
  .shield-pill {
    text-align: center;
    background: #102a3d;
    border: 1px solid #21577a;
    color: #7dd3fc;
    border-radius: 999px;
    padding: 12px 18px;
    margin: 20px 0;
    font-size: 13.5px;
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
    background: #122338;
    border: 1px solid #233f60;
    border-radius: 20px;
    padding: 16px 18px;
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
    line-height: 1.48;
    color: #9ec0df;
  }
  a { color: #38bdf8; text-decoration: none; }
  .footer {
    margin-top: 28px;
    font-size: 12px;
    color: #7898b8;
    text-align: center;
    line-height: 1.6;
  }
  @media (prefers-color-scheme: light) {
    body { background: #f3f8fd; color: #0f2438; }
    .hero h1 { color: #0f2438; }
    .hero p { color: #4a6782; }
    .badge { background: #e0f2fe; color: #0369a1; border-color: #bae6fd; }
    .search-box { background: #ffffff; border-color: #bae6fd; }
    .search-box input { color: #0f2438; }
    .shortcut-inner, .card { background: #ffffff; border-color: #cfe3f5; }
    .shortcut-label, .card h3 { color: #0f2438; }
    .card p { color: #4a6782; }
    .shield-pill { background: #e0f2fe; border-color: #7dd3fc; color: #0369a1; }
    a { color: #0284c7; }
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
  <p>Giao diện mùa đông êm dịu, duyệt web nhanh bằng Rust và bảo vệ quyền riêng tư tối đa.</p>
  <span class="badge" id="build-version">FireBrowser v"#,
    include_str!(concat!(env!("OUT_DIR"), "/home-version.txt")),
    r#"</span>
</div>
<main>
  <form class="search-box" action="https://www.google.com/search" method="get">
    <input type="text" name="q" placeholder="Tìm kiếm hoặc nhập địa chỉ web..." autocomplete="off">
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

  <div class="section-title">Tính năng FireBrowser</div>
  <div class="cards">
    <div class="card-wrap">
      <div class="card">
        <h3>Nhân trình duyệt Rust</h3>
        <p>Tích hợp HTML5, CSS, Layout, JavaScript JIT, WebAssembly và đồ họa độc lập.</p>
      </div>
    </div>
    <div class="card-wrap">
      <div class="card">
        <h3>Riêng tư &amp; Cô lập</h3>
        <p>Tiến trình dựng trang tách biệt trên Android, chặn quảng cáo và trình theo dõi.</p>
      </div>
    </div>
  </div>

  <p class="footer">
    FireBrowser &middot; Giấy phép <a href="https://www.apache.org/licenses/LICENSE-2.0">Apache License 2.0</a><br>
    <a href="https://github.com/NgocNam2006/FireBrowser">NgocNam2006/FireBrowser</a>
  </p>
</main>
</body>
</html>
"#
);
