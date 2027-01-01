//! Internal `about:` pages generated as HTML (rendered by our own engine
//! like any other page). Their buttons are `rabbithole://` links and
//! forms, handled by the UI (see `App::handle_internal_action`).


use crate::autocookies::{AutoCookies, ConsentMode, SiteRule};
use crate::bookmarks::Bookmarks;
use crate::history::History;
use crate::profile::Profile;
use crate::settings::{SearchEngine, Settings, ThemeChoice};

static DARK: super::chrome::Theme = super::chrome::Theme::new();

/// Generate internal pages in dark colours.
pub fn set_dark(dark: bool) {
    DARK.set(dark);
}

pub fn is_dark() -> bool {
    DARK.is_dark()
}


/// Phone-width layout shared by both themes: no fixed widths, stacked
/// rows and touch-sized (about 44 px) links and buttons.
const STYLE_MOBILE: &str = "@media (max-width:700px){
header{padding:14px 16px}
main{padding:12px}
h2{margin:18px 0 6px 0}
li{padding:10px 12px;overflow-wrap:anywhere}
li .u{display:block;margin:2px 0 0 0}
input[type=text],input[type=search]{width:100%!important;box-sizing:border-box;font-size:16px;padding:10px;margin:4px 0}
select{font-size:16px;padding:10px;max-width:100%}
button,input[type=submit]{font-size:16px;padding:11px 18px;margin:4px 0}
.actions{float:none;display:block;margin:0 0 6px 0}
.actions a{display:inline-block;padding:12px 14px 12px 0;margin:0;font-size:15px}
.toggle{display:inline-block;padding:12px 16px;margin:4px 8px 4px 0;font-size:14px;border-radius:20px}
li a{padding:6px 0}
td{display:block;width:auto;padding:8px 4px}
td.k{width:auto}
.card{padding:6px 10px}
.err{margin:24px auto}
.err .btn,.err .btn2{padding:14px 18px}
}";

