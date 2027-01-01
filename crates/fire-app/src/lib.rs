use fire_core::{ActiveView, BrowserState};
use fire_render::{HitRegion, Renderer, UiAction};
use std::path::PathBuf;

pub struct FireBrowserApp {
    pub state: BrowserState,
    pub renderer: Renderer,
    pub last_hits: Vec<HitRegion>,
    pub last_content_height: f32,
}

impl FireBrowserApp {
    pub fn new(data_dir: PathBuf, width: u32, height: u32) -> Self {
        Self {
            state: BrowserState::new(data_dir),
            renderer: Renderer::new(width, height),
            last_hits: Vec::new(),
            last_content_height: height as f32,
        }
    }

    pub fn redraw(&mut self) {
        let frame = self.renderer.render(&self.state);
        self.last_hits = frame.hit_regions;
        self.last_content_height = frame.content_height;
    }

    pub fn handle_tap(&mut self, x: f32, y: f32) -> bool {
        let action = self
            .last_hits
            .iter()
            .rev()
            .find(|hit| hit.contains(x, y))
            .map(|hit| hit.action.clone());

        let Some(action) = action else {
            if self.state.omnibox_focused {
                self.state.omnibox_focused = false;
                self.state.search_suggestions.clear();
            }
            return false;
        };

        let mut want_keyboard = false;
        match action {
            UiAction::OnboardingNext => {
                self.state.active_view = ActiveView::OnboardingPrivacy;
            }
            UiAction::OnboardingFinish => {
                self.state.complete_onboarding();
            }
            UiAction::SelectSearchEngine(engine) => {
                self.state.settings.search_engine = engine;
                self.state.save_persisted();
            }
            UiAction::ToggleAdBlock => self.state.toggle_adblock(),
            UiAction::CycleSearchEngine => {
                self.state.settings.search_engine = self.state.settings.search_engine.next();
                self.state.save_persisted();
            }
            UiAction::FocusOmnibox => {
                self.state.omnibox_focused = true;
                want_keyboard = true;
            }
            UiAction::ClearOmnibox => {
                self.state.omnibox_text.clear();
                self.state.search_suggestions.clear();
                want_keyboard = true;
            }
            UiAction::SubmitOmnibox => {
                let query = self.state.omnibox_text.clone();
                self.state.navigate_omnibox_async(&query);
            }
            UiAction::OpenTabSwitcher => self.state.active_view = ActiveView::TabSwitcher,
            UiAction::OpenMenu => self.state.active_view = ActiveView::MenuSheet,
            UiAction::CloseOverlay => {
                self.state.omnibox_focused = false;
                self.state.active_view = ActiveView::Browser;
            }
            UiAction::Back => self.state.go_back_async(),
            UiAction::Forward => self.state.go_forward_async(),
            UiAction::Reload => {
                let url = self.state.current_tab().url.clone();
                self.state.start_navigate_async(&url);
            }
            UiAction::GoHome => self.state.start_navigate_async("fire://newtab"),
            UiAction::OpenUrl(url) => {
                self.state.active_view = ActiveView::Browser;
                self.state.start_navigate_async(&url);
            }
            UiAction::SelectSuggestion(s) => {
                self.state.active_view = ActiveView::Browser;
                self.state.navigate_omnibox_async(&s);
            }
            UiAction::AddQuickShortcut => {
                self.state
                    .add_quick_shortcut("Wikipedia", "https://vi.wikipedia.org");
            }
            UiAction::Menu(m) => self.state.execute_menu_action(m),
            UiAction::SettingsItem(id) => self.state.activate_settings_item(id),
            UiAction::GoogleSignIn => self.state.start_google_sign_in(),
            UiAction::FocusSettingsSearch => {
                want_keyboard = true;
            }
            UiAction::SelectTab(idx) => {
                if idx < self.state.tabs.len() {
                    self.state.active_tab = idx;
                    self.state.omnibox_text = self.state.current_tab().url.clone();
                    self.state.active_view = ActiveView::Browser;
                }
            }
            UiAction::CloseTab(idx) => self.state.close_tab(idx),
            UiAction::NewTab(incognito) => self.state.new_tab(incognito),
            UiAction::UnlockPinDigit(d) => {
                self.state.lock_pin_input.push(d);
                if self.state.lock_pin_input == self.state.settings.browser_lock_pin {
                    self.state.locked = false;
                    self.state.lock_pin_input.clear();
                    self.state.active_view = ActiveView::Browser;
                } else if self.state.lock_pin_input.len() >= 4 {
                    self.state.lock_pin_input.clear();
                }
            }
            UiAction::UnlockPinClear => self.state.lock_pin_input.clear(),
        }
        want_keyboard
    }

