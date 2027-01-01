use fire_core::{
    ActiveView, BrowserState, MenuAction, SearchEngine, SettingsItemId, SettingsSection,
};
use fire_style::{build_display_list_with_images, DisplayItem, DisplayList, RgbaColor};
use fontdue::{Font, FontSettings, Metrics};
use std::collections::HashMap;
use std::fs;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    OnboardingNext,
    OnboardingFinish,
    SelectSearchEngine(SearchEngine),
    ToggleAdBlock,
    CycleSearchEngine,
    FocusOmnibox,
    ClearOmnibox,
    SubmitOmnibox,
    OpenTabSwitcher,
    OpenMenu,
    CloseOverlay,
    Back,
    Forward,
    Reload,
    GoHome,
    OpenUrl(String),
    SelectSuggestion(String),
    AddQuickShortcut,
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

#[derive(Clone, Copy)]
struct Theme {
    bg: RgbaColor,
    surface: RgbaColor,
    surface_alt: RgbaColor,
    card: RgbaColor,
    border: RgbaColor,
    text_primary: RgbaColor,
    text_secondary: RgbaColor,
    accent: RgbaColor,
    accent_soft: RgbaColor,
    green: RgbaColor,
    shadow: RgbaColor,
}

impl Theme {
    fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                bg: RgbaColor::rgb(20, 22, 26),
                surface: RgbaColor::rgb(30, 33, 38),
                surface_alt: RgbaColor::rgb(42, 46, 52),
                card: RgbaColor::rgb(34, 37, 43),
                border: RgbaColor::rgb(58, 63, 72),
                text_primary: RgbaColor::rgb(242, 244, 248),
                text_secondary: RgbaColor::rgb(165, 172, 182),
                accent: RgbaColor::rgb(244, 98, 42),
                accent_soft: RgbaColor::rgba(244, 98, 42, 42),
                green: RgbaColor::rgb(52, 199, 89),
                shadow: RgbaColor::rgba(0, 0, 0, 90),
            }
        } else {
            Self {
                bg: RgbaColor::rgb(250, 246, 244),
                surface: RgbaColor::rgb(255, 255, 255),
                surface_alt: RgbaColor::rgb(236, 234, 240),
                card: RgbaColor::rgb(255, 255, 255),
                border: RgbaColor::rgb(224, 220, 228),
                text_primary: RgbaColor::rgb(26, 25, 34),
                text_secondary: RgbaColor::rgb(104, 102, 118),
                accent: RgbaColor::rgb(238, 86, 34),
                accent_soft: RgbaColor::rgba(238, 86, 34, 28),
                green: RgbaColor::rgb(38, 166, 86),
                shadow: RgbaColor::rgba(36, 24, 18, 22),
            }
        }
    }
}

struct CachedLayoutKey {
    tab_id: u64,
    content_version: u64,
    width: u32,
    dark_mode: bool,
    font_scale_x100: u32,
    reader_mode: bool,
    find_query: String,
}

impl PartialEq for CachedLayoutKey {
    fn eq(&self, other: &Self) -> bool {
        self.tab_id == other.tab_id
            && self.content_version == other.content_version
            && self.width == other.width
            && self.dark_mode == other.dark_mode
            && self.font_scale_x100 == other.font_scale_x100
            && self.reader_mode == other.reader_mode
            && self.find_query == other.find_query
    }
}

pub struct Renderer {
    font: Option<Font>,
    glyph_cache: HashMap<(char, u16), (Metrics, Vec<u8>)>,
    layout_cache: Option<(CachedLayoutKey, DisplayList)>,
    pub pixmap: Pixmap,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let pixmap = Pixmap::new(w, h).expect("allocate pixmap");
        let font = load_system_font();
        Self {
            font,
            glyph_cache: HashMap::with_capacity(512),
            layout_cache: None,
            pixmap,
        }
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

    pub fn dp_scale(&self) -> f32 {
        (self.pixmap.width() as f32 / 390.0).clamp(1.0, 4.0)
    }

