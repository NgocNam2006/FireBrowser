use fire_core::{ActiveView, BrowserState, MenuAction, SettingsItemId, SettingsSection};
use fire_style::{build_display_list, DisplayItem, RgbaColor};
use fontdue::{Font, FontSettings};
use std::fs;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    ToggleAdBlock,
    CycleSearchEngine,
    FocusOmnibox,
    OpenTabSwitcher,
    OpenMenu,
    CloseOverlay,
    Back,
    OpenUrl(String),
    Menu(MenuAction),
    SettingsItem(SettingsItemId),
    GoogleSignIn,
    FocusSettingsSearch,
    SelectTab(usize),
    CloseTab(usize),
    NewTab(bool),
    UnlockPinDigit(char),
    UnlockPinClear,
}

#[derive(Debug, Clone)]
pub struct HitRegion {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub action: UiAction,
}

impl HitRegion {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

pub struct FrameOutput {
    pub hit_regions: Vec<HitRegion>,
    pub content_height: f32,
}

pub struct Renderer {
    font: Option<Font>,
    pub pixmap: Pixmap,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let pixmap = Pixmap::new(w, h).expect("allocate pixmap");
        let font = load_system_font();
        Self { font, pixmap }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.pixmap.width() != w || self.pixmap.height() != h {
            if let Some(p) = Pixmap::new(w, h) {
                self.pixmap = p;
            }
        }
    }

    pub fn render(&mut self, state: &BrowserState) -> FrameOutput {
        let w = self.pixmap.width() as f32;
        let h = self.pixmap.height() as f32;
        let dark = state.settings.dark_mode;

        let bg = if dark {
            Color::from_rgba8(20, 22, 24, 255)
        } else {
            Color::from_rgba8(248, 249, 250, 255)
        };
        self.pixmap.fill(bg);

        let mut hits = Vec::new();
        let mut content_height = h;

        match state.active_view {
            ActiveView::Browser => {
                content_height = self.draw_browser_view(state, w, h, dark, &mut hits);
            }
            ActiveView::MenuSheet => {
                let _ = self.draw_browser_view(state, w, h, dark, &mut Vec::new());
                self.draw_menu_sheet(state, w, h, &mut hits);
            }
            ActiveView::Settings => {
                content_height = self.draw_settings_view(state, w, h, &mut hits);
            }
            ActiveView::History => {
                self.draw_list_screen(
                    "Lịch sử",
                    &state
                        .history
                        .iter()
                        .map(|e| (e.title.clone(), e.url.clone()))
                        .collect::<Vec<_>>(),
                    w,
                    h,
                    &mut hits,
                );
            }
            ActiveView::Bookmarks => {
                self.draw_list_screen(
                    "Dấu trang",
                    &state
                        .bookmarks
                        .iter()
                        .map(|e| (e.title.clone(), e.url.clone()))
                        .collect::<Vec<_>>(),
                    w,
                    h,
                    &mut hits,
                );
            }
            ActiveView::Downloads => {
                let items: Vec<(String, String)> = state
                    .downloads
                    .iter()
                    .map(|d| {
                        (
                            d.filename.clone(),
                            format!("{} bytes • {}", d.bytes, d.path),
                        )
                    })
                    .collect();
                self.draw_list_screen("Tệp đã tải về", &items, w, h, &mut hits);
            }
            ActiveView::RecentTabs => {
                let items: Vec<(String, String)> = state
                    .recent_tabs
                    .iter()
                    .map(|t| (t.title.clone(), t.url.clone()))
                    .collect();
                self.draw_list_screen("Thẻ gần đây", &items, w, h, &mut hits);
            }
            ActiveView::TabSwitcher => {
                self.draw_tab_switcher(state, w, h, &mut hits);
            }
            ActiveView::LockScreen => {
                self.draw_lock_screen(state, w, h, &mut hits);
            }
        }

        if let Some(ref banner) = state.status_banner {
            let bh = 44.0;
            let by = h - bh - 14.0;
            self.fill_rounded_rect(
                16.0,
                by,
                w - 32.0,
                bh,
                12.0,
                RgbaColor::rgba(32, 36, 40, 240),
            );
            self.draw_text(banner, 28.0, by + 13.0, 14.0, RgbaColor::rgb(112, 224, 132));
        }

        FrameOutput {
            hit_regions: hits,
            content_height,
        }
    }