    pub fn handle_scroll(&mut self, dx: f32, dy: f32) {
        match self.state.active_view {
            ActiveView::Browser => {
                let max_scroll = (self.last_content_height - self.renderer.pixmap.height() as f32
                    + 120.0)
                    .max(0.0);
                let tab = self.state.current_tab_mut();
                tab.scroll_y = (tab.scroll_y - dy).clamp(0.0, max_scroll);
            }
            ActiveView::Settings => {
                let max_scroll = (self.last_content_height - self.renderer.pixmap.height() as f32
                    + 80.0)
                    .max(0.0);
                self.state.settings_scroll_y =
                    (self.state.settings_scroll_y - dy).clamp(0.0, max_scroll);
            }
            ActiveView::MenuSheet => {
                let max_strip = 560.0 * self.renderer.dp_scale();
                self.state.menu_strip_scroll_x =
                    (self.state.menu_strip_scroll_x - dx).clamp(0.0, max_strip);
            }
            _ => {}
        }
    }

    pub fn handle_text_input(&mut self, ch: char) {
        if self.state.active_view == ActiveView::Settings {
            if ch == '\u{8}' {
                self.state.settings_search_query.pop();
            } else if !ch.is_control() {
                self.state.settings_search_query.push(ch);
            }
            return;
        }
        if self.state.omnibox_focused {
            if ch == '\n' || ch == '\r' {
                let query = self.state.omnibox_text.clone();
                self.state.navigate_omnibox_async(&query);
            } else if ch == '\u{8}' {
                self.state.omnibox_text.pop();
                let q = self.state.omnibox_text.clone();
                self.state.request_suggestions_async(&q);
            } else if !ch.is_control() {
                self.state.omnibox_text.push(ch);
                let q = self.state.omnibox_text.clone();
                self.state.request_suggestions_async(&q);
            }
        }
    }
}

#[cfg(target_os = "android")]
mod android_entry {
    use super::FireBrowserApp;
    use android_activity::input::{InputEvent, KeyAction, Keycode, MotionAction};
    use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
    use ndk::hardware_buffer_format::HardwareBufferFormat;
    use ndk::native_window::NativeWindow;
    use std::path::PathBuf;
    use std::time::Duration;

    #[no_mangle]
    pub fn android_main(app: AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("FireBrowser"),
        );

        let data_dir = app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/data/local/tmp/firebrowser"));
        let mut browser = FireBrowserApp::new(data_dir, 1080, 2200);
        let mut window: Option<NativeWindow> = None;
        let mut touch_down: Option<(f32, f32)> = None;
        let mut last_touch: Option<(f32, f32)> = None;
        let mut dragged = false;
        let mut scroll_vel_y: f32 = 0.0;
        let mut dirty = true;

        loop {
            app.poll_events(Some(Duration::from_millis(16)), |event| match event {
                PollEvent::Main(MainEvent::InitWindow { .. }) => {
                    window = app.native_window();
                    if let Some(ref w) = window {
                        let width = w.width().max(1) as u32;
                        let height = w.height().max(1) as u32;
                        let _ = w.set_buffers_geometry(
                            width as i32,
                            height as i32,
                            Some(HardwareBufferFormat::R8G8B8A8_UNORM),
                        );
                        browser.renderer.resize(width, height);
                        dirty = true;
                    }
                }
                PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                    window = None;
                }
                PollEvent::Main(MainEvent::WindowResized { .. })
                | PollEvent::Main(MainEvent::RedrawNeeded { .. }) => {
                    if let Some(ref w) = window {
                        browser
                            .renderer
                            .resize(w.width().max(1) as u32, w.height().max(1) as u32);
                        dirty = true;
                    }
                }
                PollEvent::Main(MainEvent::InputAvailable) => {
                    if let Ok(mut iter) = app.input_events_iter() {
                        while iter.next(|input_event| match input_event {
                            InputEvent::MotionEvent(me) => {
                                if let Some(ptr) = me.pointers().next() {
                                    let x = ptr.x();
                                    let y = ptr.y();
                                    match me.action() {
                                        MotionAction::Down => {
                                            touch_down = Some((x, y));
                                            last_touch = Some((x, y));
                                            scroll_vel_y = 0.0;
                                            dragged = false;
                                        }
                                        MotionAction::Move => {
                                            if let Some((lx, ly)) = last_touch {
                                                let dx = x - lx;
                                                let dy = y - ly;
                                                if dx.abs() > 4.0 || dy.abs() > 4.0 {
                                                    dragged = true;
                                                    scroll_vel_y = scroll_vel_y * 0.4 + dy * 0.6;
                                                    browser.handle_scroll(dx, dy);
                                                    dirty = true;
                                                }
                                            }
                                            last_touch = Some((x, y));
                                        }
                                        MotionAction::Up => {
                                            if !dragged {
                                                if let Some((tx, ty)) = touch_down {
                                                    if browser.handle_tap(tx, ty) {
                                                        app.show_soft_input(true);
                                                    }
                                                    dirty = true;
                                                }
                                            }
                                            touch_down = None;
                                            last_touch = None;
                                        }
                                        _ => {}
                                    }
                                }
                                InputStatus::Handled
                            }
                            InputEvent::KeyEvent(ke) => {
                                if ke.action() == KeyAction::Down {
                                    match ke.key_code() {
                                        Keycode::Back => {
                                            if browser.state.active_view
                                                != fire_core::ActiveView::Browser
                                            {
                                                browser.state.active_view =
                                                    fire_core::ActiveView::Browser;
                                            } else {
                                                browser.state.go_back_async();
                                            }
                                            dirty = true;
                                        }
                                        Keycode::Enter => {
                                            browser.handle_text_input('\n');
                                            app.hide_soft_input(true);
                                            dirty = true;
                                        }
                                        Keycode::Del => {
                                            browser.handle_text_input('\u{8}');
                                            dirty = true;
                                        }
                                        code => {
                                            if let Some(ch) = keycode_to_char(code) {
                                                browser.handle_text_input(ch);
                                                dirty = true;
                                            }
                                        }
                                    }
                                }
                                InputStatus::Handled
                            }
                            _ => InputStatus::Unhandled,
                        }) {}
                    }
                }
                _ => {}
            });

