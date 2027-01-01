use fire_dom::{export_minimal_pdf, HtmlDocument};
use fire_net::{
    decode_image_bytes, fetch_google_suggestions, resolve_url, AdBlocker, DecodedImage,
    GoogleOAuthPkce, HttpClient, RequestOptions,
};
use fire_style::Stylesheet;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use url::Url;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchEngine {
    Google,
    Brave,
    Bing,
}

impl SearchEngine {
    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Brave => "Brave",
            Self::Bing => "Bing",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Google => "G",
            Self::Brave => "Br",
            Self::Bing => "Bi",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Google => Self::Brave,
            Self::Brave => Self::Bing,
            Self::Bing => Self::Google,
        }
    }

    pub fn build_search_url(self, query: &str) -> String {
        let mut url = match self {
            Self::Google => {
                let mut u = Url::parse("https://www.google.com/search").expect("valid base url");
                u.query_pairs_mut()
                    .append_pair("gbv", "1")
                    .append_pair("hl", "vi");
                u
            }
            Self::Brave => Url::parse("https://search.brave.com/search").expect("valid base url"),
            Self::Bing => Url::parse("https://www.bing.com/search").expect("valid base url"),
        };
        url.query_pairs_mut().append_pair("q", query.trim());
        url.to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleAccount {
    pub signed_in: bool,
    pub email: String,
    pub display_name: String,
    pub sync_enabled: bool,
}

impl Default for GoogleAccount {
    fn default() -> Self {
        Self {
            signed_in: false,
            email: String::new(),
            display_name: String::new(),
            sync_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSettings {
    pub search_engine: SearchEngine,
    pub dark_mode: bool,
    pub onboarding_completed: bool,
    pub font_scale: f32,
    pub news_feed_enabled: bool,
    pub language: String,
    pub tab_groups_enabled: bool,
    pub https_only: bool,
    pub do_not_track: bool,
    pub cookies_enabled: bool,
    pub block_popups: bool,
    pub browser_lock_enabled: bool,
    pub browser_lock_pin: String,
    pub autofill_enabled: bool,
    pub ask_before_download: bool,
    pub open_links_in_new_tab: bool,
    pub restore_tabs_on_startup: bool,
    pub background_media_playback: bool,
    pub notifications_enabled: bool,
    pub referral_code: String,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: SearchEngine::Google,
            dark_mode: false,
            onboarding_completed: false,
            font_scale: 1.0,
            news_feed_enabled: true,
            language: "Tiếng Việt".to_string(),
            tab_groups_enabled: true,
            https_only: false,
            do_not_track: true,
            cookies_enabled: true,
            block_popups: true,
            browser_lock_enabled: false,
            browser_lock_pin: "0000".to_string(),
            autofill_enabled: true,
            ask_before_download: false,
            open_links_in_new_tab: false,
            restore_tabs_on_startup: true,
            background_media_playback: true,
            notifications_enabled: true,
            referral_code: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub filename: String,
    pub path: String,
    pub bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutEntry {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedTab {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedCredential {
    pub site: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPayment {
    pub label: String,
    pub last4: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedAddress {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    OnboardingWelcome,
    OnboardingPrivacy,
    Browser,
    MenuSheet,
    Settings,
    History,
    Bookmarks,
    Downloads,
    RecentTabs,
    TabSwitcher,
    LockScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    // Top horizontal quick strip
    History,
    Downloads,
    Bookmarks,
    ClearHistory,
    RecentTabs,
    ToggleDarkMode,
    BrowserLock,
    FirePoints,
    QrScan,
    WhatsNew,
    HelpFeedback,
    // 2x2 grid
    NewTab,
    NewIncognitoTab,
    BookmarkThisPage,
    Translate,
    // Middle group
    ToggleDesktopSite,
    ToggleFullscreen,
    ToggleReaderMode,
    Share,
    FindInPage,
    // Bottom group
    SaveOffline,
    SavePdf,
    AddToHomeScreen,
    PinToShortcuts,
    // Bottom bar
    OpenSettings,
    ExitApp,
    CloseMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Display,
    PrivacySecurity,
    Browser,
    Other,
}

impl SettingsSection {
    pub fn title(self) -> &'static str {
        match self {
            Self::Display => "Hiển thị",
            Self::PrivacySecurity => "Riêng tư và Bảo mật",
            Self::Browser => "Trình duyệt",
            Self::Other => "Thông tin khác",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsItemId {
    // Hiển thị
    AdBlock,
    Appearance,
    Accessibility,
    NewsFeed,
    Language,
    TabsAndGroups,
    // Riêng tư và Bảo mật
    PrivacySecurity,
    SiteSettings,
    BrowserLock,
    SavedPasswords,
    SavedPayments,
    SavedAddresses,
    AutofillService,
    // Trình duyệt
    SearchEngine,
    DownloadSettings,
    LinkHandling,
    StartupShutdown,
    MediaPlayer,
    Notifications,
    // Thông tin khác
    HelpAndFeedback,
    ReferralCode,
    RateApp,
    AboutApp,
}

#[derive(Debug, Clone)]
pub struct SettingsItemSpec {
    pub id: SettingsItemId,
    pub section: SettingsSection,
    pub title: &'static str,
    pub subtitle: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub incognito: bool,
    pub group_name: Option<String>,
    pub history_stack: Vec<String>,
    pub history_index: usize,
    pub raw_html: String,
    pub document: HtmlDocument,
    pub stylesheet: Stylesheet,
    pub images: HashMap<String, DecodedImage>,
    pub content_version: u64,
    pub scroll_y: f32,
    pub desktop_mode: bool,
    pub reader_mode: bool,
    pub find_query: String,
}

impl Tab {
    pub fn new(id: u64, incognito: bool) -> Self {
        let title = if incognito {
            "Thẻ ẩn danh mới".to_string()
        } else {
            "Thẻ mới".to_string()
        };
        let home_html = default_home_html(incognito);
        let document = HtmlDocument::parse(&home_html, true);
        Self {
            id,
            title,
            url: "fire://newtab".to_string(),
            incognito,
            group_name: None,
            history_stack: vec!["fire://newtab".to_string()],
            history_index: 0,
            raw_html: home_html,
            document,
            stylesheet: Stylesheet::default(),
            images: HashMap::new(),
            content_version: 1,
            scroll_y: 0.0,
            desktop_mode: false,
            reader_mode: false,
            find_query: String::new(),
        }
    }

    pub fn image_dimensions(&self) -> HashMap<String, (u32, u32)> {
        self.images
            .iter()
            .map(|(k, img)| (k.clone(), (img.width, img.height)))
            .collect()
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.history_stack.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedState {
    settings: BrowserSettings,
    adblock: AdBlocker,
    account: GoogleAccount,
    history: Vec<HistoryEntry>,
    bookmarks: Vec<BookmarkEntry>,
    downloads: Vec<DownloadEntry>,
    shortcuts: Vec<ShortcutEntry>,
    recent_tabs: Vec<ClosedTab>,
    saved_passwords: Vec<SavedCredential>,
    saved_payments: Vec<SavedPayment>,
    saved_addresses: Vec<SavedAddress>,
    fire_points: u64,
}

struct PageLoadedPayload {
    nav_seq: u64,
    tab_id: u64,
    final_url: String,
    raw_html: String,
    document: HtmlDocument,
    stylesheet: Stylesheet,
    blocked_delta: u64,
    direct_image: Option<(String, DecodedImage)>,
}

enum BgEvent {
    PageLoaded(Box<PageLoadedPayload>),
    PageError {
        nav_seq: u64,
        tab_id: u64,
        target_url: String,
        error: String,
    },
    ImageReady {
        tab_id: u64,
        src: String,
        image: DecodedImage,
    },
    SuggestionsReady {
        seq: u64,
        suggestions: Vec<String>,
    },
}

pub struct BrowserState {
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub next_tab_id: u64,
    pub active_view: ActiveView,
    pub fullscreen: bool,
    pub omnibox_text: String,
    pub omnibox_focused: bool,
    pub search_suggestions: Vec<String>,
    pub is_loading: bool,
    pub load_progress: f32,
    pub settings_search_query: String,
    pub settings_scroll_y: f32,
    pub menu_strip_scroll_x: f32,
    pub status_banner: Option<String>,
    pub should_exit: bool,
    pub locked: bool,
    pub lock_pin_input: String,
    pub data_dir: PathBuf,

    pub settings: BrowserSettings,
    pub adblock: AdBlocker,
    pub account: GoogleAccount,
    pub history: Vec<HistoryEntry>,
    pub bookmarks: Vec<BookmarkEntry>,
    pub downloads: Vec<DownloadEntry>,
    pub shortcuts: Vec<ShortcutEntry>,
    pub recent_tabs: Vec<ClosedTab>,
    pub saved_passwords: Vec<SavedCredential>,
    pub saved_payments: Vec<SavedPayment>,
    pub saved_addresses: Vec<SavedAddress>,
    pub fire_points: u64,
    pub pending_oauth: Option<GoogleOAuthPkce>,

    client: HttpClient,
    nav_seq: u64,
    suggestion_seq: u64,
    bg_tx: Sender<BgEvent>,
    bg_rx: Receiver<BgEvent>,
}

impl BrowserState {
    pub fn new(data_dir: PathBuf) -> Self {
        let (bg_tx, bg_rx) = mpsc::channel();
        let mut state = Self {
            tabs: vec![Tab::new(1, false)],
            active_tab: 0,
            next_tab_id: 2,
            active_view: ActiveView::Browser,
            fullscreen: false,
            omnibox_text: String::new(),
            omnibox_focused: false,
            search_suggestions: Vec::new(),
            is_loading: false,
            load_progress: 0.0,
            settings_search_query: String::new(),
            settings_scroll_y: 0.0,
            menu_strip_scroll_x: 0.0,
            status_banner: None,
            should_exit: false,
            locked: false,
            lock_pin_input: String::new(),
            data_dir,
            settings: BrowserSettings::default(),
            adblock: AdBlocker::new(),
            account: GoogleAccount::default(),
            history: Vec::new(),
            bookmarks: Vec::new(),
            downloads: Vec::new(),
            shortcuts: default_shortcuts(),
            recent_tabs: Vec::new(),
            saved_passwords: Vec::new(),
            saved_payments: Vec::new(),
            saved_addresses: Vec::new(),
            fire_points: 100,
            pending_oauth: None,
            client: HttpClient::new(),
            nav_seq: 0,
            suggestion_seq: 0,
            bg_tx,
            bg_rx,
        };
        state.load_persisted();
        if state.settings.browser_lock_enabled {
            state.locked = true;
            state.active_view = ActiveView::LockScreen;
        } else if !state.settings.onboarding_completed {
            state.active_view = ActiveView::OnboardingWelcome;
        }
        state
    }

    pub fn current_tab(&self) -> &Tab {
        &self.tabs[self.active_tab]
    }

    pub fn current_tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active_tab]
    }

    pub fn resolve_omnibox_input(&self, input: &str) -> String {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return "fire://newtab".to_string();
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("fire://")
        {
            return trimmed.to_string();
        }
        let looks_like_host = !trimmed.contains(' ') && trimmed.contains('.');
        if looks_like_host {
            return format!("https://{trimmed}");
        }
        self.settings.search_engine.build_search_url(trimmed)
    }

    pub fn navigate_omnibox(&mut self, input: &str) {
        let target = self.resolve_omnibox_input(input);
        self.omnibox_focused = false;
        self.search_suggestions.clear();
        self.navigate(&target);
    }

    pub fn navigate_omnibox_async(&mut self, input: &str) {
        let target = self.resolve_omnibox_input(input);
        self.omnibox_focused = false;
        self.search_suggestions.clear();
        self.start_navigate_async(&target);
    }

    pub fn request_suggestions_async(&mut self, query: &str) {
        let trimmed = query.trim().to_string();
        if trimmed.is_empty() || trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            self.search_suggestions.clear();
            return;
        }
        self.suggestion_seq = self.suggestion_seq.wrapping_add(1);
        let seq = self.suggestion_seq;

        // Instant local matches from bookmarks/history while Google Suggest loads
        let lower = trimmed.to_lowercase();
        let mut local: Vec<String> = self
            .bookmarks
            .iter()
            .map(|b| b.title.clone())
            .chain(self.history.iter().map(|h| h.title.clone()))
            .filter(|t| t.to_lowercase().contains(&lower))
            .take(3)
            .collect();
        local.dedup();
        if !local.is_empty() {
            self.search_suggestions = local;
        }

        let tx = self.bg_tx.clone();
        thread::spawn(move || {
            let suggestions = fetch_google_suggestions(&trimmed);
            let _ = tx.send(BgEvent::SuggestionsReady { seq, suggestions });
        });
    }

    pub fn start_navigate_async(&mut self, target_url: &str) {
        if target_url == "fire://newtab" {
            self.is_loading = false;
            self.load_progress = 0.0;
            self.navigate("fire://newtab");
            return;
        }

        self.nav_seq = self.nav_seq.wrapping_add(1);
        let nav_seq = self.nav_seq;
        let tab_id = self.current_tab().id;
        let desktop_mode = self.current_tab().desktop_mode;
        let opts = RequestOptions {
            desktop_mode,
            https_only: self.settings.https_only,
            do_not_track: self.settings.do_not_track,
            timeout_secs: 15,
        };
        let mut adblock_clone = self.adblock.clone();
        let initial_blocked = adblock_clone.blocked_count;
        let target = target_url.to_string();
        let tx = self.bg_tx.clone();

        self.is_loading = true;
        self.load_progress = 0.25;
        self.omnibox_text = target.clone();
        self.status_banner = None;

        thread::spawn(move || {
            let client = HttpClient::new();
            match client.fetch(&target, &opts, &mut adblock_clone) {
                Ok(resp) => {
                    let direct_image =
                        if resp.content_type.to_ascii_lowercase().starts_with("image/") {
                            decode_image_bytes(&resp.body, 900)
                                .map(|img| (resp.final_url.clone(), img))
                        } else {
                            None
                        };
                    let doc = HtmlDocument::parse_response(
                        &resp.body,
                        &resp.content_type,
                        &resp.final_url,
                        adblock_clone.enabled,
                    );
                    let raw_html = resp.text_lossy();
                    let mut sheet = Stylesheet::default();
                    for css in &doc.inline_styles {
                        sheet.merge(Stylesheet::parse(css));
                    }
                    for href in doc.stylesheet_hrefs.iter().take(3) {
                        if let Some(css_url) = resolve_url(&resp.final_url, href) {
                            if let Ok(css_resp) = client.fetch(&css_url, &opts, &mut adblock_clone)
                            {
                                sheet.merge(Stylesheet::parse(&css_resp.text_lossy()));
                            }
                        }
                    }

                    let img_srcs: Vec<String> = doc
                        .image_srcs
                        .iter()
                        .filter(|s| !s.starts_with("data:"))
                        .take(8)
                        .cloned()
                        .collect();
                    let final_url = resp.final_url.clone();
                    let blocked_delta =
                        (adblock_clone.blocked_count.saturating_sub(initial_blocked))
                            + if adblock_clone.enabled {
                                doc.blocked_ad_nodes as u64
                            } else {
                                0
                            };

                    let _ = tx.send(BgEvent::PageLoaded(Box::new(PageLoadedPayload {
                        nav_seq,
                        tab_id,
                        final_url: final_url.clone(),
                        raw_html,
                        document: doc,
                        stylesheet: sheet,
                        blocked_delta,
                        direct_image,
                    })));

                    // Stream page images asynchronously without blocking page display
                    for raw_src in img_srcs {
                        if let Some(abs_src) = resolve_url(&final_url, &raw_src) {
                            if let Ok(decoded) =
                                client.fetch_image(&abs_src, 720, &opts, &mut adblock_clone)
                            {
                                let _ = tx.send(BgEvent::ImageReady {
                                    tab_id,
                                    src: raw_src,
                                    image: decoded,
                                });
                            }
                        }
                    }
                }
                Err(err) => {
                    let _ = tx.send(BgEvent::PageError {
                        nav_seq,
                        tab_id,
                        target_url: target,
                        error: err.to_string(),
                    });
                }
            }
        });
    }

    pub fn poll_background_events(&mut self) -> bool {
        let mut changed = false;
        if self.is_loading {
            self.load_progress = (self.load_progress + 0.03).min(0.92);
            changed = true;
        }

        while let Ok(evt) = self.bg_rx.try_recv() {
            changed = true;
            match evt {
                BgEvent::PageLoaded(payload) => {
                    let PageLoadedPayload {
                        nav_seq,
                        tab_id,
                        final_url,
                        raw_html,
                        document,
                        stylesheet,
                        blocked_delta,
                        direct_image,
                    } = *payload;
                    if nav_seq == self.nav_seq {
                        self.is_loading = false;
                        self.load_progress = 1.0;
                    }
                    self.adblock.blocked_count =
                        self.adblock.blocked_count.saturating_add(blocked_delta);

                    let page_title = if document.title.is_empty() {
                        final_url.clone()
                    } else {
                        document.title.clone()
                    };

                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        let incognito = tab.incognito;
                        if tab.history_index + 1 < tab.history_stack.len() {
                            tab.history_stack.truncate(tab.history_index + 1);
                        }
                        if tab.history_stack.last().map(String::as_str) != Some(final_url.as_str())
                        {
                            tab.history_stack.push(final_url.clone());
                            tab.history_index = tab.history_stack.len() - 1;
                        }
                        tab.url = final_url.clone();
                        tab.title = page_title.clone();
                        tab.raw_html = raw_html;
                        tab.document = document;
                        tab.stylesheet = stylesheet;
                        tab.images.clear();
                        if let Some((img_key, img_val)) = direct_image {
                            tab.images.insert(img_key, img_val);
                        }
                        tab.content_version = tab.content_version.wrapping_add(1);
                        tab.scroll_y = 0.0;

                        if tab.id == self.current_tab().id {
                            self.omnibox_text = final_url.clone();
                        }
                        if !incognito {
                            self.history.insert(
                                0,
                                HistoryEntry {
                                    title: page_title,
                                    url: final_url,
                                },
                            );
                            self.history.truncate(200);
                            self.fire_points = self.fire_points.saturating_add(1);
                            self.save_persisted();
                        }
                    }
                }
                BgEvent::PageError {
                    nav_seq,
                    tab_id,
                    target_url,
                    error,
                } => {
                    if nav_seq == self.nav_seq {
                        self.is_loading = false;
                        self.load_progress = 0.0;
                    }
                    let err_html = format!(
                        "<html><head><title>Không thể tải trang</title></head><body><h1>Không thể mở trang</h1><p>{target_url}</p><p>Chi tiết: {error}</p></body></html>"
                    );
                    let doc = HtmlDocument::parse(&err_html, false);
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.url = target_url.clone();
                        tab.title = "Lỗi kết nối".to_string();
                        tab.raw_html = err_html;
                        tab.document = doc;
                        tab.stylesheet = Stylesheet::default();
                        tab.images.clear();
                        tab.scroll_y = 0.0;
                    }
                    self.status_banner = Some(error);
                }
                BgEvent::ImageReady { tab_id, src, image } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.images.insert(src, image);
                        tab.content_version = tab.content_version.wrapping_add(1);
                    }
                }
                BgEvent::SuggestionsReady { seq, suggestions } => {
                    if seq == self.suggestion_seq && self.omnibox_focused {
                        self.search_suggestions = suggestions;
                    }
                }
            }
        }
        changed
    }

    pub fn navigate(&mut self, target_url: &str) {
        if target_url == "fire://newtab" {
            let incognito = self.current_tab().incognito;
            let html = default_home_html(incognito);
            let doc = HtmlDocument::parse(&html, self.adblock.enabled);
            let tab = self.current_tab_mut();
            tab.url = "fire://newtab".to_string();
            tab.title = if incognito {
                "Thẻ ẩn danh mới".to_string()
            } else {
                "Thẻ mới".to_string()
            };
            tab.raw_html = html;
            tab.document = doc;
            tab.stylesheet = Stylesheet::default();
            tab.scroll_y = 0.0;
            self.omnibox_text.clear();
            return;
        }

        let opts = RequestOptions {
            desktop_mode: self.current_tab().desktop_mode,
            https_only: self.settings.https_only,
            do_not_track: self.settings.do_not_track,
            timeout_secs: 15,
        };

        match self.client.fetch(target_url, &opts, &mut self.adblock) {
            Ok(resp) => {
                let html = resp.text_lossy();
                let doc = HtmlDocument::parse(&html, self.adblock.enabled);
                if self.adblock.enabled && doc.blocked_ad_nodes > 0 {
                    self.adblock.blocked_count = self
                        .adblock
                        .blocked_count
                        .saturating_add(doc.blocked_ad_nodes as u64);
                }
                let mut sheet = Stylesheet::default();
                for css in &doc.inline_styles {
                    sheet.merge(Stylesheet::parse(css));
                }
                for href in doc.stylesheet_hrefs.iter().take(4) {
                    if let Some(css_url) = resolve_url(&resp.final_url, href) {
                        if let Ok(css_resp) = self.client.fetch(&css_url, &opts, &mut self.adblock)
                        {
                            sheet.merge(Stylesheet::parse(&css_resp.text_lossy()));
                        }
                    }
                }

                let page_title = if doc.title.is_empty() {
                    resp.final_url.clone()
                } else {
                    doc.title.clone()
                };
                let final_url = resp.final_url.clone();
                let incognito = self.current_tab().incognito;

                {
                    let tab = self.current_tab_mut();
                    if tab.history_index + 1 < tab.history_stack.len() {
                        tab.history_stack.truncate(tab.history_index + 1);
                    }
                    if tab.history_stack.last().map(String::as_str) != Some(final_url.as_str()) {
                        tab.history_stack.push(final_url.clone());
                        tab.history_index = tab.history_stack.len() - 1;
                    }
                    tab.url = final_url.clone();
                    tab.title = page_title.clone();
                    tab.raw_html = html;
                    tab.document = doc;
                    tab.stylesheet = sheet;
                    tab.scroll_y = 0.0;
                }

                self.omnibox_text = final_url.clone();
                if !incognito {
                    self.history.insert(
                        0,
                        HistoryEntry {
                            title: page_title,
                            url: final_url,
                        },
                    );
                    self.history.truncate(200);
                    self.fire_points = self.fire_points.saturating_add(1);
                    self.save_persisted();
                }
                self.status_banner = None;
            }
            Err(err) => {
                let err_html = format!(
                    "<html><head><title>Không thể tải trang</title></head><body><h1>Không thể mở trang</h1><p>{target_url}</p><p>Chi tiết: {err}</p></body></html>"
                );
                let doc = HtmlDocument::parse(&err_html, false);
                let tab = self.current_tab_mut();
                tab.url = target_url.to_string();
                tab.title = "Lỗi kết nối".to_string();
                tab.raw_html = err_html;
                tab.document = doc;
                tab.stylesheet = Stylesheet::default();
                tab.scroll_y = 0.0;
                self.omnibox_text = target_url.to_string();
                self.status_banner = Some(err.to_string());
            }
        }
    }

    pub fn go_back(&mut self) {
        if self.current_tab().can_go_back() {
            let url = {
                let tab = self.current_tab_mut();
                tab.history_index -= 1;
                tab.history_stack[tab.history_index].clone()
            };
            self.navigate(&url);
        }
    }

    pub fn go_back_async(&mut self) {
        if self.current_tab().can_go_back() {
            let url = {
                let tab = self.current_tab_mut();
                tab.history_index -= 1;
                tab.history_stack[tab.history_index].clone()
            };
            self.start_navigate_async(&url);
        }
    }

    pub fn go_forward(&mut self) {
        if self.current_tab().can_go_forward() {
            let url = {
                let tab = self.current_tab_mut();
                tab.history_index += 1;
                tab.history_stack[tab.history_index].clone()
            };
            self.navigate(&url);
        }
    }

    pub fn go_forward_async(&mut self) {
        if self.current_tab().can_go_forward() {
            let url = {
                let tab = self.current_tab_mut();
                tab.history_index += 1;
                tab.history_stack[tab.history_index].clone()
            };
            self.start_navigate_async(&url);
        }
    }

    pub fn reload(&mut self) {
        let url = self.current_tab().url.clone();
        self.navigate(&url);
    }

    pub fn new_tab(&mut self, incognito: bool) {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        self.tabs.push(Tab::new(id, incognito));
        self.active_tab = self.tabs.len() - 1;
        self.omnibox_text.clear();
        self.active_view = ActiveView::Browser;
    }

    pub fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        let closed = self.tabs.remove(index);
        if !closed.incognito && closed.url != "fire://newtab" {
            self.recent_tabs.insert(
                0,
                ClosedTab {
                    title: closed.title,
                    url: closed.url,
                },
            );
            self.recent_tabs.truncate(30);
        }
        if self.tabs.is_empty() {
            self.new_tab(false);
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.save_persisted();
    }

    pub fn toggle_adblock(&mut self) {
        let enabled = self.adblock.toggle();
        self.status_banner = Some(if enabled {
            "Chặn quảng cáo: Đang bật".to_string()
        } else {
            "Chặn quảng cáo: Đang tắt".to_string()
        });
        self.save_persisted();
    }

    pub fn complete_onboarding(&mut self) {
        self.settings.onboarding_completed = true;
        self.active_view = ActiveView::Browser;
        self.save_persisted();
    }

    pub fn add_quick_shortcut(&mut self, title: &str, url: &str) {
        if !self.shortcuts.iter().any(|s| s.url == url) {
            self.shortcuts.push(ShortcutEntry {
                title: title.to_string(),
                url: url.to_string(),
            });
            self.status_banner = Some(format!("Đã thêm lối tắt: {title}"));
            self.save_persisted();
        }
    }

    pub fn start_google_sign_in(&mut self) {
        let pkce = GoogleOAuthPkce::generate();
        let client_id = option_env!("GOOGLE_OAUTH_CLIENT_ID").unwrap_or("");
        if client_id.is_empty() {
            self.pending_oauth = Some(pkce);
            self.status_banner =
                Some("Chưa cấu hình GOOGLE_OAUTH_CLIENT_ID trong GitHub Secrets".to_string());
            return;
        }
        if let Ok(auth_url) = pkce.build_auth_url(client_id, "http://127.0.0.1:43821/callback") {
            self.pending_oauth = Some(pkce);
            self.active_view = ActiveView::Browser;
            self.navigate(&auth_url);
        }
    }

    pub fn execute_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::History => self.active_view = ActiveView::History,
            MenuAction::Downloads => self.active_view = ActiveView::Downloads,
            MenuAction::Bookmarks => self.active_view = ActiveView::Bookmarks,
            MenuAction::ClearHistory => {
                self.history.clear();
                self.status_banner = Some("Đã xóa lịch sử trình duyệt".to_string());
                self.save_persisted();
            }
            MenuAction::RecentTabs => self.active_view = ActiveView::RecentTabs,
            MenuAction::ToggleDarkMode => {
                self.settings.dark_mode = !self.settings.dark_mode;
                self.save_persisted();
            }
            MenuAction::BrowserLock => {
                self.settings.browser_lock_enabled = !self.settings.browser_lock_enabled;
                self.status_banner = Some(if self.settings.browser_lock_enabled {
                    "Đã bật khóa trình duyệt (PIN mặc định: 0000)".to_string()
                } else {
                    "Đã tắt khóa trình duyệt".to_string()
                });
                self.save_persisted();
            }
            MenuAction::FirePoints => {
                self.status_banner = Some(format!(
                    "Fire Points: {} điểm • Đã chặn {} quảng cáo",
                    self.fire_points, self.adblock.blocked_count
                ));
            }
            MenuAction::QrScan => {
                self.status_banner = Some(
                    "Quét mã QR: Chế độ thuần Rust sẵn sàng quét ảnh từ tệp tải về".to_string(),
                );
            }
            MenuAction::WhatsNew => {
                self.status_banner = Some(format!(
                    "FireBrowser v{APP_VERSION}: Core 100% Rust, AdBlock, Google/Brave/Bing"
                ));
            }
            MenuAction::HelpFeedback => {
                self.active_view = ActiveView::Browser;
                self.navigate("https://github.com/ngocnam2006/FireBrowser/issues");
            }
            MenuAction::NewTab => self.new_tab(false),
            MenuAction::NewIncognitoTab => self.new_tab(true),
            MenuAction::BookmarkThisPage => {
                let (title, url) = {
                    let t = self.current_tab();
                    (t.title.clone(), t.url.clone())
                };
                if url != "fire://newtab" && !self.bookmarks.iter().any(|b| b.url == url) {
                    self.bookmarks.insert(0, BookmarkEntry { title, url });
                    self.status_banner = Some("Đã thêm vào dấu trang".to_string());
                    self.save_persisted();
                }
                self.active_view = ActiveView::Browser;
            }
            MenuAction::Translate => {
                let url = self.current_tab().url.clone();
                if url.starts_with("http") {
                    let mut translate_url =
                        Url::parse("https://translate.google.com/translate").expect("valid url");
                    translate_url
                        .query_pairs_mut()
                        .append_pair("sl", "auto")
                        .append_pair("tl", "vi")
                        .append_pair("u", &url);
                    self.active_view = ActiveView::Browser;
                    self.navigate(translate_url.as_str());
                } else {
                    self.status_banner = Some("Mở trang web để dịch nội dung".to_string());
                }
            }
            MenuAction::ToggleDesktopSite => {
                let next = !self.current_tab().desktop_mode;
                self.current_tab_mut().desktop_mode = next;
                self.active_view = ActiveView::Browser;
                self.reload();
            }
            MenuAction::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                self.active_view = ActiveView::Browser;
            }
            MenuAction::ToggleReaderMode => {
                let next = !self.current_tab().reader_mode;
                self.current_tab_mut().reader_mode = next;
                self.active_view = ActiveView::Browser;
            }
            MenuAction::Share => {
                let url = self.current_tab().url.clone();
                self.status_banner = Some(format!("Liên kết chia sẻ: {url}"));
                self.active_view = ActiveView::Browser;
            }
            MenuAction::FindInPage => {
                self.status_banner =
                    Some("Nhập từ khóa trên thanh tìm kiếm để tìm trong trang".to_string());
                self.active_view = ActiveView::Browser;
            }
            MenuAction::SaveOffline => {
                self.save_current_page_offline();
                self.active_view = ActiveView::Browser;
            }
            MenuAction::SavePdf => {
                self.save_current_page_pdf();
                self.active_view = ActiveView::Browser;
            }
            MenuAction::AddToHomeScreen => {
                self.pin_current_to_shortcuts();
                self.status_banner = Some("Đã tạo lối tắt trang cho màn hình chính".to_string());
                self.active_view = ActiveView::Browser;
            }
            MenuAction::PinToShortcuts => {
                self.pin_current_to_shortcuts();
                self.status_banner = Some("Đã ghim vào phần lối tắt".to_string());
                self.active_view = ActiveView::Browser;
            }
            MenuAction::OpenSettings => {
                self.settings_scroll_y = 0.0;
                self.active_view = ActiveView::Settings;
            }
            MenuAction::ExitApp => {
                self.save_persisted();
                self.should_exit = true;
            }
            MenuAction::CloseMenu => {
                self.active_view = ActiveView::Browser;
            }
        }
    }

    pub fn settings_items(&self) -> Vec<SettingsItemSpec> {
        let query = self.settings_search_query.trim().to_lowercase();
        let all = vec![
            // Hiển thị
            SettingsItemSpec {
                id: SettingsItemId::AdBlock,
                section: SettingsSection::Display,
                title: "Chặn quảng cáo",
                subtitle: Some(if self.adblock.enabled {
                    format!("Đang bật ({} đã chặn)", self.adblock.blocked_count)
                } else {
                    "Đang tắt".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::Appearance,
                section: SettingsSection::Display,
                title: "Giao diện",
                subtitle: Some(if self.settings.dark_mode {
                    "Chế độ tối".to_string()
                } else {
                    "Chế độ sáng".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::Accessibility,
                section: SettingsSection::Display,
                title: "Hỗ trợ tiếp cận",
                subtitle: Some(format!(
                    "Cỡ chữ {}%",
                    (self.settings.font_scale * 100.0) as u32
                )),
            },
            SettingsItemSpec {
                id: SettingsItemId::NewsFeed,
                section: SettingsSection::Display,
                title: "Tùy biến dòng tin tức",
                subtitle: Some(if self.settings.news_feed_enabled {
                    "Đang bật".to_string()
                } else {
                    "Đang tắt".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::Language,
                section: SettingsSection::Display,
                title: "Ngôn ngữ",
                subtitle: Some(self.settings.language.clone()),
            },
            SettingsItemSpec {
                id: SettingsItemId::TabsAndGroups,
                section: SettingsSection::Display,
                title: "Thẻ và nhóm thẻ",
                subtitle: Some(if self.settings.tab_groups_enabled {
                    "Nhóm thẻ: Bật".to_string()
                } else {
                    "Nhóm thẻ: Tắt".to_string()
                }),
            },
            // Riêng tư và Bảo mật
            SettingsItemSpec {
                id: SettingsItemId::PrivacySecurity,
                section: SettingsSection::PrivacySecurity,
                title: "Quyền riêng tư và bảo mật",
                subtitle: Some(if self.settings.https_only {
                    "HTTPS-Only: Bật • DNT: Bật".to_string()
                } else {
                    "DNT: Bật".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::SiteSettings,
                section: SettingsSection::PrivacySecurity,
                title: "Cài đặt trang web",
                subtitle: Some(if self.settings.block_popups {
                    "Chặn cửa sổ bật lên".to_string()
                } else {
                    "Cho phép cửa sổ bật lên".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::BrowserLock,
                section: SettingsSection::PrivacySecurity,
                title: "Khóa trình duyệt",
                subtitle: Some(if self.settings.browser_lock_enabled {
                    "Đang bật (PIN)".to_string()
                } else {
                    "Đang tắt".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::SavedPasswords,
                section: SettingsSection::PrivacySecurity,
                title: "Mật khẩu đã lưu",
                subtitle: Some(format!("{} mục", self.saved_passwords.len())),
            },
            SettingsItemSpec {
                id: SettingsItemId::SavedPayments,
                section: SettingsSection::PrivacySecurity,
                title: "Phương thức thanh toán đã lưu",
                subtitle: Some(format!("{} mục", self.saved_payments.len())),
            },
            SettingsItemSpec {
                id: SettingsItemId::SavedAddresses,
                section: SettingsSection::PrivacySecurity,
                title: "Địa chỉ & thông tin đã lưu",
                subtitle: Some(format!("{} mục", self.saved_addresses.len())),
            },
            SettingsItemSpec {
                id: SettingsItemId::AutofillService,
                section: SettingsSection::PrivacySecurity,
                title: "Dịch vụ tự động điền",
                subtitle: Some(if self.settings.autofill_enabled {
                    "Đang bật".to_string()
                } else {
                    "Đang tắt".to_string()
                }),
            },
            // Trình duyệt
            SettingsItemSpec {
                id: SettingsItemId::SearchEngine,
                section: SettingsSection::Browser,
                title: "Công cụ tìm kiếm",
                subtitle: Some(self.settings.search_engine.name().to_string()),
            },
            SettingsItemSpec {
                id: SettingsItemId::DownloadSettings,
                section: SettingsSection::Browser,
                title: "Cài đặt tải về",
                subtitle: Some(if self.settings.ask_before_download {
                    "Hỏi vị trí lưu".to_string()
                } else {
                    "Tự động lưu vào Downloads".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::LinkHandling,
                section: SettingsSection::Browser,
                title: "Cách thức mở liên kết",
                subtitle: Some(if self.settings.open_links_in_new_tab {
                    "Mở trong thẻ mới".to_string()
                } else {
                    "Mở trong thẻ hiện tại".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::StartupShutdown,
                section: SettingsSection::Browser,
                title: "Khởi động/Tắt ứng dụng",
                subtitle: Some(if self.settings.restore_tabs_on_startup {
                    "Khôi phục thẻ cũ".to_string()
                } else {
                    "Mở thẻ mới".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::MediaPlayer,
                section: SettingsSection::Browser,
                title: "Trình chơi nhạc và video",
                subtitle: Some(if self.settings.background_media_playback {
                    "Phát nền: Bật".to_string()
                } else {
                    "Phát nền: Tắt".to_string()
                }),
            },
            SettingsItemSpec {
                id: SettingsItemId::Notifications,
                section: SettingsSection::Browser,
                title: "Thông báo",
                subtitle: Some(if self.settings.notifications_enabled {
                    "Đang bật".to_string()
                } else {
                    "Đang tắt".to_string()
                }),
            },
            // Thông tin khác
            SettingsItemSpec {
                id: SettingsItemId::HelpAndFeedback,
                section: SettingsSection::Other,
                title: "Trợ giúp và phản hồi",
                subtitle: None,
            },
            SettingsItemSpec {
                id: SettingsItemId::ReferralCode,
                section: SettingsSection::Other,
                title: "Nhập mã giới thiệu",
                subtitle: if self.settings.referral_code.is_empty() {
                    None
                } else {
                    Some(self.settings.referral_code.clone())
                },
            },
            SettingsItemSpec {
                id: SettingsItemId::RateApp,
                section: SettingsSection::Other,
                title: "Đánh giá FireBrowser",
                subtitle: None,
            },
            SettingsItemSpec {
                id: SettingsItemId::AboutApp,
                section: SettingsSection::Other,
                title: "Giới thiệu về FireBrowser",
                subtitle: Some(format!("v{APP_VERSION} • 100% Rust • Apache-2.0")),
            },
        ];

        if query.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|item| {
                    item.title.to_lowercase().contains(&query)
                        || item
                            .subtitle
                            .as_deref()
                            .map(|s| s.to_lowercase().contains(&query))
                            .unwrap_or(false)
                })
                .collect()
        }
    }

    pub fn activate_settings_item(&mut self, id: SettingsItemId) {
        match id {
            SettingsItemId::AdBlock => self.toggle_adblock(),
            SettingsItemId::Appearance => self.settings.dark_mode = !self.settings.dark_mode,
            SettingsItemId::Accessibility => {
                self.settings.font_scale = match (self.settings.font_scale * 10.0) as u32 {
                    10 => 1.2,
                    12 => 1.4,
                    _ => 1.0,
                };
            }
            SettingsItemId::NewsFeed => {
                self.settings.news_feed_enabled = !self.settings.news_feed_enabled;
            }
            SettingsItemId::Language => {
                self.settings.language = if self.settings.language == "Tiếng Việt" {
                    "English".to_string()
                } else {
                    "Tiếng Việt".to_string()
                };
            }
            SettingsItemId::TabsAndGroups => {
                self.settings.tab_groups_enabled = !self.settings.tab_groups_enabled;
            }
            SettingsItemId::PrivacySecurity => {
                self.settings.https_only = !self.settings.https_only;
            }
            SettingsItemId::SiteSettings => {
                self.settings.block_popups = !self.settings.block_popups;
            }
            SettingsItemId::BrowserLock => {
                self.settings.browser_lock_enabled = !self.settings.browser_lock_enabled;
            }
            SettingsItemId::SavedPasswords => {
                self.status_banner = Some(format!(
                    "Mật khẩu đã lưu: {} mục",
                    self.saved_passwords.len()
                ));
            }
            SettingsItemId::SavedPayments => {
                self.status_banner = Some(format!(
                    "Phương thức thanh toán đã lưu: {} mục",
                    self.saved_payments.len()
                ));
            }
            SettingsItemId::SavedAddresses => {
                self.status_banner = Some(format!(
                    "Địa chỉ đã lưu: {} mục",
                    self.saved_addresses.len()
                ));
            }
            SettingsItemId::AutofillService => {
                self.settings.autofill_enabled = !self.settings.autofill_enabled;
            }
            SettingsItemId::SearchEngine => {
                self.settings.search_engine = self.settings.search_engine.next();
            }
            SettingsItemId::DownloadSettings => {
                self.settings.ask_before_download = !self.settings.ask_before_download;
            }
            SettingsItemId::LinkHandling => {
                self.settings.open_links_in_new_tab = !self.settings.open_links_in_new_tab;
            }
            SettingsItemId::StartupShutdown => {
                self.settings.restore_tabs_on_startup = !self.settings.restore_tabs_on_startup;
            }
            SettingsItemId::MediaPlayer => {
                self.settings.background_media_playback = !self.settings.background_media_playback;
            }
            SettingsItemId::Notifications => {
                self.settings.notifications_enabled = !self.settings.notifications_enabled;
            }
            SettingsItemId::HelpAndFeedback => {
                self.active_view = ActiveView::Browser;
                self.navigate("https://github.com/ngocnam2006/FireBrowser/issues");
                return;
            }
            SettingsItemId::ReferralCode => {
                self.status_banner = Some("Mã giới thiệu FireBrowser: FIRE-RUST-2027".to_string());
            }
            SettingsItemId::RateApp => {
                self.active_view = ActiveView::Browser;
                self.navigate("https://github.com/ngocnam2006/FireBrowser");
                return;
            }
            SettingsItemId::AboutApp => {
                self.status_banner = Some(format!(
                    "FireBrowser v{APP_VERSION} • com.firebrowser • 100% Rust • Apache-2.0"
                ));
            }
        }
        self.save_persisted();
    }

    fn save_current_page_offline(&mut self) {
        let downloads_dir = self.data_dir.join("downloads");
        let _ = fs::create_dir_all(&downloads_dir);
        let safe_name = sanitize_filename(&self.current_tab().title);
        let filename = format!("{safe_name}.html");
        let dest = downloads_dir.join(&filename);
        let bytes = self.current_tab().raw_html.as_bytes().to_vec();
        if fs::write(&dest, &bytes).is_ok() {
            self.downloads.insert(
                0,
                DownloadEntry {
                    filename,
                    path: dest.display().to_string(),
                    bytes: bytes.len(),
                },
            );
            self.status_banner = Some("Đã lưu trang dạng offline".to_string());
            self.save_persisted();
        }
    }

    fn save_current_page_pdf(&mut self) {
        let downloads_dir = self.data_dir.join("downloads");
        let _ = fs::create_dir_all(&downloads_dir);
        let safe_name = sanitize_filename(&self.current_tab().title);
        let filename = format!("{safe_name}.pdf");
        let dest = downloads_dir.join(&filename);
        let lines = self.current_tab().document.plain_text_lines();
        let pdf_bytes = export_minimal_pdf(&self.current_tab().title, &lines);
        if fs::write(&dest, &pdf_bytes).is_ok() {
            self.downloads.insert(
                0,
                DownloadEntry {
                    filename,
                    path: dest.display().to_string(),
                    bytes: pdf_bytes.len(),
                },
            );
            self.status_banner = Some("Đã xuất trang dưới dạng PDF".to_string());
            self.save_persisted();
        }
    }

    fn pin_current_to_shortcuts(&mut self) {
        let (title, url) = {
            let t = self.current_tab();
            (t.title.clone(), t.url.clone())
        };
        if url != "fire://newtab" && !self.shortcuts.iter().any(|s| s.url == url) {
            self.shortcuts.push(ShortcutEntry { title, url });
            self.save_persisted();
        }
    }

    fn state_file_path(&self) -> PathBuf {
        self.data_dir.join("firebrowser_state.json")
    }

    pub fn save_persisted(&self) {
        let path = self.state_file_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let persisted = PersistedState {
            settings: self.settings.clone(),
            adblock: self.adblock.clone(),
            account: self.account.clone(),
            history: self.history.clone(),
            bookmarks: self.bookmarks.clone(),
            downloads: self.downloads.clone(),
            shortcuts: self.shortcuts.clone(),
            recent_tabs: self.recent_tabs.clone(),
            saved_passwords: self.saved_passwords.clone(),
            saved_payments: self.saved_payments.clone(),
            saved_addresses: self.saved_addresses.clone(),
            fire_points: self.fire_points,
        };
        if let Ok(json) = serde_json::to_string_pretty(&persisted) {
            let _ = fs::write(&path, json);
        }
    }

    fn load_persisted(&mut self) {
        let path = self.state_file_path();
        if !Path::new(&path).exists() {
            return;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            return;
        };
        if let Ok(p) = serde_json::from_str::<PersistedState>(&raw) {
            self.settings = p.settings;
            self.adblock = p.adblock;
            self.account = p.account;
            self.history = p.history;
            self.bookmarks = p.bookmarks;
            self.downloads = p.downloads;
            if !p.shortcuts.is_empty() {
                self.shortcuts = p.shortcuts;
            }
            self.recent_tabs = p.recent_tabs;
            self.saved_passwords = p.saved_passwords;
            self.saved_payments = p.saved_payments;
            self.saved_addresses = p.saved_addresses;
            self.fire_points = p.fire_points;
        }
    }
}

fn default_shortcuts() -> Vec<ShortcutEntry> {
    vec![
        ShortcutEntry {
            title: "Google".to_string(),
            url: "https://www.google.com/?gbv=1".to_string(),
        },
        ShortcutEntry {
            title: "Brave".to_string(),
            url: "https://search.brave.com".to_string(),
        },
        ShortcutEntry {
            title: "Bing".to_string(),
            url: "https://www.bing.com".to_string(),
        },
        ShortcutEntry {
            title: "GitHub".to_string(),
            url: "https://github.com/ngocnam2006/FireBrowser".to_string(),
        },
    ]
}

fn default_home_html(incognito: bool) -> String {
    if incognito {
        "<html><head><title>Thẻ ẩn danh</title></head><body><h1>Chế độ ẩn danh FireBrowser</h1><p>Lịch sử duyệt web trên thẻ này sẽ không được lưu lại.</p></body></html>".to_string()
    } else {
        "<html><head><title>FireBrowser</title></head><body><h1>FireBrowser Beta v0.0.1</h1><p>Trình duyệt mã nguồn mở 100% Rust (Apache-2.0) tích hợp sẵn chặn quảng cáo và tìm kiếm Google, Brave, Bing.</p><a href=\"https://www.google.com\">Google Search</a><a href=\"https://search.brave.com\">Brave Search</a><a href=\"https://www.bing.com\">Bing Search</a></body></html>".to_string()
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(40)
        .collect();
    if cleaned.is_empty() {
        "firebrowser_page".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_urls_and_all_three_search_engines() {
        let dir = std::env::temp_dir().join("firebrowser_test_core");
        let mut state = BrowserState::new(dir);

        assert_eq!(
            state.resolve_omnibox_input("rust-lang.org"),
            "https://rust-lang.org"
        );
        assert!(state
            .resolve_omnibox_input("rust android")
            .starts_with("https://www.google.com/search?"));

        state.settings.search_engine = SearchEngine::Brave;
        assert!(state
            .resolve_omnibox_input("rust android")
            .starts_with("https://search.brave.com/search?q="));

        state.settings.search_engine = SearchEngine::Bing;
        assert!(state
            .resolve_omnibox_input("rust android")
            .starts_with("https://www.bing.com/search?q="));
    }

    #[test]
    fn settings_contains_all_required_sections_and_filters() {
        let dir = std::env::temp_dir().join("firebrowser_test_settings");
        let mut state = BrowserState::new(dir);
        let all = state.settings_items();
        assert_eq!(all.len(), 23);

        state.settings_search_query = "quảng cáo".to_string();
        let filtered = state.settings_items();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, SettingsItemId::AdBlock);
    }

    #[test]
    fn menu_saves_offline_and_pdf() {
        let dir = std::env::temp_dir().join("firebrowser_test_save");
        let _ = fs::remove_dir_all(&dir);
        let mut state = BrowserState::new(dir.clone());
        state.execute_menu_action(MenuAction::SaveOffline);
        state.execute_menu_action(MenuAction::SavePdf);
        assert_eq!(state.downloads.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