    fn draw_browser_view(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dark: bool,
        hits: &mut Vec<HitRegion>,
    ) -> f32 {
        let top_bar_h = if state.fullscreen { 0.0 } else { 68.0 };

        if !state.fullscreen {
            let bar_bg = if dark {
                RgbaColor::rgb(28, 30, 34)
            } else {
                RgbaColor::rgb(236, 238, 241)
            };
            self.fill_rect(0.0, 0.0, w, top_bar_h, bar_bg);

            // Top-left AdBlock Shield button right next to URL/Search bar
            let ab_x = 10.0;
            let ab_y = 12.0;
            let ab_w = 54.0;
            let ab_h = 44.0;
            let ab_bg = if state.adblock.enabled {
                RgbaColor::rgb(34, 139, 76)
            } else {
                RgbaColor::rgb(72, 76, 82)
            };
            self.fill_rounded_rect(ab_x, ab_y, ab_w, ab_h, 12.0, ab_bg);
            let ab_label = if state.adblock.enabled {
                format!("AD {}", state.adblock.blocked_count.min(99))
            } else {
                "OFF".to_string()
            };
            self.draw_text(
                &ab_label,
                ab_x + 7.0,
                ab_y + 14.0,
                12.0,
                RgbaColor::rgb(255, 255, 255),
            );
            hits.push(HitRegion {
                x: ab_x,
                y: ab_y,
                w: ab_w,
                h: ab_h,
                action: UiAction::ToggleAdBlock,
            });

            // Search engine badge + Omnibox URL/Search bar
            let menu_w = 42.0;
            let tab_w = 42.0;
            let engine_w = 38.0;
            let omni_x = ab_x + ab_w + 8.0;
            let omni_w = (w - omni_x - tab_w - menu_w - 26.0).max(110.0);
            let omni_bg = if dark {
                RgbaColor::rgb(44, 47, 52)
            } else {
                RgbaColor::rgb(255, 255, 255)
            };
            self.fill_rounded_rect(omni_x, ab_y, omni_w, ab_h, 22.0, omni_bg);

            // Search Engine badge inside left of omnibox (Google / Brave / Bing)
            self.fill_rounded_rect(
                omni_x + 5.0,
                ab_y + 6.0,
                engine_w - 6.0,
                ab_h - 12.0,
                14.0,
                RgbaColor::rgb(52, 168, 83),
            );
            self.draw_text(
                state.settings.search_engine.short_badge(),
                omni_x + 13.0,
                ab_y + 14.0,
                13.0,
                RgbaColor::rgb(255, 255, 255),
            );
            hits.push(HitRegion {
                x: omni_x + 4.0,
                y: ab_y + 4.0,
                w: engine_w,
                h: ab_h - 8.0,
                action: UiAction::CycleSearchEngine,
            });

            let omni_display = if state.omnibox_focused {
                format!("{}|", state.omnibox_text)
            } else if !state.omnibox_text.is_empty() {
                state.omnibox_text.clone()
            } else {
                format!(
                    "Tìm với {} hoặc nhập URL",
                    state.settings.search_engine.name()
                )
            };
            let omni_text_color = if dark {
                RgbaColor::rgb(230, 232, 235)
            } else {
                RgbaColor::rgb(32, 33, 36)
            };
            self.draw_text(
                &truncate_chars(&omni_display, 28),
                omni_x + engine_w + 8.0,
                ab_y + 14.0,
                14.0,
                omni_text_color,
            );
            hits.push(HitRegion {
                x: omni_x + engine_w + 4.0,
                y: ab_y,
                w: (omni_w - engine_w - 4.0).max(40.0),
                h: ab_h,
                action: UiAction::FocusOmnibox,
            });

            // Tabs count button
            let tab_x = omni_x + omni_w + 8.0;
            self.fill_rounded_rect(tab_x, ab_y + 4.0, tab_w - 4.0, ab_h - 8.0, 10.0, omni_bg);
            self.draw_text(
                &format!("{}", state.tabs.len()),
                tab_x + 13.0,
                ab_y + 14.0,
                14.0,
                omni_text_color,
            );
            hits.push(HitRegion {
                x: tab_x,
                y: ab_y,
                w: tab_w,
                h: ab_h,
                action: UiAction::OpenTabSwitcher,
            });

            // Menu button (3 dots)
            let menu_x = tab_x + tab_w + 4.0;
            self.fill_rounded_rect(menu_x, ab_y + 4.0, menu_w - 6.0, ab_h - 8.0, 10.0, omni_bg);
            self.draw_text("...", menu_x + 9.0, ab_y + 13.0, 16.0, omni_text_color);
            hits.push(HitRegion {
                x: menu_x,
                y: ab_y,
                w: menu_w,
                h: ab_h,
                action: UiAction::OpenMenu,
            });
        }

        // Render active page content
        let tab = state.current_tab();
        let display_list = if tab.reader_mode {
            let article = tab.document.extract_reader_mode();
            let mut reader_html = format!("<h1>{}</h1>", article.title);
            for p in &article.paragraphs {
                reader_html.push_str(&format!("<p>{p}</p>"));
            }
            let rdoc = fire_dom::HtmlDocument::parse(&reader_html, false);
            build_display_list(
                &rdoc.root,
                &fire_style::Stylesheet::default(),
                w,
                dark,
                state.settings.font_scale * 1.1,
                Some(&tab.find_query),
            )
        } else {
            build_display_list(
                &tab.document.root,
                &tab.stylesheet,
                w,
                dark,
                state.settings.font_scale,
                Some(&tab.find_query),
            )
        };

        let scroll_y = tab.scroll_y;
        for item in &display_list.items {
            match item {
                DisplayItem::Rect {
                    x,
                    y,
                    w: rw,
                    h: rh,
                    color,
                    radius,
                } => {
                    let sy = top_bar_h + *y - scroll_y;
                    if sy + *rh >= top_bar_h && sy <= h {
                        self.fill_rounded_rect(*x, sy, *rw, *rh, *radius, *color);
                    }
                }
                DisplayItem::Text {
                    x,
                    y,
                    text,
                    font_size,
                    color,
                    ..
                } => {
                    let sy = top_bar_h + *y - scroll_y;
                    if sy + *font_size >= top_bar_h && sy <= h {
                        self.draw_text(text, *x, sy, *font_size, *color);
                    }
                }
            }
        }

        for link in &display_list.link_hitboxes {
            let sy = top_bar_h + link.y - scroll_y;
            if sy + link.h >= top_bar_h && sy <= h {
                hits.push(HitRegion {
                    x: link.x,
                    y: sy,
                    w: link.w,
                    h: link.h,
                    action: UiAction::OpenUrl(link.href.clone()),
                });
            }
        }

        display_list.content_height
    }