            if browser.state.should_exit {
                break;
            }

            // Poll non-blocking page loads, decoded images, and Google search suggestions
            if browser.state.poll_background_events() {
                dirty = true;
            }

            // Smooth 60fps inertial fling scrolling after finger lifts
            if touch_down.is_none() && scroll_vel_y.abs() > 0.5 {
                browser.handle_scroll(0.0, scroll_vel_y);
                scroll_vel_y *= 0.92;
                dirty = true;
            } else if touch_down.is_none() {
                scroll_vel_y = 0.0;
            }

            if dirty {
                if let Some(ref w) = window {
                    browser.redraw();
                    blit_to_native_window(
                        w,
                        browser.renderer.pixmap.width(),
                        browser.renderer.pixmap.height(),
                        browser.renderer.pixmap.data(),
                    );
                    dirty = false;
                }
            }
        }
    }

    fn blit_to_native_window(window: &NativeWindow, width: u32, height: u32, rgba: &[u8]) {
        if let Ok(mut guard) = window.lock(None) {
            let stride = guard.stride();
            let dst_w = guard.width().min(width as usize);
            let dst_h = guard.height().min(height as usize);
            if let Some(buf) = guard.bytes() {
                let copy_len = dst_w * 4;
                for row in 0..dst_h {
                    let src_start = row * (width as usize) * 4;
                    let dst_start = row * stride * 4;
                    if src_start + copy_len <= rgba.len() && dst_start + copy_len <= buf.len() {
                        // SAFETY: Bounds for both `rgba` and `buf` are checked above, and the
                        // source pixmap and Android hardware surface buffer do not overlap.
                        unsafe {
                            std::ptr::copy_nonoverlapping(
                                rgba.as_ptr().add(src_start),
                                buf.as_mut_ptr().add(dst_start).cast::<u8>(),
                                copy_len,
                            );
                        }
                    }
                }
            }
        }
    }

    fn keycode_to_char(code: Keycode) -> Option<char> {
        let ch = match code {
            Keycode::A => 'a',
            Keycode::B => 'b',
            Keycode::C => 'c',
            Keycode::D => 'd',
            Keycode::E => 'e',
            Keycode::F => 'f',
            Keycode::G => 'g',
            Keycode::H => 'h',
            Keycode::I => 'i',
            Keycode::J => 'j',
            Keycode::K => 'k',
            Keycode::L => 'l',
            Keycode::M => 'm',
            Keycode::N => 'n',
            Keycode::O => 'o',
            Keycode::P => 'p',
            Keycode::Q => 'q',
            Keycode::R => 'r',
            Keycode::S => 's',
            Keycode::T => 't',
            Keycode::U => 'u',
            Keycode::V => 'v',
            Keycode::W => 'w',
            Keycode::X => 'x',
            Keycode::Y => 'y',
            Keycode::Z => 'z',
            Keycode::Keycode0 => '0',
            Keycode::Keycode1 => '1',
            Keycode::Keycode2 => '2',
            Keycode::Keycode3 => '3',
            Keycode::Keycode4 => '4',
            Keycode::Keycode5 => '5',
            Keycode::Keycode6 => '6',
            Keycode::Keycode7 => '7',
            Keycode::Keycode8 => '8',
            Keycode::Keycode9 => '9',
            Keycode::Space => ' ',
            Keycode::Period => '.',
            Keycode::Slash => '/',
            Keycode::Minus => '-',
            _ => return None,
        };
        Some(ch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_handles_adblock_toggle_and_menu_navigation() {
        let dir = std::env::temp_dir().join("firebrowser_test_app");
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = FireBrowserApp::new(dir.clone(), 1080, 2400);
        app.state.complete_onboarding();
        app.redraw();

        assert!(app.state.adblock.enabled);
        let ab_hit = app
            .last_hits
            .iter()
            .find(|h| h.action == UiAction::ToggleAdBlock)
            .expect("adblock button on top-left")
            .clone();
        app.handle_tap(ab_hit.x + 5.0, ab_hit.y + 5.0);
        assert!(!app.state.adblock.enabled);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