    pub fn render(&mut self, state: &BrowserState) -> FrameOutput {
        let w = self.pixmap.width() as f32;
        let h = self.pixmap.height() as f32;
        let dp = self.dp_scale();
        let top_inset = 42.0 * dp;
        let bottom_inset = 22.0 * dp;
        let theme = Theme::for_mode(state.settings.dark_mode);

        self.pixmap
            .fill(Color::from_rgba8(theme.bg.r, theme.bg.g, theme.bg.b, 255));

        // Subtle dark status-bar backdrop so Android's white clock/battery icons are always readable
        self.fill_rect(0.0, 0.0, w, top_inset, RgbaColor::rgb(22, 24, 28));

        let mut hits = Vec::new();
        let mut content_height = h;

        match state.active_view {
            ActiveView::OnboardingWelcome => {
                self.draw_onboarding_welcome(w, h, dp, top_inset, bottom_inset, &theme, &mut hits);
            }
            ActiveView::OnboardingPrivacy => {
                self.draw_onboarding_privacy(
                    state,
                    w,
                    h,
                    dp,
                    top_inset,
                    bottom_inset,
                    &theme,
                    &mut hits,
                );
            }
            ActiveView::Browser => {
                content_height = self.draw_browser_view(
                    state,
                    w,
                    h,
                    dp,
                    top_inset,
                    bottom_inset,
                    &theme,
                    &mut hits,
                );
            }
            ActiveView::MenuSheet => {
                let _ = self.draw_browser_view(
                    state,
                    w,
                    h,
                    dp,
                    top_inset,
                    bottom_inset,
                    &theme,
                    &mut Vec::new(),
                );
                self.draw_menu_sheet(state, w, h, dp, bottom_inset, &mut hits);
            }
            ActiveView::Settings => {
                content_height =
                    self.draw_settings_view(state, w, h, dp, top_inset, bottom_inset, &mut hits);
            }
            ActiveView::History => {
                let items: Vec<(String, String)> = state
                    .history
                    .iter()
                    .map(|e| (e.title.clone(), e.url.clone()))
                    .collect();
                self.draw_list_screen("Lịch sử", &items, w, h, dp, top_inset, &theme, &mut hits);
            }
            ActiveView::Bookmarks => {
                let items: Vec<(String, String)> = state
                    .bookmarks
                    .iter()
                    .map(|e| (e.title.clone(), e.url.clone()))
                    .collect();
                self.draw_list_screen("Dấu trang", &items, w, h, dp, top_inset, &theme, &mut hits);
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
                self.draw_list_screen(
                    "Tệp đã tải về",
                    &items,
                    w,
                    h,
                    dp,
                    top_inset,
                    &theme,
                    &mut hits,
                );
            }
            ActiveView::RecentTabs => {
                let items: Vec<(String, String)> = state
                    .recent_tabs
                    .iter()
                    .map(|t| (t.title.clone(), t.url.clone()))
                    .collect();
                self.draw_list_screen(
                    "Thẻ gần đây",
                    &items,
                    w,
                    h,
                    dp,
                    top_inset,
                    &theme,
                    &mut hits,
                );
            }
            ActiveView::TabSwitcher => {
                self.draw_tab_switcher(state, w, h, dp, top_inset, bottom_inset, &theme, &mut hits);
            }
            ActiveView::LockScreen => {
                self.draw_lock_screen(state, w, h, dp, top_inset, &mut hits);
            }
        }

        if let Some(ref banner) = state.status_banner {
            let bh = 44.0 * dp;
            let by = h - bottom_inset - bh - 12.0 * dp;
            self.fill_rounded_rect(
                16.0 * dp,
                by,
                w - 32.0 * dp,
                bh,
                14.0 * dp,
                RgbaColor::rgba(28, 31, 36, 240),
            );
            self.draw_text(
                &truncate_chars(banner, 42),
                28.0 * dp,
                by + 13.0 * dp,
                13.5 * dp,
                RgbaColor::rgb(112, 224, 132),
            );
        }

        FrameOutput {
            hit_regions: hits,
            content_height,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_onboarding_welcome(
        &mut self,
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        bottom_inset: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        // Soft warm ambient glow at bottom
        self.fill_circle(
            w * 0.15,
            h * 0.82,
            160.0 * dp,
            RgbaColor::rgba(255, 138, 80, 26),
        );
        self.fill_circle(
            w * 0.88,
            h * 0.78,
            180.0 * dp,
            RgbaColor::rgba(255, 190, 92, 26),
        );

        let card_x = 20.0 * dp;
        let card_y = top_inset + 24.0 * dp;
        let card_w = w - 40.0 * dp;
        let card_h = (h - card_y - bottom_inset - 44.0 * dp).max(460.0 * dp);

        // Card shadow + surface
        self.fill_rounded_rect(
            card_x,
            card_y + 4.0 * dp,
            card_w,
            card_h,
            24.0 * dp,
            theme.shadow,
        );
        self.fill_rounded_rect(card_x, card_y, card_w, card_h, 24.0 * dp, theme.card);

        // Custom FireBrowser Flame Emblem
        let cx = w * 0.5;
        let logo_cy = card_y + 96.0 * dp;
        self.fill_circle(cx, logo_cy, 54.0 * dp, theme.accent_soft);
        self.draw_flame_logo(cx, logo_cy, 38.0 * dp);

        self.draw_text_centered(
            "Chào mừng đến với FireBrowser",
            cx,
            card_y + 172.0 * dp,
            21.0 * dp,
            theme.text_primary,
        );

        let subtitle_lines = [
            "Nhanh gọn, 100% Rust, chặn quảng cáo ngay từ lõi",
            "và bảo vệ quyền riêng tư của bạn mọi lúc.",
        ];
        for (i, line) in subtitle_lines.iter().enumerate() {
            self.draw_text_centered(
                line,
                cx,
                card_y + 212.0 * dp + (i as f32) * 22.0 * dp,
                14.0 * dp,
                theme.text_secondary,
            );
        }

        // Friendly feature highlights card
        let info_x = card_x + 20.0 * dp;
        let info_y = card_y + 278.0 * dp;
        let info_w = card_w - 40.0 * dp;
        let info_h = 132.0 * dp;
        self.fill_rounded_rect(info_x, info_y, info_w, info_h, 16.0 * dp, theme.surface_alt);

        let bullets = [
            "• Mã nguồn mở Apache-2.0, không thu thập dữ liệu.",
            "• Tích hợp sẵn AdBlock ở góc trên bên trái.",
            "• Tìm kiếm nhanh với Google, Brave và Bing.",
            "• Nhẹ, mượt và an toàn trên thiết bị Android.",
        ];
        for (i, b) in bullets.iter().enumerate() {
            self.draw_text(
                b,
                info_x + 14.0 * dp,
                info_y + 16.0 * dp + (i as f32) * 27.0 * dp,
                13.0 * dp,
                theme.text_primary,
            );
        }

        // Primary CTA button ("Tiếp tục")
        let btn_h = 50.0 * dp;
        let btn_y = card_y + card_h - btn_h - 24.0 * dp;
        let btn_x = card_x + 20.0 * dp;
        let btn_w = card_w - 40.0 * dp;
        self.fill_rounded_rect(btn_x, btn_y, btn_w, btn_h, 25.0 * dp, theme.accent);
        self.draw_text_centered(
            "Tiếp tục",
            cx,
            btn_y + 15.0 * dp,
            16.0 * dp,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: btn_x,
            y: btn_y,
            w: btn_w,
            h: btn_h,
            action: UiAction::OnboardingNext,
        });

        // Pagination dots
        let dot_y = card_y + card_h + 20.0 * dp;
        self.fill_circle(cx - 8.0 * dp, dot_y, 4.5 * dp, theme.accent);
        self.fill_circle(cx + 8.0 * dp, dot_y, 4.0 * dp, theme.border);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_onboarding_privacy(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        bottom_inset: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        self.fill_circle(
            w * 0.2,
            h * 0.85,
            160.0 * dp,
            RgbaColor::rgba(52, 199, 89, 24),
        );
        self.fill_circle(
            w * 0.85,
            h * 0.8,
            170.0 * dp,
            RgbaColor::rgba(255, 138, 80, 26),
        );

        let card_x = 20.0 * dp;
        let card_y = top_inset + 24.0 * dp;
        let card_w = w - 40.0 * dp;
        let card_h = (h - card_y - bottom_inset - 44.0 * dp).max(460.0 * dp);

        self.fill_rounded_rect(
            card_x,
            card_y + 4.0 * dp,
            card_w,
            card_h,
            24.0 * dp,
            theme.shadow,
        );
        self.fill_rounded_rect(card_x, card_y, card_w, card_h, 24.0 * dp, theme.card);

        let cx = w * 0.5;
        self.draw_text(
            "Duyệt web sạch với bảo vệ",
            card_x + 22.0 * dp,
            card_y + 28.0 * dp,
            20.0 * dp,
            theme.text_primary,
        );
        self.draw_text(
            "tích hợp sẵn",
            card_x + 22.0 * dp,
            card_y + 54.0 * dp,
            20.0 * dp,
            theme.accent,
        );

        // Minimal phone mockup illustration with AdBlock active
        let mock_w = 134.0 * dp;
        let mock_h = 152.0 * dp;
        let mock_x = cx - mock_w * 0.5;
        let mock_y = card_y + 92.0 * dp;
        self.fill_rounded_rect(
            mock_x,
            mock_y,
            mock_w,
            mock_h,
            18.0 * dp,
            RgbaColor::rgb(30, 34, 40),
        );
        self.fill_rounded_rect(
            mock_x + 5.0 * dp,
            mock_y + 5.0 * dp,
            mock_w - 10.0 * dp,
            mock_h - 10.0 * dp,
            14.0 * dp,
            theme.bg,
        );
        self.fill_circle(cx, mock_y + 14.0 * dp, 3.0 * dp, RgbaColor::rgb(30, 34, 40));
        self.draw_shield_icon(cx, mock_y + 68.0 * dp, 26.0 * dp, theme.green);
        self.fill_rounded_rect(
            mock_x + 16.0 * dp,
            mock_y + 108.0 * dp,
            mock_w - 32.0 * dp,
            24.0 * dp,
            10.0 * dp,
            theme.surface,
        );
        self.draw_text_centered(
            "AdBlock: Đang bật",
            cx,
            mock_y + 114.0 * dp,
            10.5 * dp,
            theme.green,
        );

        // Quick Search Engine selector (Google / Brave / Bing)
        self.draw_text(
            "Chọn công cụ tìm kiếm mặc định:",
            card_x + 22.0 * dp,
            card_y + 264.0 * dp,
            13.5 * dp,
            theme.text_secondary,
        );
        let engines = [
            SearchEngine::Google,
            SearchEngine::Brave,
            SearchEngine::Bing,
        ];
        let chip_gap = 10.0 * dp;
        let chip_w = (card_w - 44.0 * dp - chip_gap * 2.0) / 3.0;
        let chip_h = 42.0 * dp;
        let chip_y = card_y + 290.0 * dp;
        for (i, eng) in engines.iter().enumerate() {
            let ex = card_x + 22.0 * dp + (i as f32) * (chip_w + chip_gap);
            let selected = state.settings.search_engine == *eng;
            let bg = if selected {
                theme.accent
            } else {
                theme.surface_alt
            };
            let fg = if selected {
                RgbaColor::rgb(255, 255, 255)
            } else {
                theme.text_primary
            };
            self.fill_rounded_rect(ex, chip_y, chip_w, chip_h, 14.0 * dp, bg);
            self.draw_text_centered(
                eng.name(),
                ex + chip_w * 0.5,
                chip_y + 13.0 * dp,
                13.5 * dp,
                fg,
            );
            hits.push(HitRegion {
                x: ex,
                y: chip_y,
                w: chip_w,
                h: chip_h,
                action: UiAction::SelectSearchEngine(*eng),
            });
        }

        // Secondary ("Để sau") & Primary ("Bắt đầu duyệt web") buttons
        let btn_h = 48.0 * dp;
        let btn_x = card_x + 20.0 * dp;
        let btn_w = card_w - 40.0 * dp;
        let primary_y = card_y + card_h - btn_h - 22.0 * dp;
        let secondary_y = primary_y - btn_h - 12.0 * dp;

        self.fill_rounded_rect(btn_x, secondary_y, btn_w, btn_h, 24.0 * dp, theme.border);
        self.fill_rounded_rect(
            btn_x + 1.5 * dp,
            secondary_y + 1.5 * dp,
            btn_w - 3.0 * dp,
            btn_h - 3.0 * dp,
            23.0 * dp,
            theme.card,
        );
        self.draw_text_centered(
            "Không phải bây giờ",
            cx,
            secondary_y + 14.0 * dp,
            15.0 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: btn_x,
            y: secondary_y,
            w: btn_w,
            h: btn_h,
            action: UiAction::OnboardingFinish,
        });

        self.fill_rounded_rect(btn_x, primary_y, btn_w, btn_h, 24.0 * dp, theme.accent);
        self.draw_text_centered(
            "Bắt đầu duyệt web",
            cx,
            primary_y + 14.0 * dp,
            15.5 * dp,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: btn_x,
            y: primary_y,
            w: btn_w,
            h: btn_h,
            action: UiAction::OnboardingFinish,
        });

        // Pagination dots
        let dot_y = card_y + card_h + 20.0 * dp;
        self.fill_circle(cx - 8.0 * dp, dot_y, 4.0 * dp, theme.border);
        self.fill_circle(cx + 8.0 * dp, dot_y, 4.5 * dp, theme.accent);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_browser_view(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        bottom_inset: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) -> f32 {
        let top_bar_h = if state.fullscreen {
            top_inset
        } else {
            top_inset + 64.0 * dp
        };

        if !state.fullscreen {
            let bar_y = top_inset + 8.0 * dp;
            let bar_h = 48.0 * dp;

            // Top-left AdBlock Shield button right next to URL/Search bar
            let ab_x = 12.0 * dp;
            let ab_w = 48.0 * dp;
            let ab_bg = if state.adblock.enabled {
                RgbaColor::rgba(38, 166, 86, 36)
            } else {
                theme.surface_alt
            };
            self.fill_rounded_rect(ab_x, bar_y, ab_w, bar_h, 24.0 * dp, ab_bg);
            self.draw_shield_icon(
                ab_x + ab_w * 0.5,
                bar_y + bar_h * 0.5,
                13.0 * dp,
                if state.adblock.enabled {
                    theme.green
                } else {
                    theme.text_secondary
                },
            );
            hits.push(HitRegion {
                x: ab_x,
                y: bar_y,
                w: ab_w,
                h: bar_h,
                action: UiAction::ToggleAdBlock,
            });

            // Right buttons: Tab counter + 3-dot Menu
            let menu_w = 36.0 * dp;
            let tab_w = 36.0 * dp;
            let menu_x = w - 12.0 * dp - menu_w;
            let tab_x = menu_x - 8.0 * dp - tab_w;

            // Omnibox pill in between AdBlock and Tabs
            let omni_x = ab_x + ab_w + 8.0 * dp;
            let omni_w = (tab_x - omni_x - 10.0 * dp).max(120.0 * dp);
            self.fill_rounded_rect(omni_x, bar_y, omni_w, bar_h, 24.0 * dp, theme.surface_alt);

            // Search engine selector pill inside left of omnibox (G / Br / Bi)
            let eng_w = 46.0 * dp;
            let eng_h = bar_h - 8.0 * dp;
            self.fill_rounded_rect(
                omni_x + 4.0 * dp,
                bar_y + 4.0 * dp,
                eng_w,
                eng_h,
                20.0 * dp,
                theme.surface,
            );
            self.draw_text_centered(
                &format!("{} v", state.settings.search_engine.short_badge()),
                omni_x + 4.0 * dp + eng_w * 0.5,
                bar_y + 15.0 * dp,
                12.5 * dp,
                theme.accent,
            );
            hits.push(HitRegion {
                x: omni_x + 4.0 * dp,
                y: bar_y + 4.0 * dp,
                w: eng_w,
                h: eng_h,
                action: UiAction::CycleSearchEngine,
            });

            let omni_text = if state.omnibox_focused {
                format!("{}|", state.omnibox_text)
            } else if !state.omnibox_text.is_empty() && state.omnibox_text != "fire://newtab" {
                state.omnibox_text.clone()
            } else {
                "Tìm kiếm".to_string()
            };
            let omni_color = if state.omnibox_focused
                || (!state.omnibox_text.is_empty() && state.omnibox_text != "fire://newtab")
            {
                theme.text_primary
            } else {
                theme.text_secondary
            };
            self.draw_text(
                &truncate_chars(&omni_text, if state.omnibox_focused { 16 } else { 22 }),
                omni_x + eng_w + 12.0 * dp,
                bar_y + 15.0 * dp,
                15.0 * dp,
                omni_color,
            );
            let right_controls_w = if state.omnibox_focused {
                66.0 * dp
            } else {
                0.0
            };
            hits.push(HitRegion {
                x: omni_x + eng_w + 6.0 * dp,
                y: bar_y,
                w: (omni_w - eng_w - 6.0 * dp - right_controls_w).max(40.0 * dp),
                h: bar_h,
                action: UiAction::FocusOmnibox,
            });
            if state.omnibox_focused {
                let clear_x = omni_x + omni_w - 66.0 * dp;
                self.draw_text_centered(
                    "x",
                    clear_x + 14.0 * dp,
                    bar_y + 14.0 * dp,
                    15.0 * dp,
                    theme.text_secondary,
                );
                hits.push(HitRegion {
                    x: clear_x,
                    y: bar_y,
                    w: 28.0 * dp,
                    h: bar_h,
                    action: UiAction::ClearOmnibox,
                });

                let go_x = omni_x + omni_w - 38.0 * dp;
                self.fill_rounded_rect(
                    go_x,
                    bar_y + 6.0 * dp,
                    34.0 * dp,
                    bar_h - 12.0 * dp,
                    14.0 * dp,
                    theme.accent,
                );
                self.draw_text_centered(
                    "Đi",
                    go_x + 17.0 * dp,
                    bar_y + 15.0 * dp,
                    12.5 * dp,
                    RgbaColor::rgb(255, 255, 255),
                );
                hits.push(HitRegion {
                    x: go_x,
                    y: bar_y,
                    w: 36.0 * dp,
                    h: bar_h,
                    action: UiAction::SubmitOmnibox,
                });
            }

            // Tab count rounded outline box
            let box_y = bar_y + 11.0 * dp;
            let box_s = 26.0 * dp;
            self.stroke_rounded_rect(
                tab_x + 5.0 * dp,
                box_y,
                box_s,
                box_s,
                6.0 * dp,
                2.0 * dp,
                theme.text_primary,
            );
            self.draw_text_centered(
                &format!("{}", state.tabs.len()),
                tab_x + 5.0 * dp + box_s * 0.5,
                box_y + 5.0 * dp,
                13.0 * dp,
                theme.text_primary,
            );
            hits.push(HitRegion {
                x: tab_x,
                y: bar_y,
                w: tab_w,
                h: bar_h,
                action: UiAction::OpenTabSwitcher,
            });

            // 3 vertical dots menu icon
            let mx = menu_x + menu_w * 0.5;
            for offset in [-6.5, 0.0, 6.5] {
                self.fill_circle(
                    mx,
                    bar_y + bar_h * 0.5 + offset * dp,
                    2.2 * dp,
                    theme.text_primary,
                );
            }
            hits.push(HitRegion {
                x: menu_x,
                y: bar_y,
                w: menu_w,
                h: bar_h,
                action: UiAction::OpenMenu,
            });

            // Smooth animated loading progress bar under top bar
            if state.is_loading {
                let prog_h = 3.0 * dp;
                let prog_y = top_bar_h - prog_h;
                self.fill_rect(0.0, prog_y, w, prog_h, theme.accent_soft);
                self.fill_rect(
                    0.0,
                    prog_y,
                    w * state.load_progress.clamp(0.08, 1.0),
                    prog_h,
                    theme.accent,
                );
            }
        }

        // If on New Tab, draw the clean friendly FireBrowser Home screen!
        if state.current_tab().url == "fire://newtab" {
            self.draw_home_canvas(state, w, top_bar_h, dp, theme, hits);
            if state.omnibox_focused && !state.search_suggestions.is_empty() {
                self.draw_suggestions_dropdown(state, w, top_bar_h, dp, theme, hits);
            }
            return h;
        }

        // Otherwise render web page content with ergonomic bottom nav bar
        let bottom_nav_h = if state.fullscreen {
            bottom_inset
        } else {
            bottom_inset + 52.0 * dp
        };

        let tab = state.current_tab();
        let effective_scale = state.settings.font_scale * dp;
        let cache_key = CachedLayoutKey {
            tab_id: tab.id,
            content_version: tab.content_version,
            width: self.pixmap.width(),
            dark_mode: state.settings.dark_mode,
            font_scale_x100: (effective_scale * 100.0) as u32,
            reader_mode: tab.reader_mode,
            find_query: tab.find_query.clone(),
        };
        let needs_rebuild = self
            .layout_cache
            .as_ref()
            .map(|(k, _)| k != &cache_key)
            .unwrap_or(true);
        if needs_rebuild {
            let img_dims = tab.image_dimensions();
            let built = if tab.reader_mode {
                let article = tab.document.extract_reader_mode();
                let mut reader_html = format!("<h1>{}</h1>", article.title);
                for p in &article.paragraphs {
                    reader_html.push_str(&format!("<p>{p}</p>"));
                }
                let rdoc = fire_dom::HtmlDocument::parse(&reader_html, false);
                build_display_list_with_images(
                    &rdoc.root,
                    &fire_style::Stylesheet::default(),
                    w,
                    state.settings.dark_mode,
                    effective_scale * 1.05,
                    Some(&tab.find_query),
                    &img_dims,
                )
            } else {
                build_display_list_with_images(
                    &tab.document.root,
                    &tab.stylesheet,
                    w,
                    state.settings.dark_mode,
                    effective_scale,
                    Some(&tab.find_query),
                    &img_dims,
                )
            };
            self.layout_cache = Some((cache_key, built));
        }
        let display_list = self
            .layout_cache
            .as_ref()
            .expect("layout cache populated")
            .1
            .clone();

        let scroll_y = tab.scroll_y;
        let view_bottom = h - bottom_nav_h;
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
                    if sy + *rh >= top_bar_h && sy <= view_bottom {
                        self.fill_rounded_rect(*x, sy, *rw, *rh, *radius, *color);
                    }
                }
                DisplayItem::Divider { x, y, w: dw, color } => {
                    let sy = top_bar_h + *y - scroll_y;
                    if sy >= top_bar_h && sy <= view_bottom {
                        self.fill_rect(*x, sy, *dw, 1.5 * dp, *color);
                    }
                }
                DisplayItem::Image {
                    x,
                    y,
                    w: iw,
                    h: ih,
                    src,
                    alt,
                } => {
                    let sy = top_bar_h + *y - scroll_y;
                    if sy + *ih >= top_bar_h && sy <= view_bottom {
                        if let Some(decoded) = tab.images.get(src) {
                            self.blit_rgba_scaled(
                                &decoded.rgba,
                                decoded.width,
                                decoded.height,
                                *x,
                                sy,
                                *iw,
                                *ih,
                                top_bar_h,
                                view_bottom,
                            );
                        } else {
                            self.fill_rounded_rect(*x, sy, *iw, *ih, 12.0 * dp, theme.surface_alt);
                            self.draw_text(
                                &truncate_chars(alt, 32),
                                *x + 12.0 * dp,
                                sy + (*ih * 0.5 - 8.0 * dp).max(8.0 * dp),
                                13.0 * dp,
                                theme.text_secondary,
                            );
                        }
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
                    if sy + *font_size >= top_bar_h && sy <= view_bottom {
                        self.draw_text(text, *x, sy, *font_size, *color);
                    }
                }
            }
        }