    fn draw_menu_sheet(&mut self, state: &BrowserState, w: f32, h: f32, hits: &mut Vec<HitRegion>) {
        // Scrim overlay
        self.fill_rect(0.0, 0.0, w, h, RgbaColor::rgba(0, 0, 0, 140));

        let sheet_top = (h * 0.08).max(40.0);
        let sheet_h = h - sheet_top;
        self.fill_rounded_rect(
            0.0,
            sheet_top,
            w,
            sheet_h + 24.0,
            22.0,
            RgbaColor::rgb(34, 36, 38),
        );

        // Handle pill
        self.fill_rounded_rect(
            w * 0.5 - 24.0,
            sheet_top + 10.0,
            48.0,
            4.0,
            2.0,
            RgbaColor::rgb(96, 100, 104),
        );

        // Horizontal quick action strip (matching screenshots)
        let quick_items: &[(&str, MenuAction)] = &[
            ("Lịch sử", MenuAction::History),
            ("Tải về", MenuAction::Downloads),
            ("Dấu trang", MenuAction::Bookmarks),
            ("Xóa lịch sử", MenuAction::ClearHistory),
            ("Thẻ gần đây", MenuAction::RecentTabs),
            ("Chế độ tối", MenuAction::ToggleDarkMode),
            ("Khóa app", MenuAction::BrowserLock),
            ("Fire Points", MenuAction::FirePoints),
            ("Quét QR", MenuAction::QrScan),
            ("Có gì mới?", MenuAction::WhatsNew),
            ("Trợ giúp", MenuAction::HelpFeedback),
        ];

        let strip_y = sheet_top + 26.0;
        let item_w = 78.0;
        for (idx, (label, action)) in quick_items.iter().enumerate() {
            let ix = 16.0 + (idx as f32) * item_w - state.menu_strip_scroll_x;
            if ix + 64.0 < 0.0 || ix > w {
                continue;
            }
            self.fill_rounded_rect(ix, strip_y, 56.0, 56.0, 14.0, RgbaColor::rgb(52, 55, 58));
            self.fill_rounded_rect(
                ix + 16.0,
                strip_y + 16.0,
                24.0,
                24.0,
                6.0,
                RgbaColor::rgb(52, 199, 89),
            );
            self.draw_text(
                &truncate_chars(label, 10),
                ix - 2.0,
                strip_y + 62.0,
                11.0,
                RgbaColor::rgb(232, 234, 237),
            );
            hits.push(HitRegion {
                x: ix,
                y: strip_y,
                w: 64.0,
                h: 78.0,
                action: UiAction::Menu(*action),
            });
        }

        // 2x2 Primary Grid
        let grid_y = strip_y + 92.0;
        let col_w = (w - 44.0) * 0.5;
        let btn_h = 52.0;
        let grid_buttons = [
            (0, 0, "+ Thẻ mới", MenuAction::NewTab),
            (1, 0, "Thẻ ẩn danh mới", MenuAction::NewIncognitoTab),
            (0, 1, "Đánh dấu trang này", MenuAction::BookmarkThisPage),
            (1, 1, "Dịch...", MenuAction::Translate),
        ];
        for (col, row, label, action) in grid_buttons {
            let bx = 16.0 + (col as f32) * (col_w + 12.0);
            let by = grid_y + (row as f32) * (btn_h + 10.0);
            self.fill_rounded_rect(bx, by, col_w, btn_h, 14.0, RgbaColor::rgb(56, 59, 62));
            self.draw_text(
                label,
                bx + 14.0,
                by + 18.0,
                14.0,
                RgbaColor::rgb(238, 240, 242),
            );
            hits.push(HitRegion {
                x: bx,
                y: by,
                w: col_w,
                h: btn_h,
                action: UiAction::Menu(action),
            });
        }

        // Middle grouped card
        let mid_y = grid_y + (btn_h + 10.0) * 2.0 + 10.0;
        let row_h = 44.0;
        let mid_items = [
            (
                "Xem bản máy tính",
                MenuAction::ToggleDesktopSite,
                Some(state.current_tab().desktop_mode),
            ),
            ("Xem toàn màn hình", MenuAction::ToggleFullscreen, None),
            ("Chế độ đọc", MenuAction::ToggleReaderMode, None),
            ("Chia sẻ...", MenuAction::Share, None),
            ("Tìm trong trang...", MenuAction::FindInPage, None),
        ];
        self.fill_rounded_rect(
            16.0,
            mid_y,
            w - 32.0,
            row_h * mid_items.len() as f32,
            16.0,
            RgbaColor::rgb(50, 53, 56),
        );
        for (i, (label, action, checkbox)) in mid_items.iter().enumerate() {
            let ry = mid_y + (i as f32) * row_h;
            if i > 0 {
                self.fill_rect(28.0, ry, w - 56.0, 1.0, RgbaColor::rgb(64, 67, 70));
            }
            self.draw_text(label, 34.0, ry + 14.0, 14.0, RgbaColor::rgb(225, 228, 231));
            if let Some(checked) = checkbox {
                let cx = w - 52.0;
                let cy = ry + 12.0;
                let c_color = if *checked {
                    RgbaColor::rgb(52, 199, 89)
                } else {
                    RgbaColor::rgb(96, 100, 105)
                };
                self.fill_rounded_rect(cx, cy, 20.0, 20.0, 4.0, c_color);
            }
            hits.push(HitRegion {
                x: 16.0,
                y: ry,
                w: w - 32.0,
                h: row_h,
                action: UiAction::Menu(*action),
            });
        }

        // Bottom grouped card
        let bot_group_y = mid_y + row_h * mid_items.len() as f32 + 12.0;
        let bot_items = [
            ("Lưu trang dạng offline", MenuAction::SaveOffline),
            ("Lưu dưới dạng PDF", MenuAction::SavePdf),
            ("Thêm vào màn hình chính", MenuAction::AddToHomeScreen),
            ("Ghim vào phần lối tắt", MenuAction::PinToShortcuts),
        ];
        self.fill_rounded_rect(
            16.0,
            bot_group_y,
            w - 32.0,
            row_h * bot_items.len() as f32,
            16.0,
            RgbaColor::rgb(50, 53, 56),
        );
        for (i, (label, action)) in bot_items.iter().enumerate() {
            let ry = bot_group_y + (i as f32) * row_h;
            if i > 0 {
                self.fill_rect(28.0, ry, w - 56.0, 1.0, RgbaColor::rgb(64, 67, 70));
            }
            self.draw_text(label, 34.0, ry + 14.0, 14.0, RgbaColor::rgb(225, 228, 231));
            hits.push(HitRegion {
                x: 16.0,
                y: ry,
                w: w - 32.0,
                h: row_h,
                action: UiAction::Menu(*action),
            });
        }

        // Bottom bar: Cài đặt | Power | Collapse
        let footer_h = 56.0;
        let footer_y = h - footer_h;
        self.fill_rect(0.0, footer_y, w, footer_h, RgbaColor::rgb(28, 30, 32));
        self.fill_rect(0.0, footer_y, w, 1.0, RgbaColor::rgb(58, 61, 64));

        self.draw_text(
            "Cài đặt",
            24.0,
            footer_y + 18.0,
            15.0,
            RgbaColor::rgb(240, 242, 245),
        );
        hits.push(HitRegion {
            x: 0.0,
            y: footer_y,
            w: w * 0.35,
            h: footer_h,
            action: UiAction::Menu(MenuAction::OpenSettings),
        });

        self.draw_text(
            "Thoát",
            w * 0.5 - 20.0,
            footer_y + 18.0,
            15.0,
            RgbaColor::rgb(240, 242, 245),
        );
        hits.push(HitRegion {
            x: w * 0.35,
            y: footer_y,
            w: w * 0.30,
            h: footer_h,
            action: UiAction::Menu(MenuAction::ExitApp),
        });

        self.draw_text(
            "v",
            w - 36.0,
            footer_y + 18.0,
            16.0,
            RgbaColor::rgb(240, 242, 245),
        );
        hits.push(HitRegion {
            x: w * 0.65,
            y: footer_y,
            w: w * 0.35,
            h: footer_h,
            action: UiAction::Menu(MenuAction::CloseMenu),
        });
    }