const STYLE_LIGHT: &str = "<style>
body{font-family:\"RabbitHole UI\",sans-serif;margin:0;background:#f3f8fd;color:#0f2438}
header{background:#eaf3fb;color:#0f2438;padding:16px 24px;border-bottom:1px solid #c6dcee;display:flex;align-items:center}
header svg{width:36px;height:36px;margin-right:12px;flex:none;border-radius:10px}
header h1{margin:0;font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:22px;font-weight:bold;letter-spacing:-0.2px}
main{max-width:920px;margin:0 auto;padding:18px 20px 36px 20px}
h2{font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:14px;text-transform:uppercase;letter-spacing:0.6px;color:#0369a1;margin:24px 0 10px 6px;border-bottom:none;padding-bottom:0}
h3{font-size:14px;margin:18px 0 6px 0}
ul{list-style:none;padding:0;margin:0;border-radius:18px;overflow:hidden;border:1px solid #cde0f1}
li{padding:11px 14px;border-bottom:1px solid #dcebf7;background:#ffffff}
li:last-child{border-bottom:none}
a{color:#0284c7;text-decoration:none}
li .u{color:#4a6782;font-size:12px;margin-left:8px}
.muted{color:#4a6782}
.empty{padding:20px;text-align:center;color:#4a6782;background:#ffffff;border:1px dashed #93c5fd;border-radius:18px}
.bar{height:6px;background:#cde0f1;border-radius:999px;overflow:hidden;margin-top:4px}
.bar div{height:100%;background:#0284c7}
pre{background:#ffffff;border:1px solid #cde0f1;border-radius:16px;padding:14px;white-space:pre-wrap;overflow-wrap:anywhere;font-size:13px;color:#0f2438}
.actions{float:right}
.actions a{color:#c62828;font-size:12px;margin-left:10px}
.actions a.n{color:#0284c7}
table{border-collapse:collapse;width:100%}td{padding:10px 8px;border-bottom:1px solid #e2eff9;vertical-align:middle}
tr:last-child td{border-bottom:none}
td.k{width:40%;color:#0f2438;font-weight:500}
.card{background:#ffffff;border:1px solid #cde0f1;border-radius:20px;padding:8px 16px;margin-bottom:16px}
input[type=text],input[type=search],select,textarea{padding:8px 12px;border:1px solid #93c5fd;border-radius:14px;font-family:\"RabbitHole UI\",sans-serif;font-size:13.5px;background:#f8fbff;color:#0f2438}
input[type=text]{width:260px;max-width:100%}
button,input[type=submit]{padding:8px 16px;border:1px solid #0284c7;border-radius:999px;font-family:\"RabbitHole UI\",sans-serif;background:#0284c7;color:#ffffff;font-size:13px;font-weight:600}
.on{color:#0284c7;font-weight:bold}.off{color:#b91c1c;font-weight:bold}
.toggle{display:inline-block;padding:6px 14px;border:1px solid #93c5fd;border-radius:999px;font-size:12.5px;margin:4px 6px 4px 0;color:#0f2438;background:#edf6fd;font-weight:500}
.toggle.sel{background:#0284c7;color:#ffffff;border-color:#0284c7}
.err{max-width:640px;margin:60px auto;padding:0 24px}
.err .icon{font-size:48px;color:#4a6782}
.err h1{font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:24px;font-weight:normal;margin:12px 0}
.err .btn{display:inline-block;background:#0284c7;color:#ffffff;padding:10px 20px;border-radius:999px;margin-right:10px}
.err .btn2{display:inline-block;color:#0284c7;padding:8px 6px}
.err details,.err .details{margin-top:24px;color:#4a6782;font-size:13px}
.err code{background:#dcebf7;padding:2px 6px;border-radius:6px}
";

const STYLE_DARK: &str = ":root{color-scheme:dark}
body{font-family:\"RabbitHole UI\",sans-serif;margin:0;background:#0b1626;color:#eff6ff}
header{background:#101f33;color:#eff6ff;padding:16px 24px;border-bottom:1px solid #213854;display:flex;align-items:center}
header svg{width:36px;height:36px;margin-right:12px;flex:none;border-radius:10px}
header h1{margin:0;font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:22px;font-weight:bold;letter-spacing:-0.2px}
main{max-width:920px;margin:0 auto;padding:18px 20px 36px 20px}
h2{font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:14px;text-transform:uppercase;letter-spacing:0.6px;color:#7dd3fc;margin:24px 0 10px 6px;border-bottom:none;padding-bottom:0}
h3{font-size:14px;margin:18px 0 6px 0}
ul{list-style:none;padding:0;margin:0;border-radius:18px;overflow:hidden;border:1px solid #213854}
li{padding:11px 14px;border-bottom:1px solid #1d324c;background:#122338}
li:last-child{border-bottom:none}
a{color:#38bdf8;text-decoration:none}
li .u{color:#94aec9;font-size:12px;margin-left:8px}
.muted{color:#94aec9}
.empty{padding:20px;text-align:center;color:#94aec9;background:#122338;border:1px dashed #2e4c70;border-radius:18px}
.bar{height:6px;background:#213854;border-radius:999px;overflow:hidden;margin-top:4px}
.bar div{height:100%;background:#38bdf8}
pre{background:#122338;border:1px solid #213854;border-radius:16px;padding:14px;white-space:pre-wrap;overflow-wrap:anywhere;font-size:13px;color:#eff6ff}
.actions{float:right}
.actions a{color:#f87171;font-size:12px;margin-left:10px}
.actions a.n{color:#38bdf8}
table{border-collapse:collapse;width:100%}td{padding:10px 8px;border-bottom:1px solid #1d324c;vertical-align:middle}
tr:last-child td{border-bottom:none}
td.k{width:40%;color:#eff6ff;font-weight:500}
.card{background:#122338;border:1px solid #213854;border-radius:20px;padding:8px 16px;margin-bottom:16px}
input[type=text],input[type=search],select,textarea{padding:8px 12px;border:1px solid #355478;border-radius:14px;font-family:\"RabbitHole UI\",sans-serif;font-size:13.5px;background:#0b1626;color:#eff6ff}
input[type=text]{width:260px;max-width:100%}
button,input[type=submit]{padding:8px 16px;border:1px solid #38bdf8;border-radius:999px;font-family:\"RabbitHole UI\",sans-serif;background:#38bdf8;color:#0b1626;font-size:13px;font-weight:600}
.on{color:#38bdf8;font-weight:bold}.off{color:#f87171;font-weight:bold}
.toggle{display:inline-block;padding:6px 14px;border:1px solid #355478;border-radius:999px;font-size:12.5px;margin:4px 6px 4px 0;color:#eff6ff;background:#192e47;font-weight:500}
.toggle.sel{background:#38bdf8;color:#0b1626;border-color:#38bdf8}
.err{max-width:640px;margin:60px auto;padding:0 24px}
.err .icon{font-size:48px;color:#94aec9}
.err h1{font-family:\"RabbitHole Display\",\"RabbitHole UI\",sans-serif;font-size:24px;font-weight:normal;margin:12px 0}
.err .btn{display:inline-block;background:#38bdf8;color:#0b1626;padding:10px 20px;border-radius:999px;margin-right:10px}
.err .btn2{display:inline-block;color:#38bdf8;padding:8px 6px}
.err details,.err .details{margin-top:24px;color:#94aec9;font-size:13px}
.err code{background:#1c314a;padding:2px 6px;border-radius:6px}
";

/// The stylesheet for the current theme. The light one goes dark by itself
/// where the page is told so: content processes, which make error, text and
/// reader pages, only know the preference of their documents.
pub fn style() -> String {
    if is_dark() {
        format!("<style>{STYLE_DARK}{STYLE_MOBILE}</style>")
    } else {
        format!("{STYLE_LIGHT}@media (prefers-color-scheme:dark){{{STYLE_DARK}}}{STYLE_MOBILE}</style>")
    }
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The small brand symbol shown in the header of every internal page.
const BRAND_SYMBOL: &str = include_str!("brand-symbol-small.svg");

fn shell(title: &str, body: &str) -> String {
    // The mint symbol is for dark surfaces; the light theme uses the ink one.
    let symbol = if is_dark() { BRAND_SYMBOL.to_string() } else { BRAND_SYMBOL.replace("#70EDB0", "#142733") };
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title>{}</head><body><header>{}<h1>{}</h1></header><main>{body}</main></body></html>", escape(title), style(), symbol, escape(title))
}

/// Parse `a=1&b=2` (form encoding: `+` is a space).
pub fn parse_query(q: &str) -> Vec<(String, String)> {
    q.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            let dec = |s: &str| rabbithole_engine::net::url::percent_decode(&s.replace('+', " "));
            (dec(k), dec(v))
        })
        .collect()
}

pub fn query_value(q: Option<&str>, key: &str) -> Option<String> {
    parse_query(q?).into_iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

// ------------------------------------------------------------------ history

/// `about:history`: visits grouped by day, filtered by `query`.
pub fn history_page(history: &History, query: &str) -> String {
    let query = query.trim();
    let mut body = format!(
        "<form action=\"about:history\" method=\"get\"><input type=\"search\" name=\"q\" value=\"{}\" placeholder=\"Search history\" style=\"width:360px\"> <input type=\"submit\" value=\"Search\">{}</form>",
        escape(query),
        if query.is_empty() { String::new() } else { " &nbsp; <a href=\"about:history\">Show all</a>".to_string() }
    );
    let entries: Vec<_> = if query.is_empty() { history.recent(500) } else { history.search(query, 500) };
    if entries.is_empty() {
        let msg = if query.is_empty() { "No pages visited yet.".to_string() } else { format!("No history entries match “{}”.", escape(query)) };
        body.push_str(&format!("<div class=\"empty\" style=\"margin-top:16px\">{msg}</div>"));
        return shell("History", &body);
    }
    let mut current_day: Option<u64> = None;
    for e in entries {
        let day = e.timestamp / 86400;
        if current_day != Some(day) {
            if current_day.is_some() {
                body.push_str("</ul>");
            }
            body.push_str(&format!("<h2>{}<span class=\"actions\"><a href=\"rabbithole://history/delete-day?{day}\">delete this day</a></span></h2><ul>", day_label(day)));
            current_day = Some(day);
        }
        let title = if e.title.trim().is_empty() { e.url.as_str() } else { e.title.as_str() };
        body.push_str(&format!(
            "<li><span class=\"actions\"><a href=\"rabbithole://history/delete?{}\" title=\"Remove from history\">remove</a></span><span class=\"muted\">{}</span> &nbsp; <a href=\"{}\">{}</a><span class=\"u\">{}</span></li>",
            escape(&percent_encode(&e.url)),
            time_label(e.timestamp),
            escape(&e.url),
            escape(title),
            escape(&shorten(&e.url, 70))
        ));
    }
    body.push_str("</ul><p class=\"muted\"><a href=\"rabbithole://history/clear\">Clear all browsing history</a></p>");
    shell("History", &body)
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

// ---------------------------------------------------------------- bookmarks

/// `about:bookmarks`: the bookmark manager. `edit` names the bookmark
/// whose edit form is open.
pub fn bookmarks_page(bookmarks: &Bookmarks, edit: Option<&str>, bar_shown: bool, notice: Option<&str>) -> String {
    let mut body = String::new();
    if let Some(n) = notice {
        body.push_str(&format!("<div class=\"card\">{}</div>", escape(n)));
    }
    body.push_str(&format!(
        "<p class=\"muted\">{} bookmarks. {} <a class=\"toggle\" href=\"rabbithole://settings/set?key=show_bookmarks_bar&amp;value={}&amp;back=bookmarks\">{} bookmarks bar</a> <a class=\"toggle\" href=\"rabbithole://bookmark/export\">Export to HTML</a></p>",
        bookmarks.items.len(),
        if cfg!(target_os = "android") { "Tap the star in the address bar to bookmark a page." } else { "Ctrl+D bookmarks the current page." },
        if bar_shown { 0 } else { 1 },
        if bar_shown { "Hide" } else { "Show" }
    ));
    if bookmarks.items.is_empty() {
        body.push_str("<div class=\"empty\">No bookmarks yet. Bookmark a page with the star in the address bar (Ctrl+D on desktop).</div>");
    }
    let mut folders: Vec<&str> = vec![""];
    folders.extend(bookmarks.folders());
    for folder in folders {
        let items: Vec<_> = bookmarks.items.iter().filter(|b| b.folder == folder).collect();
        if items.is_empty() {
            continue;
        }
        if !folder.is_empty() {
            body.push_str(&format!("<h2>{}</h2>", escape(folder)));
        } else {
            body.push_str("<h2>Bookmarks</h2>");
        }
        body.push_str("<ul>");
        for b in items {
            let enc = escape(&percent_encode(&b.url));
            if edit == Some(b.url.as_str()) {
                body.push_str(&format!(
                    "<li><form action=\"rabbithole://bookmark/save\" method=\"get\"><input type=\"hidden\" name=\"url\" value=\"{}\">Title <input type=\"text\" name=\"title\" value=\"{}\"> Folder <input type=\"text\" name=\"folder\" value=\"{}\" style=\"width:140px\"> <input type=\"submit\" value=\"Save\"> <a href=\"about:bookmarks\">Cancel</a></form><span class=\"u\">{}</span></li>",
                    escape(&b.url),
                    escape(&b.title),
                    escape(&b.folder),
                    escape(&b.url)
                ));
                continue;
            }
            body.push_str(&format!(
                "<li><span class=\"actions\"><a class=\"n\" href=\"rabbithole://bookmark/up?{enc}\">▲</a><a class=\"n\" href=\"rabbithole://bookmark/down?{enc}\">▼</a><a class=\"n\" href=\"about:bookmarks?edit={enc}\">edit</a><a href=\"rabbithole://bookmark/remove?{enc}\">remove</a></span><a href=\"{0}\">{1}</a><span class=\"u\">{2}</span></li>",
                escape(&b.url),
                escape(b.label()),
                escape(&shorten(&b.url, 60))
            ));
        }
        body.push_str("</ul>");
    }
    // (A phone has no path to write here.)
    let file = if cfg!(target_os = "android") { "" } else { "<p class=\"muted\">Path of a bookmarks HTML file exported from any browser, or its text below:</p><input type=\"text\" name=\"path\" style=\"width:420px\" placeholder=\"/home/me/bookmarks.html\"><br>" };
    body.push_str(&format!(
        "<h2>Import</h2><form action=\"rabbithole://bookmark/import\" method=\"get\">{file}<textarea name=\"text\" rows=\"3\" placeholder=\"Paste addresses, one in each line, or the text of a bookmarks file\" style=\"width:420px;max-width:100%;box-sizing:border-box\"></textarea><br><input type=\"submit\" value=\"Import\"></form>",
    ));
    shell("Bookmarks", &body)
}

// ---------------------------------------------------------------- downloads

/// A download row for `about:downloads`.
pub struct DownloadRow {
    pub id: u64,
    pub url: String,
    pub filename: String,
    pub path: String,
    pub done: u64,
    pub total: Option<u64>,
    pub state: String,
    pub active: bool,
    pub paused: bool,
    /// Pause/resume possible (the server accepts byte ranges).
    pub resumable: bool,
    pub finished: bool,
    pub failed: bool,
    /// Bytes per second while active.
    pub speed: Option<u64>,
}

pub fn downloads_page(rows: &[DownloadRow], dir: &str, ask: bool) -> String {
    let mut body = format!(
        "<p class=\"muted\">Saving to <code>{}</code> <a class=\"toggle\" href=\"rabbithole://download/open-folder\">Open folder</a> {}{}</p>",
        escape(dir),
        // Android always saves to the public Downloads folder: no prompt.
        if cfg!(target_os = "android") { String::new() } else { format!("<a class=\"toggle\" href=\"rabbithole://settings/set?key=ask_download&amp;value={}&amp;back=downloads\">{}</a>", if ask { 0 } else { 1 }, if ask { "Ask where to save: on" } else { "Ask where to save: off" }) },
        if rows.iter().any(|r| !r.active && !r.paused) { " <a class=\"toggle\" href=\"rabbithole://download/clear\">Clear finished</a>" } else { "" }
    );
    if rows.is_empty() {
        body.push_str("<div class=\"empty\">No downloads yet.</div>");
        return shell("Downloads", &body);
    }
    body.push_str("<ul>");
    for r in rows.iter().rev() {
        let size = match r.total {
            Some(t) if t > 0 => format!("{} / {}", human_size(r.done), human_size(t)),
            _ => human_size(r.done),
        };
        let speed = r.speed.filter(|_| r.active && !r.paused).map(|s| format!(" — {}/s", human_size(s))).unwrap_or_default();
        let pct = match r.total {
            Some(t) if t > 0 => ((r.done as f64 / t as f64) * 100.0).clamp(0.0, 100.0),
            _ => {
                if r.finished {
                    100.0
                } else {
                    0.0
                }
            }
        };
        let mut actions = String::new();
        let id = r.id;
        if r.active && !r.paused && r.resumable {
            actions.push_str(&format!("<a class=\"n\" href=\"rabbithole://download/pause/{id}\">pause</a>"));
        }
        if r.paused {
            actions.push_str(&format!("<a class=\"n\" href=\"rabbithole://download/resume/{id}\">resume</a>"));
        }
        if r.active || r.paused {
            actions.push_str(&format!("<a href=\"rabbithole://download/cancel/{id}\">cancel</a>"));
        }
        if r.finished {
            actions.push_str(&format!("<a class=\"n\" href=\"rabbithole://download/open/{id}\">open</a><a class=\"n\" href=\"rabbithole://download/show/{id}\">show in folder</a>"));
        }
        if r.failed {
            actions.push_str(&format!("<a class=\"n\" href=\"rabbithole://download/retry/{id}\">retry</a>"));
        }
        if !r.active && !r.paused {
            actions.push_str(&format!("<a href=\"rabbithole://download/remove/{id}\">remove from list</a>"));
        }
        let bar = if r.finished { String::new() } else { format!("<div class=\"bar\"><div style=\"width:{pct:.0}%\"></div></div>") };
        body.push_str(&format!(
            "<li><span class=\"actions\">{actions}</span><b>{}</b><br><span class=\"u\">{}</span><br><span class=\"muted\">{} — {}{speed} — {}</span>{bar}</li>",
            escape(&r.filename),
            escape(&shorten(&r.url, 80)),
            escape(&r.state),
            size,
            escape(&r.path),
        ));
    }
    body.push_str("</ul>");
    shell("Downloads", &body)
}

// ----------------------------------------------------------------- settings

/// A site with stored data, for the settings page.
#[derive(Default)]
pub struct SiteData {
    pub host: String,
    pub cookies: usize,
    pub zoom: Option<f32>,
    /// None: put off so often that it does not ask in this session.
    pub network: Vec<(String, rabbithole_engine::net::local_network::AddressSpace, Option<bool>)>,
}

fn toggle_row(label: &str, help: &str, key: &str, on: bool) -> String {
    format!(
        "<tr><td class=\"k\">{label}<br><span class=\"muted\" style=\"font-size:12px\">{help}</span></td><td><span class=\"{}\">{}</span> <a class=\"toggle\" href=\"rabbithole://settings/set?key={key}&amp;value={}\">{}</a></td></tr>",
        if on { "on" } else { "off" },
        if on { "Đang bật" } else { "Đang tắt" },
        if on { 0 } else { 1 },
        if on { "Tắt" } else { "Bật" }
    )
}

fn text_row(label: &str, help: &str, key: &str, value: &str, width: u32) -> String {
    format!(
        "<tr><td class=\"k\">{label}<br><span class=\"muted\" style=\"font-size:12px\">{help}</span></td><td><form action=\"rabbithole://settings/set\" method=\"get\"><input type=\"hidden\" name=\"key\" value=\"{key}\"><input type=\"text\" name=\"value\" value=\"{}\" style=\"width:{width}px\"> <input type=\"submit\" value=\"Lưu\"></form></td></tr>",
        escape(value)
    )
}

fn select_row(label: &str, key: &str, options: &[(&str, &str)], current: &str) -> String {
    let opts: String = options.iter().map(|(v, l)| format!("<option value=\"{v}\"{}>{}</option>", if *v == current { " selected" } else { "" }, escape(l))).collect();
    format!(
        "<tr><td class=\"k\">{label}</td><td><form action=\"rabbithole://settings/set\" method=\"get\"><input type=\"hidden\" name=\"key\" value=\"{key}\"><select name=\"value\">{opts}</select> <input type=\"submit\" value=\"Lưu\"></form></td></tr>"
    )
}

/// What the settings page shows about the ad and tracker blocker.
#[derive(Debug, Clone, Default)]
pub struct AdblockSection {
    pub lists: Vec<rabbithole_engine::net::blocker::ListInfo>,
    /// Sites where blocking is off.
    pub sites: Vec<String>,
    pub updating: bool,
    pub private: bool,
}

fn adblock_section_html(a: &AdblockSection, blocking: bool) -> String {
    let mut out = String::from("<h2>Bộ lọc quảng cáo</h2><div class=\"card\"><table>");
    for l in &a.lists {
        let rules = match (blocking, l.rules) {
            (false, _) => String::new(),
            (true, Some(n)) => format!(" &middot; {n} quy tắc"),
            (true, None) => " &middot; đang tải quy tắc…".into(),
        };
        out.push_str(&format!(
            "<tr><td class=\"k\">{}</td><td>phiên bản {} &middot; {}{rules}</td></tr>",
            escape(l.name),
            escape(&l.version),
            escape(&l.source)
        ));
    }
    let button = if a.private {
        "<span class=\"muted\">Không khả dụng trong cửa sổ ẩn danh</span>".to_string()
    } else if a.updating {
        "<span class=\"muted\">Đang cập nhật…</span>".to_string()
    } else {
        "<a class=\"toggle\" href=\"rabbithole://adblock/update\">Cập nhật bộ lọc ngay</a>".to_string()
    };
    out.push_str(&format!("<tr><td class=\"k\">Cập nhật bộ lọc<br><span class=\"muted\" style=\"font-size:12px\">Tải EasyList và EasyPrivacy từ easylist.to</span></td><td>{button}</td></tr>"));
    out.push_str("</table></div>");
    out.push_str("<h2>Trang web được phép hiện quảng cáo</h2>");
    if a.sites.is_empty() {
        let hint = if blocking {
            "Chưa có trang nào. Mở menu chính và chọn mục chặn quảng cáo để thêm ngoại lệ."
        } else {
            "Chưa có trang nào."
        };
        out.push_str(&format!("<div class=\"empty\">{hint}</div>"));
    } else {
        out.push_str("<ul>");
        for site in &a.sites {
            out.push_str(&format!(
                "<li><span class=\"actions\"><a href=\"rabbithole://adblock/remove?{}\">xóa</a></span><b>{}</b></li>",
                escape(&percent_encode(site)),
                escape(site)
            ));
        }
        out.push_str("</ul>");
    }
    out
}

/// What the settings page shows about the overlays of pages.
#[derive(Debug, Clone, Default)]
pub struct OverlaySection {
    /// The sites the user chose, with the rules of each.
    pub sites: Vec<(String, Vec<String>)>,
    /// Rules there are for sites that are not chosen.
    pub idle: usize,
    pub private: bool,
}

fn overlay_section_html(o: &OverlaySection) -> String {
    let mut out = String::from("<h2>Chặn lớp phủ làm phiền</h2><p class=\"muted\">Tự động ẩn các hộp thoại che màn hình trên những trang bạn đã chọn.</p>");
    if o.sites.is_empty() {
        out.push_str("<div class=\"empty\">Chưa chọn trang nào.</div>");
    } else {
        out.push_str("<ul>");
        for (site, rules) in &o.sites {
            let rules = if rules.is_empty() { "chế độ tự động mặc định".to_string() } else { rules.join(" \u{b7} ") };
            out.push_str(&format!(
                "<li><span class=\"actions\"><a href=\"rabbithole://overlays/remove?{}\">xóa</a></span><b>{}</b><span class=\"u\">{}</span></li>",
                escape(&percent_encode(site)), escape(site), escape(&rules)
            ));
        }
        out.push_str("</ul>");
    }
    if o.idle > 0 { out.push_str(&format!("<p class=\"muted\">{} quy tắc đang chờ cho các trang chưa bật.</p>", o.idle)); }
    if !o.private && (o.idle > 0 || o.sites.iter().any(|s| !s.1.is_empty())) { out.push_str("<p><a class=\"toggle\" href=\"rabbithole://overlays/export\">Xuất quy tắc</a></p>"); }
    let file = if cfg!(target_os = "android") { "" } else { "<input type=\"text\" name=\"path\" placeholder=\"Đường dẫn tệp văn bản\" style=\"width:420px\"><br>" };
    out.push_str(&format!("<form action=\"rabbithole://overlays/import\" method=\"get\"><p class=\"muted\">Nhập quy tắc, mỗi dòng một quy tắc (<code>example.org##.selector</code>):</p>{file}<textarea name=\"rules\" rows=\"3\" placeholder=\"Dán quy tắc tại đây\" style=\"width:420px;max-width:100%;box-sizing:border-box\"></textarea><br><input type=\"submit\" value=\"Nhập\"></form>"));
    out
}

// This action can only open a native confirmation. It deliberately has no
// key or value accepted by the general settings form or external intents.
#[cfg(any(test, target_os = "android"))]
const ISOLATION_ACTION: &str = "rabbithole://security/site-isolation";

#[cfg(any(test, target_os = "android"))]
pub(super) fn isolation_prompt(source: Option<&rabbithole_engine::net::Url>, target: &rabbithole_engine::net::Url) -> bool {
    source.is_some_and(|s| s.scheme == "about" && s.opaque_path && !s.has_host && matches!(s.path.as_str(), "settings" | "preferences"))
        && rabbithole_engine::net::Url::parse_absolute(ISOLATION_ACTION).as_ref() == Some(target)
}

#[cfg(any(test, target_os = "android"))]
fn isolation_card(on: bool) -> String {
    let (state, label, action, help) = if on {
        ("on", "Đang bật", "Tắt", "Mỗi trang web và khung khác nguồn chạy trong tiến trình cô lập riêng biệt.")
    } else {
        ("off", "Đang tắt", "Bật", "Giảm mức bảo vệ. Nội dung web chạy chung tiến trình trình duyệt.")
    };
    format!(
        r#"<h2>Bảo mật &amp; Cô lập</h2><div class="card"><table><tr><td class="k">Cô lập trang web<br><span class="muted" style="font-size:12px">{help} Mở lại FireBrowser sau khi thay đổi cài đặt này.</span></td><td><span class="{state}">{label}</span> <a class="toggle" href="{ISOLATION_ACTION}">{action}</a></td></tr></table></div>"#
    )
}

/// `about:settings`
pub fn settings_page(s: &Settings, sites: &[SiteData], default_download_dir: &str, notice: Option<&str>, private: bool, adblock: &AdblockSection, overlays: &OverlaySection) -> String {
    let mut body = String::new();
    if let Some(n) = notice {
        body.push_str(&format!("<div class=\"card\">{}</div>", escape(n)));
    }
    if private {
        body.push_str("<div class=\"card\">Đây là cửa sổ ẩn danh: mọi thay đổi ở đây chỉ áp dụng cho cửa sổ này và sẽ tự xóa khi đóng.</div>");
    }

    // 1. Bảo mật & Cô lập
    #[cfg(target_os = "android")]
    if crate::lab::regular() && !private {
        body.push_str(&isolation_card(crate::lab::isolated()));
    }

    // 2. Tìm kiếm & Khởi động
    body.push_str("<h2>Tìm kiếm &amp; Khởi động</h2><div class=\"card\"><table>");
    let engines: Vec<(&str, &str)> = SearchEngine::ALL.iter().map(|e| (e.id(), e.name())).collect();
    body.push_str(&select_row("Công cụ tìm kiếm mặc định", "search_engine", &engines, s.search_engine.id()));
    body.push_str(&toggle_row("Khôi phục phiên trước", "Tự mở lại các thẻ đã mở trước đó", "restore_session", s.restore_session));
    body.push_str(&text_row("Trang chủ", "Mặc định là about:home của FireBrowser", "homepage", &s.homepage, 280));
    body.push_str("</table></div>");

    // 3. Giao diện & Hiển thị
    body.push_str("<h2>Giao diện &amp; Hiển thị</h2><div class=\"card\"><table>");
    let themes: String = ThemeChoice::ALL
        .iter()
        .map(|t| format!("<a class=\"toggle{}\" href=\"rabbithole://settings/set?key=theme&amp;value={}\">{}</a>", if *t == s.theme { " sel" } else { "" }, t.id(), ["Hệ thống", "Sáng", "Tối"][*t as usize]))
        .collect();
    body.push_str(&format!("<tr><td class=\"k\">Chủ đề màu<br><span class=\"muted\" style=\"font-size:12px\">Chủ đề mùa đông bo tròn đồng bộ giao diện và trang web</span></td><td>{themes}</td></tr>"));
    let zooms: Vec<(String, String)> = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200].iter().map(|z| (format!("{:.2}", *z as f32 / 100.0), format!("{z}%"))).collect();
    let zref: Vec<(&str, &str)> = zooms.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let cur = format!("{:.2}", s.default_zoom);
    let cur = zref.iter().map(|(v, _)| *v).find(|v| *v == cur).unwrap_or("1.00").to_string();
    body.push_str(&select_row("Mức thu phóng mặc định", "default_zoom", &zref, &cur));
    body.push_str(&toggle_row("Thanh dấu trang", "Hiển thị nhanh các trang đã đánh dấu", "show_bookmarks_bar", s.show_bookmarks_bar));
    body.push_str(&toggle_row("Cuộn mượt", "Tạo chuyển động cuộn trang êm ái", "smooth_scrolling", s.smooth_scrolling));
    body.push_str("</table></div>");

    // 4. Quyền riêng tư & Chặn quảng cáo
    body.push_str("<h2>Quyền riêng tư &amp; Chặn quảng cáo</h2><div class=\"card\"><table>");
    body.push_str(&toggle_row("Chặn quảng cáo &amp; trình theo dõi", "Tải lại trang đang mở để áp dụng thay đổi", "block_trackers", s.block_trackers));
    body.push_str(&toggle_row("Chặn cookie bên thứ ba", "Ngăn theo dõi chéo giữa các trang web", "block_third_party_cookies", s.block_third_party_cookies));
    body.push_str(&select_row("Hộp thoại cookie<br><span class=\"muted\" style=\"font-size:12px\">Tự động xử lý bảng hỏi cookie trên trang web</span>", "cookie_consent", &[("off", "Tắt (hỏi tôi)"), ("reject", "Tự động từ chối"), ("accept", "Tự động đồng ý")], s.cookie_consent.id()));
    body.push_str("<tr><td class=\"k\">Nhật ký hộp thoại cookie</td><td><a class=\"toggle\" href=\"about:autocookies\">Xem nhật ký &amp; quy tắc</a></td></tr>");
    body.push_str("<tr><td class=\"k\">Xóa dữ liệu duyệt web</td><td><a class=\"toggle\" href=\"rabbithole://data/clear-history\">Lịch sử</a><a class=\"toggle\" href=\"rabbithole://data/clear-cookies\">Cookie &amp; dữ liệu trang</a><a class=\"toggle\" href=\"rabbithole://data/clear-cache\">Bộ nhớ đệm</a></td></tr>");
    body.push_str("</table></div>");

    body.push_str(&adblock_section_html(adblock, s.block_trackers));
    body.push_str(&overlay_section_html(overlays));

    // 5. Nội dung web & Tệp tải về
    body.push_str("<h2>Nội dung web &amp; Tệp tải về</h2><div class=\"card\"><table>");
    body.push_str(&toggle_row("JavaScript", "Áp dụng khi tải hoặc tải lại trang", "javascript", s.javascript));
    body.push_str(&toggle_row("Hiển thị hình ảnh", "Tải hình ảnh trên trang web", "images", s.images));
    body.push_str(&text_row("Ngôn ngữ ưu tiên", "Gửi tới trang web qua Accept-Language", "accept_language", &s.accept_language, 240));
    if cfg!(target_os = "android") && private {
        body.push_str("<tr><td colspan=\"2\">Mỗi lượt tải trong cửa sổ ẩn danh cần xác nhận. Tệp lưu vào thư mục Downloads vẫn được giữ lại sau khi đóng.</td></tr>");
    } else {
        let dir_help = format!("Để trống: {}", escape(default_download_dir));
        body.push_str(&text_row("Thư mục tải về", &dir_help, "download_dir", &s.download_dir, 280));
        body.push_str(&toggle_row("Hỏi nơi lưu trước khi tải", "Chọn vị trí lưu cho từng tệp", "ask_download", s.ask_download));
    }
    body.push_str("</table></div>");

    // 6. Hiệu năng & Nâng cao
    body.push_str("<h2>Hiệu năng &amp; Nâng cao</h2><div class=\"card\"><table>");
    body.push_str(&toggle_row("Lớp phủ hiệu năng", "Hiển thị RAM, CPU và FPS trực tiếp trên trang", "performance_overlay", s.performance_overlay));
    body.push_str(&toggle_row("Kết xuất theo ô (thử nghiệm)", "Vẽ trang theo từng ô giúp cuộn mượt hơn", "tiled_rendering", s.tiled_rendering));
    if cfg!(target_os = "android") {
        body.push_str(&toggle_row("Tăng tốc đồ họa GPU (thử nghiệm)", "Dùng OpenGL ES thay cho CPU; tự chuyển về CPU nếu thiết bị không tương thích", "gpu_compositing", s.gpu_compositing));
    }
    body.push_str("<tr><td class=\"k\">Giới thiệu FireBrowser</td><td><a class=\"toggle\" href=\"about:version\">Xem phiên bản &amp; thông tin</a></td></tr>");
    body.push_str("</table></div>");

    body.push_str("<h2>Dữ liệu theo từng trang web</h2>");
    if sites.is_empty() {
        body.push_str("<div class=\"empty\">Chưa có trang web nào lưu cookie hoặc cài đặt riêng.</div>");
    } else {
        body.push_str("<ul>");
        for site in sites {
            let mut what = Vec::new();
            if site.cookies > 0 {
                what.push(format!("{} cookie", site.cookies));
            }
            if let Some(z) = site.zoom {
                what.push(format!("thu phóng {:.0}%", z * 100.0));
            }
            body.push_str(&format!(
                "<li><span class=\"actions\"><a href=\"rabbithole://data/clear-site?{}\">xóa</a></span><b>{}</b><span class=\"u\">{}</span>",
                escape(&percent_encode(&site.host)),
                escape(&site.host),
                escape(&what.join(", "))
            ));
            for (origin, space, allowed) in &site.network {
                use rabbithole_engine::net::local_network::AddressSpace;
                let label = match space {
                    AddressSpace::Local => "Mạng nội bộ",
                    AddressSpace::Loopback => "Thiết bị này",
                    AddressSpace::Public => continue,
                };
                let query = format!("origin={}&amp;feature={}", percent_encode(origin), space.feature());
                let (state, allow) = match allowed {
                    Some(true) => ("Đã cho phép", String::new()),
                    Some(false) => ("Đã chặn", String::new()),
                    None => ("Không hỏi lại cho đến khi khởi động lại", format!("<a class=\"toggle\" href=\"rabbithole://data/allow-network?{query}\">Cho phép</a> ")),
                };
                body.push_str(&format!(
                    "<div>{allow}<a class=\"toggle\" href=\"rabbithole://data/reset-network?{query}\">Đặt lại</a> {label} · {state} <span class=\"u\">{}</span></div>",
                    escape(origin)
                ));
            }
            body.push_str("</li>");
        }
        body.push_str("</ul>");
    }
    body.push_str("<p class=\"muted\">Cài đặt được lưu trong tệp <code>settings.txt</code> của hồ sơ FireBrowser.</p>");
    shell("Cài đặt", &body)
}

// ------------------------------------------------------------- autocookies

/// `about:autocookies`: the log of cookie dialogs handled automatically,
/// filtered by `query`, plus the global mode and per-site rules.
pub fn autocookies_page(a: &AutoCookies, mode: ConsentMode, query: &str, notice: Option<&str>, private: bool) -> String {
    let query = query.trim();
    let mut body = String::new();
    if let Some(n) = notice.filter(|n| !n.is_empty()) {
        body.push_str(&format!("<div class=\"card\">{}</div>", escape(n)));
    }
    if private {
        body.push_str("<div class=\"card\">Private window: dialogs handled here are not saved to the log.</div>");
    }
    // Global mode.
    body.push_str("<h2>Cookie dialogs</h2><div class=\"card\"><table><tr><td class=\"k\">When a site shows a cookie-consent dialog<br><span class=\"muted\" style=\"font-size:12px\">Only buttons inside the consent dialog are ever clicked</span></td><td>");
    for m in ConsentMode::ALL {
        if m == mode {
            body.push_str(&format!("<span class=\"toggle sel\">{}</span>", m.label()));
        } else {
            body.push_str(&format!("<a class=\"toggle\" href=\"rabbithole://autocookies/mode?value={}\">{}</a>", m.id(), m.label()));
        }
    }
    body.push_str("</td></tr></table></div>");

    // Log.
    let entries = a.search(query);
    body.push_str(&format!(
        "<h2>Handled dialogs<span class=\"actions\">{}</span></h2><form action=\"about:autocookies\" method=\"get\"><input type=\"search\" name=\"q\" value=\"{}\" placeholder=\"Search sites, buttons, actions\" style=\"width:360px\"> <input type=\"submit\" value=\"Search\">{}</form>",
        if a.log.is_empty() { String::new() } else { "<a href=\"rabbithole://autocookies/clear\">clear all</a>".to_string() },
        escape(query),
        if query.is_empty() { String::new() } else { " &nbsp; <a href=\"about:autocookies\">Show all</a>".to_string() }
    ));
    if entries.is_empty() {
        let msg = if !query.is_empty() {
            format!("No entries match “{}”.", escape(query))
        } else if mode == ConsentMode::Off {
            "Nothing handled yet. Choose Auto-reject or Auto-accept above.".to_string()
        } else {
            "Nothing handled yet.".to_string()
        };
        body.push_str(&format!("<div class=\"empty\" style=\"margin-top:12px\">{msg}</div>"));
    } else {
        let qs = if query.is_empty() { String::new() } else { format!("&amp;q={}", escape(&percent_encode(query))) };
        body.push_str("<div class=\"card\" style=\"margin-top:12px\"><table><tr class=\"muted\"><td>When</td><td>Site</td><td>Action</td><td>Button</td><td></td></tr>");
        for e in entries.iter().take(500) {
            let colour = match e.outcome {
                rabbithole_engine::consent::ConsentOutcome::Rejected => "on",
                rabbithole_engine::consent::ConsentOutcome::Accepted => "",
                _ => "off",
            };
            let vendor = if e.vendor.is_empty() { String::new() } else { format!("<br><span class=\"muted\" style=\"font-size:11px\">{}</span>", escape(&e.vendor)) };
            body.push_str(&format!(
                "<tr><td class=\"muted\" style=\"white-space:nowrap\">{} {}</td><td><b>{}</b>{vendor}</td><td class=\"{colour}\">{}</td><td>{}</td><td style=\"text-align:right\"><span class=\"actions\"><a href=\"rabbithole://autocookies/delete?{}{qs}\">delete</a></span></td></tr>",
                date_label(e.time),
                time_label(e.time),
                escape(&e.host),
                e.action_label(),
                if e.button.is_empty() { "—".to_string() } else { format!("“{}”", escape(&shorten(&e.button, 40))) },
                e.id,
            ));
        }
        body.push_str("</table></div>");
    }

    // Per-site rules.
    body.push_str("<h2>Per-site rules</h2><p class=\"muted\">A rule for a site also covers its subdomains and wins over the global setting.</p>");
    let hosts = a.hosts();
    if !hosts.is_empty() {
        body.push_str("<div class=\"card\"><table>");
        for h in hosts.iter().take(300) {
            let cur = a.sites.get(h).copied();
            let mut links = String::new();
            let opts: [(Option<SiteRule>, &str); 4] = [(None, "Default"), (Some(SiteRule::Reject), "Always reject"), (Some(SiteRule::Accept), "Always accept"), (Some(SiteRule::Never), "Never touch")];
            for (r, label) in opts {
                if r == cur {
                    links.push_str(&format!("<span class=\"toggle sel\">{label}</span>"));
                } else {
                    links.push_str(&format!("<a class=\"toggle\" href=\"rabbithole://autocookies/site?host={}&amp;rule={}\">{label}</a>", escape(&percent_encode(h)), r.map(|r| r.id()).unwrap_or("default")));
                }
            }
            body.push_str(&format!("<tr><td class=\"k\"><b>{}</b></td><td>{links}</td></tr>", escape(h)));
        }
        body.push_str("</table></div>");
    }
    body.push_str("<form action=\"rabbithole://autocookies/site\" method=\"get\" style=\"margin-top:10px\">Add a rule for <input type=\"text\" name=\"host\" placeholder=\"example.com\" style=\"width:220px\"> <select name=\"rule\"><option value=\"reject\">Always reject</option><option value=\"accept\">Always accept</option><option value=\"never\">Never touch</option></select> <input type=\"submit\" value=\"Add\"></form>");
    body.push_str("<p class=\"muted\">The log is stored in <code>autocookies.txt</code> and the rules in <code>autocookies-sites.txt</code> in the profile folder.</p>");
    shell("Cookie dialogs handled automatically", &body)
}

// ------------------------------------------------------------------- others

/// `about:text`: the readable text of a page.
pub fn text_page(url: &str, text: &str) -> String {
    shell(&format!("Text of {url}"), &format!("<pre>{}</pre>", escape(text)))
}

/// The words of the crash bar, without the browser's name; other kinds of
/// report (tab, session) keep their own.
fn headline(kind: &str, text: &str) -> String {
    match kind {
        "panic" | "native" | "exit" | "unexpected" => super::crash::report_words(kind, text)[0].trim_start_matches("FireBrowser ").to_string(),
        _ => kind.to_string(),
    }
}

/// `about:crashes`: saved crash reports (name, kind, text), newest first.
/// The actions are `rabbithole://crash/...` links, handled by the UI only
/// for internal pages.
pub fn crashes_page(reports: &[(String, &'static str, String)], private: bool) -> String {
    let mut body = String::from("<p class=\"muted\"><a class=\"toggle\" href=\"rabbithole://crash/copy-session\">Copy current session log</a>");
    if !reports.is_empty() {
        body.push_str("<a class=\"toggle\" href=\"rabbithole://crash/delete-all\">Delete all</a>");
    }
    body.push_str("</p>");
    if reports.is_empty() {
        let note = if private { "No crash reports (private window)." } else { "No crash reports." };
        body.push_str(&format!("<div class=\"empty\" style=\"margin-top:16px\">{note}</div>"));
        return shell("Crash reports", &body);
    }
    let (notes, real): (Vec<_>, Vec<_>) = reports.iter().partition(|(_, kind, _)| *kind == "note");
    if real.is_empty() {
        body.push_str("<div class=\"empty\" style=\"margin-top:16px\">No crash reports.</div>");
    }
    for (name, kind, text) in real {
        body.push_str(&format!(
            "<h2>{} <span class=\"muted\">{}</span><span class=\"actions\"><a href=\"rabbithole://crash/copy?name={}\">Copy</a></span></h2><pre style=\"white-space:pre-wrap\">{}</pre>",
            escape(name),
            escape(&headline(kind, text)),
            escape(&percent_encode(name)),
            escape(text)
        ));
    }
    if !notes.is_empty() {
        body.push_str("<h2>Background exits <span class=\"muted\">(not crashes)</span></h2>");
        for (name, _, text) in notes {
            body.push_str(&format!(
                "<p class=\"muted\">{} <a href=\"rabbithole://crash/copy?name={}\">Copy</a></p><pre class=\"muted\" style=\"white-space:pre-wrap;font-size:0.8em\">{}</pre>",
                escape(name),
                escape(&percent_encode(name)),
                escape(text)
            ));
        }
    }
    shell("Crash reports", &body)
}

/// `about:media`: decoder and video pipeline statistics (play a video in
/// another tab, then reload this page).
pub fn media_page(text: &str) -> String {
    let body = format!(
        "<p class=\"muted\">Decoders and the last ten-second summary of the video path. Reload after a video has played for ten seconds.</p><pre style=\"white-space:pre-wrap\">{}</pre><p><a class=\"toggle\" href=\"about:media\">Reload</a></p>",
        escape(text)
    );
    shell("Media", &body)
}

/// `about:version`
pub fn version_page(font_faces: usize, profile: &Profile, cookies: usize) -> String {
    let body = format!(
        r#"<div class="card"><table>
<tr><td class="k">FireBrowser</td><td>{}</td></tr>
<tr><td class="k">Nhân trình duyệt</td><td>FireBrowser Rust Engine {}</td></tr>
<tr><td class="k">Nền tảng</td><td>{} {}</td></tr>
<tr><td class="k">Tiến trình dựng trang</td><td>{}</td></tr>
<tr><td class="k">Phông chữ</td><td>{}</td></tr>
<tr><td class="k">Cookies</td><td>{}</td></tr>
<tr><td class="k">Hồ sơ</td><td>{}</td></tr>
<tr><td class="k">Giấy phép</td><td><a href="https://www.apache.org/licenses/LICENSE-2.0">Apache License 2.0</a></td></tr>
</table></div>
<p class="muted">Trình duyệt web độc lập viết bằng Rust với nhân HTML5, CSS, Layout, đồ họa và JavaScript riêng.</p>
<p><a class="toggle" href="https://github.com/NgocNam2006/FireBrowser">Kho mã nguồn FireBrowser trên GitHub</a></p>
<h2>Trang nội bộ</h2>
<ul>
<li><a href="about:settings">about:settings (Cài đặt)</a></li>
<li><a href="about:history">about:history (Lịch sử)</a></li>
<li><a href="about:bookmarks">about:bookmarks (Dấu trang)</a></li>
<li><a href="about:downloads">about:downloads (Tệp đã tải về)</a></li>
<li><a href="about:crashes">about:crashes (Báo cáo lỗi)</a></li>
<li><a href="about:media">about:media (Đa phương tiện)</a></li>
<li><a href="about:home">about:home (Trang chủ)</a></li>
</ul>"#,
        escape(&crate::gui::crash::version_label()),
        rabbithole_engine::VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
        escape(&super::ipc::mode_description()),
        font_faces,
        cookies,
        escape(&profile.dir.display().to_string())
    );
    shell("Giới thiệu FireBrowser", &body)
}

pub fn blank_page() -> String {
    "<!doctype html><html><head><title></title></head><body></body></html>".to_string()
}

// -------------------------------------------------------------- error pages

/// What went wrong with a navigation, for a friendly error page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Dns,
    Tls,
    Offline,
    Refused,
    /// The connection was cut, before or during the answer.
    Dropped,
    Timeout,
    Blocked,
    Http(u16),
    BadAddress,
    Unsupported,
    /// The tab's content thread died (a browser bug, not the site's).
    Crashed,
    Other,
}

/// Classify a fetch error message (from `FetchError`'s Display and the
/// OS / TLS messages it wraps).
pub fn classify_error(error: &str) -> ErrorKind {
    let e = error.to_ascii_lowercase();
    if e.starts_with("blocked ad/tracker") {
        ErrorKind::Blocked
    } else if e.starts_with("tab crashed") {
        ErrorKind::Crashed
    } else if let Some(code) = e.strip_prefix("http error ").and_then(|c| c.trim().parse().ok()) {
        ErrorKind::Http(code)
    } else if ["connection closed", "connection reset", "connection was forcibly closed", "connection aborted", "broken pipe", "os error 104", "os error 54", "os error 10054", "os error 10053"].iter().any(|cut| e.contains(cut)) {
        // Also during the TLS handshake: a cut says nothing of the certificate.
        ErrorKind::Dropped
    } else if e.contains("handshake") && (e.contains("timed out") || e.contains("os error 10060")) {
        ErrorKind::Timeout
    } else if e.contains("certificate") || e.contains("tls") || e.contains("handshake") || e.contains("alert") || e.contains("ssl") {
        ErrorKind::Tls
    } else if e.contains("network is unreachable") || e.contains("unreachable network") || e.contains("os error 10051") || e.contains("os error 101") || e.contains("temporary failure in name resolution") || e.contains("no route to host") {
        ErrorKind::Offline
    } else if e.contains("failed to lookup") || e.contains("name or service not known") || e.contains("no such host") || e.contains("no addresses for") || e.contains("nodename nor servname") || e.contains("os error 11001") {
        ErrorKind::Dns
    } else if e.contains("refused") {
        ErrorKind::Refused
    } else if e.contains("timed out") || e.contains("timeout") {
        ErrorKind::Timeout
    } else if e.contains("unsupported url scheme") {
        ErrorKind::Unsupported
    } else if e.contains("could not be understood") {
        ErrorKind::BadAddress
    } else {
        ErrorKind::Other
    }
}

fn host_of(url: &str) -> String {
    rabbithole_engine::net::Url::parse(url).map(|u| u.host).filter(|h| !h.is_empty()).unwrap_or_else(|| url.to_string())
}

/// Error page shown when a navigation fails, with a retry button.
pub fn error_page(url: &str, error: &str) -> String {
    let kind = classify_error(error);
    let host = escape(&host_of(url));
    let (icon, title, text, tips): (&str, String, String, &[&str]) = match kind {
        ErrorKind::Dns => ("?", "This site can’t be found".into(), format!("The server address of <b>{host}</b> could not be found."), &["Check the address for typing errors.", "Check your network connection.", "If it is a new domain, it may not be published yet."]),
        ErrorKind::Tls => (
            "⚠",
            "Your connection is not private".into(),
            format!("FireBrowser không thể thiết lập kết nối bảo mật tới <b>{host}</b>: chứng chỉ hoặc cấu hình TLS bị từ chối. Trang chưa được tải để bảo vệ bạn."),
            &["Check that your computer’s date and time are correct.", "The site may use an expired, self-signed or misconfigured certificate."],
        ),
        ErrorKind::Offline => ("⌁", "Không có kết nối mạng".into(), "Không thể kết nối internet. FireBrowser sẽ tải trang ngay khi bạn thử lại với kết nối ổn định.".into(), &["Kiểm tra Wi‑Fi hoặc dữ liệu di động.", "Kiểm tra cài đặt proxy hoặc VPN."]),
        ErrorKind::Refused => ("✕", "This site can’t be reached".into(), format!("<b>{host}</b> refused to connect."), &["The server may be down or not accepting connections on this port."]),
        ErrorKind::Dropped => ("✕", "The connection was interrupted".into(), format!("The connection to <b>{host}</b> was cut before the page arrived."), &["Check your network connection and try again.", "Check proxy, firewall or VPN settings."]),
        ErrorKind::Timeout => ("◷", "This site took too long to respond".into(), format!("<b>{host}</b> did not answer in time."), &["The server may be overloaded; try again in a moment.", "Check your network connection."]),
        ErrorKind::Blocked => ("⛔", "Đã chặn bởi trình chặn quảng cáo".into(), format!("<b>{host}</b> nằm trong danh sách tên miền quảng cáo/theo dõi nên FireBrowser đã chặn kết nối."), &["Bạn có thể tắt tính năng chặn quảng cáo trong Cài đặt."]),
        ErrorKind::Http(code) if code >= 500 => ("!", format!("Server error ({code})"), format!("<b>{host}</b> had a problem answering this request."), &["This is a problem with the site, not with your connection. Try again later."]),
        ErrorKind::Http(404) => ("?", "Page not found (404)".into(), format!("<b>{host}</b> has no page at this address."), &["Check the address, or go to the site’s home page."]),
        ErrorKind::Http(code) => ("!", format!("HTTP error {code}"), format!("<b>{host}</b> answered with status {code}."), &[]),
        ErrorKind::BadAddress => ("?", "Invalid address".into(), "The address could not be understood.".into(), &[]),
        ErrorKind::Unsupported => ("?", "Không thể mở loại địa chỉ này".into(), "FireBrowser không hỗ trợ giao thức URL này.".into(), &[]),
        ErrorKind::Crashed => ("!", "Thẻ này đã gặp sự cố".into(), format!("FireBrowser gặp lỗi nội bộ khi hiển thị <b>{host}</b> và đã dừng thẻ này; các thẻ khác không bị ảnh hưởng."), &["Tải lại trang để thử lại.", "Nếu lỗi tiếp diễn, thông tin bên dưới sẽ giúp báo cáo lỗi."]),
        ErrorKind::Other => ("!", "This page could not be loaded".into(), format!("Something went wrong while loading <b>{host}</b>."), &[]),
    };
    let tips: String = if tips.is_empty() { String::new() } else { format!("<ul style=\"list-style:disc;padding-left:20px\">{}</ul>", tips.iter().map(|t| format!("<li style=\"background:none;border:none;padding:2px\">{t}</li>")).collect::<String>()) };
    let extra = if kind == ErrorKind::Blocked { "<a class=\"btn2\" href=\"about:settings\">Settings</a>" } else { "" };
    let home = if kind == ErrorKind::Http(404) {
        rabbithole_engine::net::Url::parse(url).filter(|u| u.is_http()).map(|u| format!("<a class=\"btn2\" href=\"{}://{}/\">Site home</a>", escape(&u.scheme), escape(&u.host))).unwrap_or_default()
    } else {
        String::new()
    };
    let retry = if kind == ErrorKind::Crashed { "Reload" } else { "Retry" };
    let body = format!(
        "<div class=\"err\"><div class=\"icon\">{icon}</div><h1>{}</h1><p>{text}</p>{tips}<p style=\"margin-top:22px\"><a class=\"btn\" href=\"{}\">{retry}</a>{home}{extra}<a class=\"btn2\" href=\"about:home\">Home</a></p><div class=\"details\">URL: <code>{}</code><br>Error: <code>{}</code></div></div>",
        escape(&title),
        escape(url),
        escape(url),
        escape(error)
    );
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title>{}</head><body>{body}</body></html>", escape(&title), style())
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// Civil date (UTC) for a day number since the epoch.
fn day_label(day: u64) -> String {
    let z = day as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let today = crate::profile::now_secs() / 86400;
    if day == today {
        "Today".into()
    } else if day + 1 == today {
        "Yesterday".into()
    } else {
        format!("{y:04}-{m:02}-{d:02}")
    }
}

/// `YYYY-MM-DD` (or Today / Yesterday) for a timestamp.
fn date_label(ts: u64) -> String {
    day_label(ts / 86400)
}

fn time_label(ts: u64) -> String {
    let s = ts % 86400;
    format!("{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crashes_page_lists_reports_with_actions() {
        let none = crashes_page(&[], false);
        assert!(none.contains("No crash reports") && none.contains("rabbithole://crash/copy-session") && !none.contains("delete-all"));
        let page = crashes_page(&[("crash-1796652189-native.txt".into(), "native", "kind: signal <b>".into())], false);
        assert!(page.contains("rabbithole://crash/copy?name=crash-1796652189-native.txt"));
        assert!(page.contains("kind: signal &lt;b&gt;") && page.contains("white-space:pre-wrap"));
        assert!(page.contains("rabbithole://crash/delete-all"));
        let killed = crashes_page(&[("crash-20261207-140309-unexpected.txt".into(), "unexpected", String::new())], false);
        assert!(killed.contains(">closed unexpectedly</span>"), "{killed}");
        assert!(page.contains(">crashed</span>"), "{page}");
        let mixed = crashes_page(&[("crash-20261207-140309-note.txt".into(), "note", "bg <i>".into()), ("crash-20261207-140309-exit.txt".into(), "exit", "real".into())], false);
        let (real, quiet) = mixed.split_once("Background exits").unwrap();
        assert!(real.contains("real") && !real.contains("bg") && quiet.contains("(not crashes)") && quiet.contains("bg &lt;i&gt;"));
        assert!(quiet.contains("rabbithole://crash/copy?name=crash-20261207-140309-note.txt"));
    }

    #[test]
    fn pages_contain_links() {
        let mut h = History::default();
        h.add("https://example.com/", "Example <b>");
        h.add("https://rust-lang.org/", "Rust");
        let page = history_page(&h, "");
        assert!(page.contains("href=\"https://example.com/\""));
        assert!(page.contains("Example &lt;b&gt;"));
        assert!(page.contains("rabbithole://history/clear"));
        assert!(page.contains("rabbithole://history/delete?https%3A%2F%2Fexample.com%2F"));
        let page = history_page(&h, "rust");
        assert!(page.contains("rust-lang.org") && !page.contains("href=\"https://example.com/\""));
        assert!(history_page(&h, "zzz").contains("No history entries match"));
        let mut b = Bookmarks::default();
        b.toggle("https://rust-lang.org/", "Rust");
        let page = bookmarks_page(&b, None, false, None);
        assert!(page.contains("href=\"https://rust-lang.org/\""));
        assert!(page.contains("rabbithole://bookmark/remove?https%3A%2F%2Frust-lang.org%2F"));
        assert!(bookmarks_page(&b, Some("https://rust-lang.org/"), true, None).contains("rabbithole://bookmark/save"));
        let rows = vec![DownloadRow {
            id: 3,
            url: "https://x/f.zip".into(),
            filename: "f.zip".into(),
            path: "/tmp/f.zip".into(),
            done: 512,
            total: Some(1024),
            state: "Downloading".into(),
            active: true,
            paused: false,
            resumable: true,
            finished: false,
            failed: false,
            speed: Some(2048),
        }];
        let page = downloads_page(&rows, "/tmp", false);
        assert!(page.contains("rabbithole://download/cancel/3"));
        assert!(page.contains("rabbithole://download/pause/3"));
        assert!(page.contains("width:50%"));
        assert!(page.contains("2.0 KB/s"));
        assert!(history_page(&History::default(), "").contains("No pages visited"));
        assert_eq!(human_size(2048), "2.0 KB");
        assert_eq!(human_size(100), "100 B");
    }

    #[test]
    fn crash_page_offers_reload() {
        let page = error_page("https://example.com/a", "Tab crashed: index out of bounds at x.rs:1:2");
        assert!(page.contains("This tab crashed"), "{page}");
        assert!(page.contains("href=\"https://example.com/a\">Reload</a>"), "{page}");
        assert!(page.contains("index out of bounds"));
    }

    #[test]
    fn isolation_prompt_requires_the_settings_document_and_exact_action() {
        let url = |v: &str| rabbithole_engine::net::Url::parse_absolute(v).unwrap();
        let action = url(ISOLATION_ACTION);
        assert!(isolation_prompt(Some(&url("about:settings")), &action));
        assert!(isolation_prompt(Some(&url("about:preferences")), &action));
        assert!(!isolation_prompt(None, &action));
        for source in ["about:home", "about:blank", "https://example.test/settings", "about://settings/"] {
            assert!(!isolation_prompt(Some(&url(source)), &action), "{source}");
        }
        for target in ["rabbithole://security/site-isolation?value=0", "rabbithole://security/site-isolation#off",
            "rabbithole://settings/set?key=site_isolation&value=0", "https://security/site-isolation"]
        {
            assert!(!isolation_prompt(Some(&url("about:settings")), &url(target)), "{target}");
        }
    }

    #[test]
    fn isolation_control_reflects_the_running_mode_without_a_writable_value() {
        for (on, label, action) in [(true, "On", "Turn off"), (false, "Off", "Turn on")] {
            let card = isolation_card(on);
            assert!(card.contains(&format!(">{label}</span>")));
            assert!(card.contains(&format!("href=\"{ISOLATION_ACTION}\">{action}</a>")));
            assert!(!card.contains("/set?"));
            assert_eq!(card.contains("Reduced protection"), !on);
        }
    }

    #[test]
    fn settings_page_has_controls() {
        let s = Settings::default();
        use rabbithole_engine::net::local_network::AddressSpace;
        let sites = vec![SiteData {
            host: "example.com".into(), cookies: 2, zoom: Some(1.5),
            network: vec![("https://example.com:8443".into(), AddressSpace::Local, Some(true)),
                          ("https://quiet.example.com".into(), AddressSpace::Local, None),
                          ("https://example.com".into(), AddressSpace::Loopback, Some(false))],
        }];
        let ad = AdblockSection {
            lists: vec![rabbithole_engine::net::blocker::ListInfo { name: "easylist", version: "202612090942".into(), source: "bundled".into(), rules: Some(1234), unsupported: Some(5) }],
            sites: vec!["example.com".into()],
            updating: false,
            private: false,
        };
        let page = settings_page(&s, &sites, "/home/u/Downloads", None, false, &ad, &OverlaySection::default());
        assert!(page.contains("rabbithole://adblock/update"));
        assert!(page.contains("rabbithole://adblock/remove?example.com"));
        assert!(page.contains("202612090942") && page.contains("bundled"));
        assert!(!page.contains("rules loading…"));
        assert!(page.contains("rabbithole://settings/set?key=javascript&amp;value=0"));
        assert!(page.contains("rabbithole://settings/set?key=block_trackers&amp;value=1"));
        let enabled = Settings { block_trackers: true, ..s };
        let enabled_page = settings_page(&enabled, &[], "/home/u/Downloads", None, false, &ad, &OverlaySection::default());
        assert!(enabled_page.contains("rabbithole://settings/set?key=block_trackers&amp;value=0"));
        assert!(enabled_page.contains("1234 rules"));
        assert!(page.contains("<option value=\"duckduckgo\" selected>"));
        assert!(page.contains("rabbithole://data/clear-site?example.com"));
        assert!(page.contains("rabbithole://data/reset-network?origin=https%3A%2F%2Fexample.com%3A8443&amp;feature=local-network"));
        assert_eq!(page.matches("rabbithole://data/allow-network?").count(), 1);
        assert!(page.contains("rabbithole://data/allow-network?origin=https%3A%2F%2Fquiet.example.com&amp;feature=local-network"));
        assert!(page.contains("Local network · Allowed") && page.contains("This device · Blocked"));
        assert!(page.contains("2 cookies, zoom 150%"));
        assert!(page.contains("<option value=\"1.00\" selected>"));
    }

    #[test]
    fn query_parsing() {
        assert_eq!(parse_query("key=homepage&value=https%3A%2F%2Fa.b%2F+x"), vec![("key".into(), "homepage".into()), ("value".into(), "https://a.b/ x".into())]);
        assert_eq!(query_value(Some("a=1&b=2"), "b").as_deref(), Some("2"));
        assert_eq!(query_value(None, "b"), None);
    }

    #[test]
    fn error_classification() {
        assert_eq!(classify_error("I/O error: failed to lookup address information: Name or service not known"), ErrorKind::Dns);
        assert_eq!(classify_error("I/O error: No such host is known. (os error 11001)"), ErrorKind::Dns);
        assert_eq!(classify_error("I/O error: invalid peer certificate: UnknownIssuer"), ErrorKind::Tls);
        assert_eq!(classify_error("I/O error: Network is unreachable (os error 101)"), ErrorKind::Offline);
        assert_eq!(classify_error("I/O error: Connection refused (os error 111)"), ErrorKind::Refused);
        assert_eq!(classify_error("request timed out"), ErrorKind::Timeout);
        for cut in ["connection closed during the TLS handshake", "Connection reset by peer (os error 104)", "Broken pipe (os error 32)"] {
            assert_eq!(classify_error(&format!("I/O error: TLS handshake with a.test: {cut}")), ErrorKind::Dropped, "{cut}");
        }
        assert_eq!(classify_error("TLS handshake with a.test: connection timed out"), ErrorKind::Timeout);
        assert_eq!(classify_error("TLS handshake with a.test: received fatal alert: HandshakeFailure"), ErrorKind::Tls);
        assert_eq!(classify_error("blocked ad/tracker host: ads.example"), ErrorKind::Blocked);
        assert_eq!(classify_error("HTTP error 404"), ErrorKind::Http(404));
        assert_eq!(classify_error("HTTP error 503"), ErrorKind::Http(503));
        assert_eq!(classify_error("weird"), ErrorKind::Other);
        let page = error_page("https://nowhere.invalid/x", "I/O error: failed to lookup address information");
        assert!(page.contains("This site can’t be found"));
        assert!(page.contains("href=\"https://nowhere.invalid/x\">Retry"));
        assert!(error_page("https://a.com/missing", "HTTP error 404").contains("href=\"https://a.com/\">Site home"));
        assert!(error_page("https://bad.com/", "invalid peer certificate: Expired").contains("not private"));
    }

    #[test]
    fn dates() {
        assert_eq!(day_label(0), "1970-01-01");
        assert_eq!(day_label(19723), "2024-01-01");
        assert_eq!(time_label(3661), "01:01");
    }
}