        // Sleek scrollbar indicator on right edge
        let view_h = (view_bottom - top_bar_h).max(1.0);
        if display_list.content_height > view_h {
            let thumb_h =
                ((view_h / display_list.content_height) * view_h).clamp(28.0 * dp, view_h * 0.5);
            let max_scroll = (display_list.content_height - view_h).max(1.0);
            let ratio = (scroll_y / max_scroll).clamp(0.0, 1.0);
            let thumb_y = top_bar_h + ratio * (view_h - thumb_h);
            self.fill_rounded_rect(
                w - 5.0 * dp,
                thumb_y,
                3.0 * dp,
                thumb_h,
                1.5 * dp,
                RgbaColor::rgba(
                    theme.text_secondary.r,
                    theme.text_secondary.g,
                    theme.text_secondary.b,
                    120,
                ),
            );
        }

        for link in &display_list.link_hitboxes {
            let sy = top_bar_h + link.y - scroll_y;
            if sy + link.h >= top_bar_h && sy <= view_bottom {
                hits.push(HitRegion {
                    x: link.x,
                    y: sy,
                    w: link.w,
                    h: link.h,
                    action: UiAction::OpenUrl(link.href.clone()),
                });
            }
        }

        // Google Search Suggestions dropdown overlay when typing in omnibox
        if state.omnibox_focused && !state.search_suggestions.is_empty() {
            self.draw_suggestions_dropdown(state, w, top_bar_h, dp, theme, hits);
        }