    fn draw_settings_view(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        hits: &mut Vec<HitRegion>,
    ) -> f32 {
        self.pixmap.fill(Color::from_rgba8(24, 26, 28, 255));

        // Header
        let header_h = 114.0;
        self.fill_rect(0.0, 0.0, w, header_h, RgbaColor::rgb(24, 26, 28));
        self.draw_text("<-", 18.0, 18.0, 18.0, RgbaColor::rgb(240, 242, 245));
        hits.push(HitRegion {
            x: 0.0,
            y: 0.0,
            w: 64.0,
            h: 52.0,
            action: UiAction::CloseOverlay,
        });
        self.draw_text("Cài đặt", 62.0, 18.0, 20.0, RgbaColor::rgb(245, 247, 250));

        // Search bar ("Tìm chế độ cài đặt")
        self.fill_rounded_rect(16.0, 56.0, w - 32.0, 44.0, 22.0, RgbaColor::rgb(42, 45, 48));
        let search_label = if state.settings_search_query.is_empty() {
            "Tìm chế độ cài đặt".to_string()
        } else {
            state.settings_search_query.clone()
        };
        self.draw_text(
            &search_label,
            34.0,
            70.0,
            14.0,
            RgbaColor::rgb(190, 195, 200),
        );
        hits.push(HitRegion {
            x: 16.0,
            y: 56.0,
            w: w - 32.0,
            h: 44.0,
            action: UiAction::FocusSettingsSearch,
        });

        let mut y = header_h + 10.0 - state.settings_scroll_y;

        // Google Account Sign-In Card
        if state.settings_search_query.trim().is_empty() {
            let card_h = 136.0;
            if y + card_h >= header_h && y <= h {
                self.fill_rounded_rect(16.0, y, w - 32.0, card_h, 18.0, RgbaColor::rgb(38, 41, 44));
                let title = if state.account.signed_in {
                    state.account.email.as_str()
                } else {
                    "Đăng nhập vào FireBrowser"
                };
                self.draw_text(title, 32.0, y + 18.0, 16.0, RgbaColor::rgb(245, 247, 250));
                self.draw_text(
                    "Đăng nhập Google để đồng bộ dấu trang, lịch sử, cài đặt.",
                    32.0,
                    y + 44.0,
                    12.5,
                    RgbaColor::rgb(176, 182, 188),
                );
                let btn_y = y + 78.0;
                self.fill_rounded_rect(
                    32.0,
                    btn_y,
                    w - 64.0,
                    42.0,
                    21.0,
                    RgbaColor::rgb(78, 191, 108),
                );
                self.draw_text(
                    if state.account.signed_in {
                        "Đã đăng nhập Google"
                    } else {
                        "Đăng nhập bằng Google"
                    },
                    w * 0.5 - 82.0,
                    btn_y + 13.0,
                    14.0,
                    RgbaColor::rgb(255, 255, 255),
                );
                hits.push(HitRegion {
                    x: 32.0,
                    y: btn_y,
                    w: w - 64.0,
                    h: 42.0,
                    action: UiAction::GoogleSignIn,
                });
            }
            y += card_h + 18.0;
        }

        // Grouped settings items
        let items = state.settings_items();
        let sections = [
            SettingsSection::Display,
            SettingsSection::PrivacySecurity,
            SettingsSection::Browser,
            SettingsSection::Other,
        ];
        for sec in sections {
            let sec_items: Vec<_> = items.iter().filter(|it| it.section == sec).collect();
            if sec_items.is_empty() {
                continue;
            }
            if y + 26.0 >= header_h && y <= h {
                self.draw_text(sec.title(), 22.0, y, 14.0, RgbaColor::rgb(180, 186, 192));
            }
            y += 28.0;

            let row_h = 56.0;
            let group_h = row_h * sec_items.len() as f32;
            if y + group_h >= header_h && y <= h {
                self.fill_rounded_rect(
                    16.0,
                    y,
                    w - 32.0,
                    group_h,
                    16.0,
                    RgbaColor::rgb(38, 41, 44),
                );
            }
            for (idx, item) in sec_items.iter().enumerate() {
                let ry = y + (idx as f32) * row_h;
                if ry + row_h >= header_h && ry <= h {
                    if idx > 0 {
                        self.fill_rect(28.0, ry, w - 56.0, 1.0, RgbaColor::rgb(52, 55, 58));
                    }
                    self.draw_text(
                        item.title,
                        34.0,
                        ry + 12.0,
                        14.5,
                        RgbaColor::rgb(238, 240, 242),
                    );
                    if let Some(ref sub) = item.subtitle {
                        self.draw_text(sub, 34.0, ry + 33.0, 12.0, RgbaColor::rgb(154, 160, 166));
                    }
                    hits.push(HitRegion {
                        x: 16.0,
                        y: ry,
                        w: w - 32.0,
                        h: row_h,
                        action: UiAction::SettingsItem(item.id),
                    });
                }
            }
            y += group_h + 20.0;
        }

        y + state.settings_scroll_y
    }

    fn draw_list_screen(
        &mut self,
        title: &str,
        entries: &[(String, String)],
        w: f32,
        h: f32,
        hits: &mut Vec<HitRegion>,
    ) {
        self.pixmap.fill(Color::from_rgba8(24, 26, 28, 255));
        self.draw_text("<-", 18.0, 18.0, 18.0, RgbaColor::rgb(240, 242, 245));
        hits.push(HitRegion {
            x: 0.0,
            y: 0.0,
            w: 64.0,
            h: 52.0,
            action: UiAction::CloseOverlay,
        });
        self.draw_text(title, 62.0, 18.0, 20.0, RgbaColor::rgb(245, 247, 250));

        if entries.is_empty() {
            self.draw_text(
                "Chưa có dữ liệu.",
                24.0,
                82.0,
                15.0,
                RgbaColor::rgb(160, 166, 172),
            );
            return;
        }

        let mut y = 68.0;
        for (name, detail) in entries.iter().take(12) {
            if y + 58.0 > h {
                break;
            }
            self.fill_rounded_rect(16.0, y, w - 32.0, 54.0, 12.0, RgbaColor::rgb(38, 41, 44));
            self.draw_text(
                &truncate_chars(name, 34),
                28.0,
                y + 10.0,
                14.0,
                RgbaColor::rgb(240, 242, 245),
            );
            self.draw_text(
                &truncate_chars(detail, 42),
                28.0,
                y + 30.0,
                11.5,
                RgbaColor::rgb(154, 160, 166),
            );
            if detail.starts_with("http") {
                hits.push(HitRegion {
                    x: 16.0,
                    y,
                    w: w - 32.0,
                    h: 54.0,
                    action: UiAction::OpenUrl(detail.clone()),
                });
            }
            y += 62.0;
        }
    }