        // Ergonomic bottom quick-nav bar when viewing web pages
        if !state.fullscreen {
            let nav_y = h - bottom_nav_h;
            self.fill_rect(0.0, nav_y, w, bottom_nav_h, theme.surface);
            self.fill_rect(0.0, nav_y, w, 1.0 * dp, theme.border);
            let nav_items = [
                ("<", UiAction::Back, tab.can_go_back()),
                (">", UiAction::Forward, tab.can_go_forward()),
                ("Tải lại", UiAction::Reload, true),
                ("Trang chủ", UiAction::GoHome, true),
            ];
            let slot_w = w / nav_items.len() as f32;
            for (i, (label, action, enabled)) in nav_items.into_iter().enumerate() {
                let sx = (i as f32) * slot_w;
                let col = if enabled {
                    theme.text_primary
                } else {
                    theme.border
                };
                self.draw_text_centered(
                    label,
                    sx + slot_w * 0.5,
                    nav_y + 15.0 * dp,
                    14.0 * dp,
                    col,
                );
                if enabled {
                    hits.push(HitRegion {
                        x: sx,
                        y: nav_y,
                        w: slot_w,
                        h: 50.0 * dp,
                        action,
                    });
                }
            }
        }

        display_list.content_height
    }

    fn draw_suggestions_dropdown(
        &mut self,
        state: &BrowserState,
        w: f32,
        top_bar_h: f32,
        dp: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        let count = state.search_suggestions.len().min(6);
        if count == 0 {
            return;
        }
        let row_h = 46.0 * dp;
        let pad_x = 14.0 * dp;
        let drop_w = w - pad_x * 2.0;
        let drop_y = top_bar_h + 4.0 * dp;
        let drop_h = row_h * count as f32 + 8.0 * dp;

        self.fill_rounded_rect(
            pad_x,
            drop_y + 3.0 * dp,
            drop_w,
            drop_h,
            18.0 * dp,
            theme.shadow,
        );
        self.fill_rounded_rect(pad_x, drop_y, drop_w, drop_h, 18.0 * dp, theme.card);

        for (i, suggestion) in state.search_suggestions.iter().take(count).enumerate() {
            let ry = drop_y + 4.0 * dp + (i as f32) * row_h;
            if i > 0 {
                self.fill_rect(
                    pad_x + 14.0 * dp,
                    ry,
                    drop_w - 28.0 * dp,
                    1.0 * dp,
                    theme.border,
                );
            }
            self.fill_circle(
                pad_x + 24.0 * dp,
                ry + row_h * 0.5,
                5.0 * dp,
                theme.accent_soft,
            );
            self.draw_text(
                &truncate_chars(suggestion, 34),
                pad_x + 40.0 * dp,
                ry + 14.0 * dp,
                14.5 * dp,
                theme.text_primary,
            );
            hits.push(HitRegion {
                x: pad_x,
                y: ry,
                w: drop_w,
                h: row_h,
                action: UiAction::SelectSuggestion(suggestion.clone()),
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_rgba_scaled(
        &mut self,
        src_rgba: &[u8],
        src_w: u32,
        src_h: u32,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
        clip_top: f32,
        clip_bottom: f32,
    ) {
        if src_w == 0 || src_h == 0 || dw <= 1.0 || dh <= 1.0 {
            return;
        }
        let pw = self.pixmap.width() as i32;
        let ph = self.pixmap.height() as i32;
        let dst = self.pixmap.data_mut();

        let x0 = (dx.round() as i32).max(0);
        let y0 = (dy.round() as i32).max(clip_top.round() as i32).max(0);
        let x1 = ((dx + dw).round() as i32).min(pw);
        let y1 = ((dy + dh).round() as i32)
            .min(clip_bottom.round() as i32)
            .min(ph);

        for py in y0..y1 {
            let v = ((py as f32 - dy) / dh).clamp(0.0, 0.9999);
            let sy = (v * src_h as f32) as u32;
            for px in x0..x1 {
                let u = ((px as f32 - dx) / dw).clamp(0.0, 0.9999);
                let sx = (u * src_w as f32) as u32;
                let s_idx = ((sy * src_w + sx) * 4) as usize;
                let d_idx = ((py * pw + px) * 4) as usize;
                if s_idx + 3 < src_rgba.len() && d_idx + 3 < dst.len() {
                    let a = src_rgba[s_idx + 3] as u32;
                    if a == 255 {
                        dst[d_idx] = src_rgba[s_idx];
                        dst[d_idx + 1] = src_rgba[s_idx + 1];
                        dst[d_idx + 2] = src_rgba[s_idx + 2];
                        dst[d_idx + 3] = 255;
                    } else if a > 0 {
                        let inv = 255 - a;
                        dst[d_idx] =
                            ((src_rgba[s_idx] as u32 * a + dst[d_idx] as u32 * inv) / 255) as u8;
                        dst[d_idx + 1] = ((src_rgba[s_idx + 1] as u32 * a
                            + dst[d_idx + 1] as u32 * inv)
                            / 255) as u8;
                        dst[d_idx + 2] = ((src_rgba[s_idx + 2] as u32 * a
                            + dst[d_idx + 2] as u32 * inv)
                            / 255) as u8;
                        dst[d_idx + 3] = 255;
                    }
                }
            }
        }
    }

    fn draw_home_canvas(
        &mut self,
        state: &BrowserState,
        w: f32,
        top_bar_h: f32,
        dp: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        // Quick Incognito button on top-right
        let inc_w = 40.0 * dp;
        let inc_h = 34.0 * dp;
        let inc_x = w - 16.0 * dp - inc_w;
        let inc_y = top_bar_h + 12.0 * dp;
        let inc_bg = if state.current_tab().incognito {
            theme.accent
        } else {
            theme.surface_alt
        };
        self.fill_rounded_rect(inc_x, inc_y, inc_w, inc_h, 17.0 * dp, inc_bg);
        self.draw_text_centered(
            "Ẩn",
            inc_x + inc_w * 0.5,
            inc_y + 9.0 * dp,
            12.0 * dp,
            if state.current_tab().incognito {
                RgbaColor::rgb(255, 255, 255)
            } else {
                theme.text_primary
            },
        );
        hits.push(HitRegion {
            x: inc_x,
            y: inc_y,
            w: inc_w,
            h: inc_h,
            action: UiAction::NewTab(!state.current_tab().incognito),
        });

        // Centered FireBrowser Flame Emblem + Brand Wordmark
        let cx = w * 0.5;
        let brand_y = top_bar_h + 74.0 * dp;
        self.draw_flame_logo(cx - 66.0 * dp, brand_y, 22.0 * dp);
        let brand_label = if state.current_tab().incognito {
            "FireBrowser Ẩn danh"
        } else {
            "FireBrowser"
        };
        self.draw_text(
            brand_label,
            cx - 34.0 * dp,
            brand_y - 14.0 * dp,
            24.0 * dp,
            theme.text_primary,
        );

        // 4-column Circular Shortcut Grid + "+ Thêm lối tắt"
        let grid_top = brand_y + 48.0 * dp;
        let cols = 4usize;
        let margin_x = 18.0 * dp;
        let cell_w = (w - margin_x * 2.0) / cols as f32;
        let cell_h = 98.0 * dp;
        let circle_r = 28.0 * dp;

        let badge_colors = [
            RgbaColor::rgb(66, 133, 244),
            RgbaColor::rgb(244, 98, 42),
            RgbaColor::rgb(0, 137, 123),
            RgbaColor::rgb(72, 78, 88),
            RgbaColor::rgb(142, 68, 173),
        ];

        let total_shortcuts = state.shortcuts.len().min(7);
        for (idx, sc) in state.shortcuts.iter().take(total_shortcuts).enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let cell_cx = margin_x + (col as f32 + 0.5) * cell_w;
            let cell_cy = grid_top + (row as f32) * cell_h + circle_r;

            // Soft shadow + white/surface circle
            self.fill_circle(cell_cx, cell_cy + 2.5 * dp, circle_r, theme.shadow);
            self.fill_circle(cell_cx, cell_cy, circle_r, theme.surface);

            let initial = sc
                .title
                .chars()
                .next()
                .unwrap_or('F')
                .to_uppercase()
                .to_string();
            let badge_color = badge_colors[idx % badge_colors.len()];
            self.draw_text_centered(
                &initial,
                cell_cx,
                cell_cy - 11.0 * dp,
                21.0 * dp,
                badge_color,
            );
            self.draw_text_centered(
                &truncate_chars(&sc.title, 11),
                cell_cx,
                cell_cy + circle_r + 8.0 * dp,
                12.0 * dp,
                theme.text_primary,
            );
            hits.push(HitRegion {
                x: cell_cx - circle_r - 6.0 * dp,
                y: cell_cy - circle_r - 4.0 * dp,
                w: (circle_r + 6.0 * dp) * 2.0,
                h: cell_h - 6.0 * dp,
                action: UiAction::OpenUrl(sc.url.clone()),
            });
        }

        // "+ Thêm lối tắt" slot
        let add_idx = total_shortcuts;
        let add_col = add_idx % cols;
        let add_row = add_idx / cols;
        let add_cx = margin_x + (add_col as f32 + 0.5) * cell_w;
        let add_cy = grid_top + (add_row as f32) * cell_h + circle_r;
        self.fill_circle(add_cx, add_cy + 2.5 * dp, circle_r, theme.shadow);
        self.fill_circle(add_cx, add_cy, circle_r, theme.surface);
        self.draw_text_centered(
            "+",
            add_cx,
            add_cy - 13.0 * dp,
            24.0 * dp,
            theme.text_primary,
        );
        self.draw_text_centered(
            "Thêm lối tắt",
            add_cx,
            add_cy + circle_r + 8.0 * dp,
            12.0 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: add_cx - circle_r - 6.0 * dp,
            y: add_cy - circle_r - 4.0 * dp,
            w: (circle_r + 6.0 * dp) * 2.0,
            h: cell_h - 6.0 * dp,
            action: UiAction::AddQuickShortcut,
        });

        // Centered Protection Status Pill ("Bạn đã được bảo vệ")
        let rows_used = (add_idx / cols) + 1;
        let pill_y = grid_top + (rows_used as f32) * cell_h + 18.0 * dp;
        let pill_w = 248.0 * dp;
        let pill_h = 44.0 * dp;
        let pill_x = cx - pill_w * 0.5;
        self.fill_rounded_rect(
            pill_x,
            pill_y + 2.0 * dp,
            pill_w,
            pill_h,
            22.0 * dp,
            theme.shadow,
        );
        self.fill_rounded_rect(pill_x, pill_y, pill_w, pill_h, 22.0 * dp, theme.surface);

        let shield_col = if state.adblock.enabled {
            theme.green
        } else {
            theme.text_secondary
        };
        self.draw_shield_icon(
            pill_x + 26.0 * dp,
            pill_y + pill_h * 0.5,
            10.0 * dp,
            shield_col,
        );
        let status_label = if state.adblock.enabled {
            if state.adblock.blocked_count > 0 {
                format!("Bạn đã được bảo vệ ({})", state.adblock.blocked_count)
            } else {
                "Bạn đã được bảo vệ".to_string()
            }
        } else {
            "Chặn quảng cáo đang tắt".to_string()
        };
        self.draw_text(
            &status_label,
            pill_x + 44.0 * dp,
            pill_y + 13.0 * dp,
            14.0 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: pill_x,
            y: pill_y,
            w: pill_w,
            h: pill_h,
            action: UiAction::ToggleAdBlock,
        });
    }

    fn draw_menu_sheet(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dp: f32,
        bottom_inset: f32,
        hits: &mut Vec<HitRegion>,
    ) {
        self.fill_rect(0.0, 0.0, w, h, RgbaColor::rgba(0, 0, 0, 145));

        let sheet_top = (h * 0.09).max(52.0 * dp);
        let sheet_h = h - sheet_top;
        self.fill_rounded_rect(
            0.0,
            sheet_top,
            w,
            sheet_h + 24.0 * dp,
            24.0 * dp,
            RgbaColor::rgb(32, 34, 38),
        );

        // Drag handle pill
        self.fill_rounded_rect(
            w * 0.5 - 22.0 * dp,
            sheet_top + 10.0 * dp,
            44.0 * dp,
            4.0 * dp,
            2.0 * dp,
            RgbaColor::rgb(96, 100, 108),
        );

        // Top tap-outside to close
        hits.push(HitRegion {
            x: 0.0,
            y: 0.0,
            w,
            h: sheet_top,
            action: UiAction::Menu(MenuAction::CloseMenu),
        });

        // Horizontal quick action strip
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

        let strip_y = sheet_top + 24.0 * dp;
        let item_w = 72.0 * dp;
        let box_s = 50.0 * dp;
        for (idx, (label, action)) in quick_items.iter().enumerate() {
            let ix = 16.0 * dp + (idx as f32) * item_w - state.menu_strip_scroll_x;
            if ix + box_s < 0.0 || ix > w {
                continue;
            }
            self.fill_rounded_rect(
                ix,
                strip_y,
                box_s,
                box_s,
                14.0 * dp,
                RgbaColor::rgb(48, 51, 56),
            );
            self.fill_circle(
                ix + box_s * 0.5,
                strip_y + box_s * 0.5,
                11.0 * dp,
                RgbaColor::rgb(52, 199, 89),
            );
            self.draw_text_centered(
                &truncate_chars(label, 10),
                ix + box_s * 0.5,
                strip_y + box_s + 6.0 * dp,
                10.5 * dp,
                RgbaColor::rgb(232, 234, 237),
            );
            hits.push(HitRegion {
                x: ix,
                y: strip_y,
                w: box_s + 10.0 * dp,
                h: box_s + 24.0 * dp,
                action: UiAction::Menu(*action),
            });
        }

        // 2x2 Primary Grid
        let grid_y = strip_y + 84.0 * dp;
        let col_w = (w - 42.0 * dp) * 0.5;
        let btn_h = 46.0 * dp;
        let grid_buttons = [
            (0, 0, "+ Thẻ mới", MenuAction::NewTab),
            (1, 0, "Thẻ ẩn danh mới", MenuAction::NewIncognitoTab),
            (0, 1, "Đánh dấu trang này", MenuAction::BookmarkThisPage),
            (1, 1, "Dịch...", MenuAction::Translate),
        ];
        for (col, row, label, action) in grid_buttons {
            let bx = 16.0 * dp + (col as f32) * (col_w + 10.0 * dp);
            let by = grid_y + (row as f32) * (btn_h + 10.0 * dp);
            self.fill_rounded_rect(bx, by, col_w, btn_h, 14.0 * dp, RgbaColor::rgb(54, 57, 62));
            self.draw_text(
                label,
                bx + 14.0 * dp,
                by + 15.0 * dp,
                13.5 * dp,
                RgbaColor::rgb(240, 242, 246),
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
        let mid_y = grid_y + (btn_h + 10.0 * dp) * 2.0 + 10.0 * dp;
        let row_h = 41.0 * dp;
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
            16.0 * dp,
            mid_y,
            w - 32.0 * dp,
            row_h * mid_items.len() as f32,
            16.0 * dp,
            RgbaColor::rgb(46, 49, 54),
        );
        for (i, (label, action, checkbox)) in mid_items.iter().enumerate() {
            let ry = mid_y + (i as f32) * row_h;
            if i > 0 {
                self.fill_rect(
                    28.0 * dp,
                    ry,
                    w - 56.0 * dp,
                    1.0 * dp,
                    RgbaColor::rgb(62, 65, 70),
                );
            }
            self.draw_text(
                label,
                32.0 * dp,
                ry + 12.0 * dp,
                13.5 * dp,
                RgbaColor::rgb(228, 231, 235),
            );
            if let Some(checked) = checkbox {
                let cx = w - 52.0 * dp;
                let cy = ry + 11.0 * dp;
                let c_color = if *checked {
                    RgbaColor::rgb(52, 199, 89)
                } else {
                    RgbaColor::rgb(96, 100, 108)
                };
                self.fill_rounded_rect(cx, cy, 19.0 * dp, 19.0 * dp, 4.0 * dp, c_color);
            }
            hits.push(HitRegion {
                x: 16.0 * dp,
                y: ry,
                w: w - 32.0 * dp,
                h: row_h,
                action: UiAction::Menu(*action),
            });
        }

        // Bottom grouped card
        let bot_group_y = mid_y + row_h * mid_items.len() as f32 + 12.0 * dp;
        let bot_items = [
            ("Lưu trang dạng offline", MenuAction::SaveOffline),
            ("Lưu dưới dạng PDF", MenuAction::SavePdf),
            ("Thêm vào màn hình chính", MenuAction::AddToHomeScreen),
            ("Ghim vào phần lối tắt", MenuAction::PinToShortcuts),
        ];
        self.fill_rounded_rect(
            16.0 * dp,
            bot_group_y,
            w - 32.0 * dp,
            row_h * bot_items.len() as f32,
            16.0 * dp,
            RgbaColor::rgb(46, 49, 54),
        );
        for (i, (label, action)) in bot_items.iter().enumerate() {
            let ry = bot_group_y + (i as f32) * row_h;
            if i > 0 {
                self.fill_rect(
                    28.0 * dp,
                    ry,
                    w - 56.0 * dp,
                    1.0 * dp,
                    RgbaColor::rgb(62, 65, 70),
                );
            }
            self.draw_text(
                label,
                32.0 * dp,
                ry + 12.0 * dp,
                13.5 * dp,
                RgbaColor::rgb(228, 231, 235),
            );
            hits.push(HitRegion {
                x: 16.0 * dp,
                y: ry,
                w: w - 32.0 * dp,
                h: row_h,
                action: UiAction::Menu(*action),
            });
        }

        // Bottom bar: Cài đặt | Thoát | Collapse (above gesture bar)
        let footer_h = 54.0 * dp + bottom_inset;
        let footer_y = h - footer_h;
        self.fill_rect(0.0, footer_y, w, footer_h, RgbaColor::rgb(26, 28, 32));
        self.fill_rect(0.0, footer_y, w, 1.0 * dp, RgbaColor::rgb(56, 59, 64));

        self.draw_text(
            "Cài đặt",
            24.0 * dp,
            footer_y + 17.0 * dp,
            14.5 * dp,
            RgbaColor::rgb(242, 244, 248),
        );
        hits.push(HitRegion {
            x: 0.0,
            y: footer_y,
            w: w * 0.35,
            h: 54.0 * dp,
            action: UiAction::Menu(MenuAction::OpenSettings),
        });

        self.draw_text_centered(
            "Thoát",
            w * 0.5,
            footer_y + 17.0 * dp,
            14.5 * dp,
            RgbaColor::rgb(242, 244, 248),
        );
        hits.push(HitRegion {
            x: w * 0.35,
            y: footer_y,
            w: w * 0.30,
            h: 54.0 * dp,
            action: UiAction::Menu(MenuAction::ExitApp),
        });

        self.draw_text(
            "v",
            w - 34.0 * dp,
            footer_y + 16.0 * dp,
            16.0 * dp,
            RgbaColor::rgb(242, 244, 248),
        );
        hits.push(HitRegion {
            x: w * 0.65,
            y: footer_y,
            w: w * 0.35,
            h: 54.0 * dp,
            action: UiAction::Menu(MenuAction::CloseMenu),
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_settings_view(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        bottom_inset: f32,
        hits: &mut Vec<HitRegion>,
    ) -> f32 {
        self.pixmap.fill(Color::from_rgba8(24, 26, 30, 255));

        let header_h = top_inset + 104.0 * dp;
        let mut y = header_h + 10.0 * dp - state.settings_scroll_y;

        // Google Sign-In Card
        if state.settings_search_query.trim().is_empty() {
            let card_h = 138.0 * dp;
            if y + card_h >= header_h && y <= h {
                self.fill_rounded_rect(
                    16.0 * dp,
                    y,
                    w - 32.0 * dp,
                    card_h,
                    18.0 * dp,
                    RgbaColor::rgb(38, 41, 46),
                );
                let title = if state.account.signed_in {
                    state.account.email.as_str()
                } else {
                    "Đăng nhập vào FireBrowser"
                };
                self.draw_text(
                    title,
                    30.0 * dp,
                    y + 18.0 * dp,
                    16.0 * dp,
                    RgbaColor::rgb(245, 247, 250),
                );
                self.draw_text(
                    "Đăng nhập Google để đồng bộ dấu trang, lịch sử, cài đặt.",
                    30.0 * dp,
                    y + 44.0 * dp,
                    12.5 * dp,
                    RgbaColor::rgb(176, 182, 190),
                );
                let btn_y = y + 78.0 * dp;
                let btn_h = 42.0 * dp;
                self.fill_rounded_rect(
                    30.0 * dp,
                    btn_y,
                    w - 60.0 * dp,
                    btn_h,
                    21.0 * dp,
                    RgbaColor::rgb(78, 191, 108),
                );
                self.draw_text_centered(
                    if state.account.signed_in {
                        "Đã đăng nhập Google"
                    } else {
                        "Đăng nhập bằng Google"
                    },
                    w * 0.5,
                    btn_y + 12.0 * dp,
                    14.5 * dp,
                    RgbaColor::rgb(255, 255, 255),
                );
                hits.push(HitRegion {
                    x: 30.0 * dp,
                    y: btn_y,
                    w: w - 60.0 * dp,
                    h: btn_h,
                    action: UiAction::GoogleSignIn,
                });
            }
            y += card_h + 18.0 * dp;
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
            if y + 26.0 * dp >= header_h && y <= h {
                self.draw_text(
                    sec.title(),
                    22.0 * dp,
                    y,
                    13.5 * dp,
                    RgbaColor::rgb(178, 185, 194),
                );
            }
            y += 26.0 * dp;

            let row_h = 56.0 * dp;
            let group_h = row_h * sec_items.len() as f32;
            if y + group_h >= header_h && y <= h {
                self.fill_rounded_rect(
                    16.0 * dp,
                    y,
                    w - 32.0 * dp,
                    group_h,
                    16.0 * dp,
                    RgbaColor::rgb(38, 41, 46),
                );
            }
            for (idx, item) in sec_items.iter().enumerate() {
                let ry = y + (idx as f32) * row_h;
                if ry + row_h >= header_h && ry <= h {
                    if idx > 0 {
                        self.fill_rect(
                            28.0 * dp,
                            ry,
                            w - 56.0 * dp,
                            1.0 * dp,
                            RgbaColor::rgb(52, 55, 60),
                        );
                    }
                    self.draw_text(
                        item.title,
                        32.0 * dp,
                        ry + 11.0 * dp,
                        14.5 * dp,
                        RgbaColor::rgb(240, 242, 246),
                    );
                    if let Some(ref sub) = item.subtitle {
                        self.draw_text(
                            sub,
                            32.0 * dp,
                            ry + 33.0 * dp,
                            12.0 * dp,
                            RgbaColor::rgb(154, 160, 168),
                        );
                    }
                    hits.push(HitRegion {
                        x: 16.0 * dp,
                        y: ry,
                        w: w - 32.0 * dp,
                        h: row_h,
                        action: UiAction::SettingsItem(item.id),
                    });
                }
            }
            y += group_h + 20.0 * dp;
        }

        // Sticky Header drawn on top so scrolling never bleeds over header
        self.fill_rect(0.0, 0.0, w, header_h, RgbaColor::rgb(24, 26, 30));
        self.draw_text(
            "<-",
            18.0 * dp,
            top_inset + 12.0 * dp,
            19.0 * dp,
            RgbaColor::rgb(242, 244, 248),
        );
        hits.push(HitRegion {
            x: 0.0,
            y: top_inset,
            w: 64.0 * dp,
            h: 48.0 * dp,
            action: UiAction::CloseOverlay,
        });
        self.draw_text(
            "Cài đặt",
            60.0 * dp,
            top_inset + 12.0 * dp,
            20.0 * dp,
            RgbaColor::rgb(245, 247, 250),
        );

        let search_y = top_inset + 52.0 * dp;
        let search_h = 42.0 * dp;
        self.fill_rounded_rect(
            16.0 * dp,
            search_y,
            w - 32.0 * dp,
            search_h,
            21.0 * dp,
            RgbaColor::rgb(42, 45, 50),
        );
        let search_label = if state.settings_search_query.is_empty() {
            "Tìm chế độ cài đặt".to_string()
        } else {
            state.settings_search_query.clone()
        };
        self.draw_text(
            &search_label,
            34.0 * dp,
            search_y + 12.0 * dp,
            14.0 * dp,
            RgbaColor::rgb(190, 196, 204),
        );
        hits.push(HitRegion {
            x: 16.0 * dp,
            y: search_y,
            w: w - 32.0 * dp,
            h: search_h,
            action: UiAction::FocusSettingsSearch,
        });

        y + state.settings_scroll_y + bottom_inset
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_list_screen(
        &mut self,
        title: &str,
        entries: &[(String, String)],
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        self.draw_text(
            "<-",
            18.0 * dp,
            top_inset + 12.0 * dp,
            19.0 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: 0.0,
            y: top_inset,
            w: 64.0 * dp,
            h: 48.0 * dp,
            action: UiAction::CloseOverlay,
        });
        self.draw_text(
            title,
            60.0 * dp,
            top_inset + 12.0 * dp,
            20.0 * dp,
            theme.text_primary,
        );

        if entries.is_empty() {
            self.draw_text(
                "Chưa có dữ liệu.",
                24.0 * dp,
                top_inset + 76.0 * dp,
                15.0 * dp,
                theme.text_secondary,
            );
            return;
        }

        let mut y = top_inset + 64.0 * dp;
        for (name, detail) in entries.iter().take(12) {
            if y + 60.0 * dp > h {
                break;
            }
            self.fill_rounded_rect(
                16.0 * dp,
                y,
                w - 32.0 * dp,
                56.0 * dp,
                14.0 * dp,
                theme.card,
            );
            self.draw_text(
                &truncate_chars(name, 32),
                28.0 * dp,
                y + 10.0 * dp,
                14.5 * dp,
                theme.text_primary,
            );
            self.draw_text(
                &truncate_chars(detail, 40),
                28.0 * dp,
                y + 32.0 * dp,
                12.0 * dp,
                theme.text_secondary,
            );
            if detail.starts_with("http") {
                hits.push(HitRegion {
                    x: 16.0 * dp,
                    y,
                    w: w - 32.0 * dp,
                    h: 56.0 * dp,
                    action: UiAction::OpenUrl(detail.clone()),
                });
            }
            y += 64.0 * dp;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tab_switcher(
        &mut self,
        state: &BrowserState,
        w: f32,
        h: f32,
        dp: f32,
        top_inset: f32,
        bottom_inset: f32,
        theme: &Theme,
        hits: &mut Vec<HitRegion>,
    ) {
        self.draw_text(
            "<-",
            18.0 * dp,
            top_inset + 12.0 * dp,
            19.0 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: 0.0,
            y: top_inset,
            w: 64.0 * dp,
            h: 48.0 * dp,
            action: UiAction::CloseOverlay,
        });
        self.draw_text(
            &format!("Thẻ đang mở ({})", state.tabs.len()),
            60.0 * dp,
            top_inset + 12.0 * dp,
            19.0 * dp,
            theme.text_primary,
        );

        let mut y = top_inset + 64.0 * dp;
        let footer_top = h - bottom_inset - 66.0 * dp;
        for (idx, tab) in state.tabs.iter().enumerate() {
            if y + 60.0 * dp > footer_top {
                break;
            }
            let bg = if idx == state.active_tab {
                theme.accent_soft
            } else {
                theme.card
            };
            self.fill_rounded_rect(16.0 * dp, y, w - 32.0 * dp, 56.0 * dp, 14.0 * dp, bg);
            let prefix = if tab.incognito { "[Ẩn danh] " } else { "" };
            self.draw_text(
                &truncate_chars(&format!("{prefix}{}", tab.title), 28),
                28.0 * dp,
                y + 10.0 * dp,
                14.5 * dp,
                theme.text_primary,
            );
            self.draw_text(
                &truncate_chars(&tab.url, 34),
                28.0 * dp,
                y + 32.0 * dp,
                12.0 * dp,
                theme.text_secondary,
            );
            hits.push(HitRegion {
                x: 16.0 * dp,
                y,
                w: w - 82.0 * dp,
                h: 56.0 * dp,
                action: UiAction::SelectTab(idx),
            });
            self.draw_text(
                "X",
                w - 42.0 * dp,
                y + 18.0 * dp,
                15.0 * dp,
                RgbaColor::rgb(234, 84, 72),
            );
            hits.push(HitRegion {
                x: w - 62.0 * dp,
                y,
                w: 46.0 * dp,
                h: 56.0 * dp,
                action: UiAction::CloseTab(idx),
            });
            y += 64.0 * dp;
        }

        let by = h - bottom_inset - 56.0 * dp;
        let half = (w - 44.0 * dp) * 0.5;
        self.fill_rounded_rect(16.0 * dp, by, half, 46.0 * dp, 23.0 * dp, theme.accent);
        self.draw_text_centered(
            "+ Thẻ mới",
            16.0 * dp + half * 0.5,
            by + 14.0 * dp,
            14.5 * dp,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: 16.0 * dp,
            y: by,
            w: half,
            h: 46.0 * dp,
            action: UiAction::NewTab(false),
        });

        self.fill_rounded_rect(
            28.0 * dp + half,
            by,
            half,
            46.0 * dp,
            23.0 * dp,
            theme.surface_alt,
        );
        self.draw_text_centered(
            "+ Ẩn danh",
            28.0 * dp + half * 1.5,
            by + 14.0 * dp,
            14.5 * dp,
            theme.text_primary,
        );
        hits.push(HitRegion {
            x: 28.0 * dp + half,
            y: by,
            w: half,
            h: 46.0 * dp,
            action: UiAction::NewTab(true),
        });
    }

    fn draw_lock_screen(
        &mut self,
        state: &BrowserState,
        w: f32,
        _h: f32,
        dp: f32,
        top_inset: f32,
        hits: &mut Vec<HitRegion>,
    ) {
        self.pixmap.fill(Color::from_rgba8(18, 20, 24, 255));
        let cx = w * 0.5;
        self.draw_flame_logo(cx, top_inset + 64.0 * dp, 26.0 * dp);
        self.draw_text_centered(
            "Khóa trình duyệt FireBrowser",
            cx,
            top_inset + 106.0 * dp,
            19.0 * dp,
            RgbaColor::rgb(245, 247, 250),
        );
        let masked: String = "*".repeat(state.lock_pin_input.len());
        self.draw_text_centered(
            &format!("PIN: {masked}"),
            cx,
            top_inset + 144.0 * dp,
            18.0 * dp,
            RgbaColor::rgb(78, 191, 108),
        );

        let keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];
        let pad_w = 74.0 * dp;
        let pad_h = 56.0 * dp;
        let gap = 16.0 * dp;
        let start_x = cx - (pad_w * 3.0 + gap * 2.0) * 0.5;
        let start_y = top_inset + 196.0 * dp;

        for (i, digit) in keys.iter().enumerate() {
            let col = (i % 3) as f32;
            let row = (i / 3) as f32;
            let kx = start_x + col * (pad_w + gap);
            let ky = start_y + row * (pad_h + gap);
            self.fill_rounded_rect(kx, ky, pad_w, pad_h, 16.0 * dp, RgbaColor::rgb(44, 48, 54));
            self.draw_text_centered(
                &digit.to_string(),
                kx + pad_w * 0.5,
                ky + 17.0 * dp,
                19.0 * dp,
                RgbaColor::rgb(255, 255, 255),
            );
            hits.push(HitRegion {
                x: kx,
                y: ky,
                w: pad_w,
                h: pad_h,
                action: UiAction::UnlockPinDigit(*digit),
            });
        }
        let cx_btn = start_x + (pad_w + gap);
        let cy_btn = start_y + 3.0 * (pad_h + gap);
        let cw_btn = pad_w * 2.0 + gap;
        self.fill_rounded_rect(
            cx_btn,
            cy_btn,
            cw_btn,
            pad_h,
            16.0 * dp,
            RgbaColor::rgb(138, 46, 46),
        );
        self.draw_text_centered(
            "Xóa PIN",
            cx_btn + cw_btn * 0.5,
            cy_btn + 17.0 * dp,
            16.0 * dp,
            RgbaColor::rgb(255, 255, 255),
        );
        hits.push(HitRegion {
            x: cx_btn,
            y: cy_btn,
            w: cw_btn,
            h: pad_h,
            action: UiAction::UnlockPinClear,
        });
    }

    fn draw_flame_logo(&mut self, cx: f32, cy: f32, r: f32) {
        // Outer ember flame
        let mut outer = PathBuilder::new();
        outer.move_to(cx, cy - r);
        outer.cubic_to(
            cx - r * 0.9,
            cy - r * 0.15,
            cx - r * 0.95,
            cy + r * 0.85,
            cx,
            cy + r,
        );
        outer.cubic_to(
            cx + r * 0.95,
            cy + r * 0.85,
            cx + r * 0.9,
            cy - r * 0.15,
            cx,
            cy - r,
        );
        outer.close();
        if let Some(path) = outer.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(244, 92, 36, 255);
            paint.anti_alias = true;
            self.pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        // Inner golden flame core
        let ir = r * 0.55;
        let iy = cy + r * 0.2;
        let mut inner = PathBuilder::new();
        inner.move_to(cx, iy - ir);
        inner.cubic_to(
            cx - ir * 0.85,
            iy - ir * 0.1,
            cx - ir * 0.85,
            iy + ir * 0.8,
            cx,
            iy + ir,
        );
        inner.cubic_to(
            cx + ir * 0.85,
            iy + ir * 0.8,
            cx + ir * 0.85,
            iy - ir * 0.1,
            cx,
            iy - ir,
        );
        inner.close();
        if let Some(path) = inner.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(255, 193, 46, 255);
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

    fn draw_shield_icon(&mut self, cx: f32, cy: f32, r: f32, color: RgbaColor) {
        let mut pb = PathBuilder::new();
        pb.move_to(cx, cy - r);
        pb.line_to(cx + r * 0.82, cy - r * 0.62);
        pb.line_to(cx + r * 0.72, cy + r * 0.25);
        pb.quad_to(cx + r * 0.45, cy + r * 0.78, cx, cy + r);
        pb.quad_to(cx - r * 0.45, cy + r * 0.78, cx - r * 0.72, cy + r * 0.25);
        pb.line_to(cx - r * 0.82, cy - r * 0.62);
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

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, color: RgbaColor) {
        if let Some(path) = PathBuilder::from_circle(cx, cy, r.max(0.5)) {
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
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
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

    #[allow(clippy::too_many_arguments)]
    fn stroke_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        width: f32,
        color: RgbaColor,
    ) {
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(color.r, color.g, color.b, color.a);
            paint.anti_alias = true;
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    fn measure_text_width(&self, text: &str, px: f32) -> f32 {
        let Some(ref font) = self.font else {
            return text.chars().count() as f32 * px * 0.52;
        };
        text.chars()
            .map(|ch| font.metrics(ch, px).advance_width)
            .sum()
    }

    fn draw_text_centered(&mut self, text: &str, cx: f32, y: f32, px: f32, color: RgbaColor) {
        let tw = self.measure_text_width(text, px);
        self.draw_text(text, cx - tw * 0.5, y, px, color);
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, px: f32, color: RgbaColor) {
        if self.font.is_none() {
            return;
        }
        let px_key = (px * 4.0).round().clamp(16.0, 2000.0) as u16;
        let pw = self.pixmap.width() as i32;
        let ph = self.pixmap.height() as i32;

        let mut cursor_x = x;
        let baseline_y = y + px * 0.85;

        for ch in text.chars() {
            let key = (ch, px_key);
            if !self.glyph_cache.contains_key(&key) {
                if self.glyph_cache.len() > 2048 {
                    self.glyph_cache.clear();
                }
                if let Some(ref font) = self.font {
                    let raster = font.rasterize(ch, px_key as f32 / 4.0);
                    self.glyph_cache.insert(key, raster);
                }
            }
            let Some((metrics, bitmap)) = self.glyph_cache.get(&key) else {
                continue;
            };
            let gx0 = cursor_x.round() as i32 + metrics.xmin;
            let gy0 = baseline_y.round() as i32 - metrics.height as i32 - metrics.ymin;
            let data = self.pixmap.data_mut();

            for row in 0..metrics.height {
                let py = gy0 + row as i32;
                if py < 0 || py >= ph {
                    continue;
                }
                let row_off = row * metrics.width;
                for col in 0..metrics.width {
                    let px_i = gx0 + col as i32;
                    if px_i < 0 || px_i >= pw {
                        continue;
                    }
                    let cov = bitmap[row_off + col] as u32;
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

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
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
    pb.finish()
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
    fn renders_onboarding_home_menu_and_settings_with_dpi_scaling() {
        let dir = std::env::temp_dir().join("firebrowser_test_render_v2");
        let _ = fs::remove_dir_all(&dir);
        let mut state = BrowserState::new(dir.clone());
        let mut renderer = Renderer::new(1080, 2400);

        // Starts in OnboardingWelcome
        let welcome_frame = renderer.render(&state);
        assert!(welcome_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::OnboardingNext));

        state.active_view = ActiveView::OnboardingPrivacy;
        let privacy_frame = renderer.render(&state);
        assert!(privacy_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::OnboardingFinish));

        state.complete_onboarding();
        let home_frame = renderer.render(&state);
        assert!(home_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::ToggleAdBlock));
        assert!(home_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::CycleSearchEngine));
        assert!(home_frame
            .hit_regions
            .iter()
            .any(|h| h.action == UiAction::AddQuickShortcut));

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
        let _ = fs::remove_dir_all(&dir);
    }
}