    fn draw_tab_switcher(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        hits: &mut Vec<HitRegion>,
    ) {
        self.pixmap.fill(Color::from_rgba8(24, 26, 28, 255));
        self.draw_text("<-", 18.0, 18.0, 18.0, RgbaColor::rgb(240, 242, 245));
        hits.push(HitRegion {
            x: 0.0,
            y: 0.0,
            w: 64.0,
            h: 52.0,
            action: UiAction::CloseOverlay,
        });
        self.draw_text(
            &format!("Thẻ đang mở ({})", state.tabs.len()),
            62.0,
            18.0,
            19.0,
            RgbaColor::rgb(245, 247, 250),
        );

        let mut y = 68.0;
        for (idx, tab) in state.tabs.iter().enumerate() {
            if y + 60.0 > h - 72.0 {
                break;
            }
            let bg = if idx == state.active_tab {
                RgbaColor::rgb(46, 82, 58)
            } else {
                RgbaColor::rgb(40, 43, 46)
            };
            self.fill_rounded_rect(16.0, y, w - 32.0, 54.0, 14.0, bg);
            let prefix = if tab.incognito { "[Ẩn danh] " } else { "" };
            self.draw_text(
                &truncate_chars(&format!("{prefix}{}", tab.title), 30),
                28.0,
                y + 10.0,
                14.0,
                RgbaColor::rgb(245, 247, 250),
            );
            self.draw_text(
                &truncate_chars(&tab.url, 36),
                28.0,
                y + 30.0,
                11.5,
                RgbaColor::rgb(176, 182, 188),
            );
            hits.push(HitRegion {
                x: 16.0,
                y,
                w: w - 82.0,
                h: 54.0,
                action: UiAction::SelectTab(idx),
            });
            self.draw_text("X", w - 44.0, y + 18.0, 15.0, RgbaColor::rgb(234, 90, 80));
            hits.push(HitRegion {
                x: w - 62.0,
                y,
                w: 46.0,
                h: 54.0,
                action: UiAction::CloseTab(idx),
            });
            y += 62.0;
        }

        let by = h - 62.0;
        let half = (w - 44.0) * 0.5;
        self.fill_rounded_rect(16.0, by, half, 46.0, 14.0, RgbaColor::rgb(52, 168, 83));
        self.draw_text(
            "+ Thẻ mới",
            36.0,
            by + 15.0,
            14.0,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: 16.0,
            y: by,
            w: half,
            h: 46.0,
            action: UiAction::NewTab(false),
        });

        self.fill_rounded_rect(
            28.0 + half,
            by,
            half,
            46.0,
            14.0,
            RgbaColor::rgb(64, 68, 74),
        );
        self.draw_text(
            "+ Ẩn danh",
            48.0 + half,
            by + 15.0,
            14.0,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: 28.0 + half,
            y: by,
            w: half,
            h: 46.0,
            action: UiAction::NewTab(true),
        });
    }

    fn draw_lock_screen(
        &mut self,
        state: &BrowserState,
        w: f32,
        _h: f32,
        hits: &mut Vec<HitRegion>,
    ) {
        self.pixmap.fill(Color::from_rgba8(18, 20, 22, 255));
        self.draw_text(
            "Khóa trình duyệt FireBrowser",
            36.0,
            80.0,
            20.0,
            RgbaColor::rgb(245, 247, 250),
        );
        let masked: String = "*".repeat(state.lock_pin_input.len());
        self.draw_text(
            &format!("PIN: {masked}"),
            36.0,
            120.0,
            18.0,
            RgbaColor::rgb(78, 191, 108),
        );

        let keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];
        for (i, digit) in keys.iter().enumerate() {
            let col = (i % 3) as f32;
            let row = (i / 3) as f32;
            let kx = 48.0 + col * 90.0;
            let ky = 180.0 + row * 72.0;
            self.fill_rounded_rect(kx, ky, 72.0, 56.0, 14.0, RgbaColor::rgb(44, 48, 52));
            self.draw_text(
                &digit.to_string(),
                kx + 30.0,
                ky + 18.0,
                18.0,
                RgbaColor::rgb(255, 255, 255),
            );
            hits.push(HitRegion {
                x: kx,
                y: ky,
                w: 72.0,
                h: 56.0,
                action: UiAction::UnlockPinDigit(*digit),
            });
        }
        let cx = 48.0 + 90.0;
        let cy = 180.0 + 3.0 * 72.0;
        self.fill_rounded_rect(cx, cy, 162.0, 56.0, 14.0, RgbaColor::rgb(120, 48, 48));
        self.draw_text(
            "Xóa PIN",
            cx + 44.0,
            cy + 18.0,
            16.0,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: cx,
            y: cy,
            w: 162.0,
            h: 56.0,
            action: UiAction::UnlockPinClear,
        });
        let _ = w;
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: RgbaColor) {
        let Some(rect) = Rect::from_xywh(x, y, w.max(0.1), h.max(0.1)) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color_rgba8(color.r, color.g, color.b, color.a);
        self.pixmap
            .fill_rect(rect, &paint, Transform::identity(), None);
    }

    fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: RgbaColor) {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.line_to(x + w - r, y);
        pb.quad_to(x + w, y, x + w, y + r);
        pb.line_to(x + w, y + h - r);
        pb.quad_to(x + w, y + h, x + w - r, y + h);
        pb.line_to(x + r, y + h);
        pb.quad_to(x, y + h, x, y + h - r);
        pb.line_to(x, y + r);
        pb.quad_to(x, y, x + r, y);
        pb.close();

        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(color.r, color.g, color.b, color.a);
            paint.anti_alias = true;
            self.pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, px: f32, color: RgbaColor) {
        let Some(ref font) = self.font else {
            return;
        };
        let pw = self.pixmap.width() as i32;
        let ph = self.pixmap.height() as i32;
        let data = self.pixmap.data_mut();

        let mut cursor_x = x;
        let baseline_y = y + px * 0.85;

        for ch in text.chars() {
            let (metrics, bitmap) = font.rasterize(ch, px);
            let gx0 = cursor_x.round() as i32 + metrics.xmin;
            let gy0 = baseline_y.round() as i32 - metrics.height as i32 - metrics.ymin;

            for row in 0..metrics.height {
                let py = gy0 + row as i32;
                if py < 0 || py >= ph {
                    continue;
                }
                for col in 0..metrics.width {
                    let px_i = gx0 + col as i32;
                    if px_i < 0 || px_i >= pw {
                        continue;
                    }
                    let cov = bitmap[row * metrics.width + col] as u32;
                    if cov == 0 {
                        continue;
                    }
                    let alpha = (cov * color.a as u32) / 255;
                    let idx = ((py * pw + px_i) * 4) as usize;
                    let inv = 255 - alpha;
                    data[idx] = ((color.r as u32 * alpha + data[idx] as u32 * inv) / 255) as u8;
                    data[idx + 1] =
                        ((color.g as u32 * alpha + data[idx + 1] as u32 * inv) / 255) as u8;
                    data[idx + 2] =
                        ((color.b as u32 * alpha + data[idx + 2] as u32 * inv) / 255) as u8;
                    data[idx + 3] = 255;
                }
            }
            cursor_x += metrics.advance_width;
        }
    }
}

fn load_system_font() -> Option<Font> {
    let candidates = [
        "/system/fonts/Roboto-Regular.ttf",
        "/system/fonts/NotoSans-Regular.ttf",
        "/system/fonts/DroidSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                return Some(font);
            }
        }
    }
    None
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_browser_menu_and_settings_frames_with_hit_regions() {
        let dir = std::env::temp_dir().join("firebrowser_test_render");
        let mut state = BrowserState::new(dir);
        let mut renderer = Renderer::new(360, 780);

        let browser_frame = renderer.render(&state);
        assert!(browser_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::ToggleAdBlock));
        assert!(browser_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::CycleSearchEngine));

        state.active_view = ActiveView::MenuSheet;
        let menu_frame = renderer.render(&state);
        assert!(menu_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::Menu(MenuAction::OpenSettings)));

        state.active_view = ActiveView::Settings;
        let settings_frame = renderer.render(&state);
        assert!(settings_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::GoogleSignIn));
    }
}
