//! Pure Rust UI state, layout, touch hit-testing, modals, and persistence for BusyaTM Timer.

use std::fs;
use std::path::PathBuf;

use crate::i18n::{self, LANGUAGES};
use crate::jni_bridge::JniBridge;
use crate::renderer::Renderer;
use crate::theme::{rgba_u32, ThemeKind};
use crate::timer::{TimerEngine, UnitsConfig, DEFAULT_TIME_MS};

pub const GITHUB_URL: &str = "https://github.com/berestnevnikolaj671-kot/BusyaTimerNEW";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    None,
    TimeInput,
    Settings,
    LanguagePicker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HitAction {
    OpenSettings,
    OpenTimeModal,
    ToggleTimer,
    ResetTimer,
    CloseModal,
    CloseLangPicker,
    // Time modal
    SelectField(u8), // 0=H, 1=M, 2=S
    StepField(u8, i64),
    KeypadDigit(i64),
    KeypadBackspace,
    SaveTime,
    // Settings modal
    SelectTheme(usize),
    OpenLangPicker,
    SelectLang(usize),
    ToggleUnit(u8), // 0=H, 1=M, 2=S, 3=MS
    OpenGithub,
    ModalBgDismiss,
}

#[derive(Clone, Copy, Debug)]
struct HitZone {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    action: HitAction,
}

impl HitZone {
    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

pub struct BusyaApp {
    pub timer: TimerEngine,
    pub units: UnitsConfig,
    pub theme: ThemeKind,
    pub lang_idx: usize,
    pub modal: Modal,

    // Time input modal draft
    inp_h: i64,
    inp_m: i64,
    inp_s: i64,
    active_field: u8, // 0=H, 1=M, 2=S

    // Language picker scroll state
    lang_scroll: f32,
    max_lang_scroll: f32,
    dragging: bool,
    drag_moved: bool,
    last_touch_y: f32,
    down_x: f32,
    down_y: f32,

    // Hit zones rebuilt on every render frame (top-most checked first)
    hits: Vec<HitZone>,

    // Persistence
    prefs_path: Option<PathBuf>,
    last_applied_theme: Option<ThemeKind>,
    last_running_bar: bool,
    pub dirty: bool,
}

impl BusyaApp {
    pub fn new(prefs_dir: Option<String>) -> Self {
        let prefs_path = prefs_dir.map(|d| PathBuf::from(d).join("busya_timer.conf"));
        let mut app = Self {
            timer: TimerEngine::new(DEFAULT_TIME_MS),
            units: UnitsConfig::default(),
            theme: ThemeKind::Light,
            lang_idx: 0, // ru default
            modal: Modal::None,
            inp_h: 0,
            inp_m: 25,
            inp_s: 0,
            active_field: 1,
            lang_scroll: 0.0,
            max_lang_scroll: 0.0,
            dragging: false,
            drag_moved: false,
            last_touch_y: 0.0,
            down_x: 0.0,
            down_y: 0.0,
            hits: Vec::with_capacity(64),
            prefs_path,
            last_applied_theme: None,
            last_running_bar: false,
            dirty: true,
        };
        app.load_prefs();
        app
    }

    pub fn sync_platform(&mut self, jni: &JniBridge) {
        if self.last_applied_theme != Some(self.theme) {
            let p = self.theme.palette();
            let light_icons = self.theme == ThemeKind::Light;
            jni.apply_system_bars(rgba_u32(p.bg), light_icons);
            self.last_applied_theme = Some(self.theme);
        }
        if self.last_running_bar != self.timer.is_running {
            jni.set_keep_screen_on(self.timer.is_running);
            self.last_running_bar = self.timer.is_running;
        }
    }

    pub fn tick(&mut self, jni: &JniBridge) {
        let now = jni.elapsed_realtime_ms();
        if self.timer.tick(now) {
            jni.stop_timer_service();
            jni.play_alarm();
            jni.set_keep_screen_on(false);
            self.last_running_bar = false;
            self.dirty = true;
        } else if self.timer.is_running {
            self.dirty = true;
        }
    }

    pub fn on_back(&mut self) -> bool {
        match self.modal {
            Modal::LanguagePicker => {
                self.modal = Modal::Settings;
                self.dirty = true;
                true
            }
            Modal::Settings | Modal::TimeInput => {
                self.modal = Modal::None;
                self.dirty = true;
                true
            }
            Modal::None => false,
        }
    }

    pub fn on_touch_down(&mut self, x: f32, y: f32) {
        self.dragging = true;
        self.drag_moved = false;
        self.down_x = x;
        self.down_y = y;
        self.last_touch_y = y;
    }

    pub fn on_touch_move(&mut self, x: f32, y: f32) {
        if !self.dragging {
            return;
        }
        let dy = y - self.last_touch_y;
        self.last_touch_y = y;
        let total = (x - self.down_x).hypot(y - self.down_y);
        if total > 14.0 {
            self.drag_moved = true;
        }
        if self.modal == Modal::LanguagePicker && dy.abs() > 0.5 {
            self.lang_scroll = (self.lang_scroll - dy).clamp(0.0, self.max_lang_scroll);
            self.dirty = true;
        }
    }

    pub fn on_touch_up(&mut self, x: f32, y: f32, jni: &JniBridge) {
        let was_drag = self.drag_moved;
        self.dragging = false;
        self.drag_moved = false;
        if was_drag {
            return;
        }

        // Check hit zones from top-most to bottom-most
        let action = self
            .hits
            .iter()
            .rev()
            .find(|z| z.contains(x, y))
            .map(|z| z.action);

        if let Some(act) = action {
            self.handle_action(act, jni);
            self.dirty = true;
        }
    }

    fn handle_action(&mut self, action: HitAction, jni: &JniBridge) {
        let t = i18n::by_index(self.lang_idx);
        match action {
            HitAction::OpenSettings => {
                self.modal = Modal::Settings;
            }
            HitAction::OpenTimeModal => {
                if !self.timer.is_running {
                    let (h, m, s) = self.timer.split_initial_hms();
                    self.inp_h = h;
                    self.inp_m = m;
                    self.inp_s = s;
                    self.active_field = 1;
                    self.modal = Modal::TimeInput;
                }
            }
            HitAction::ToggleTimer => {
                let now = jni.elapsed_realtime_ms();
                let running = self.timer.toggle(now);
                if running {
                    jni.start_timer_service(self.timer.target_elapsed_ms, "BusyaTM Timer", t.pause);
                } else {
                    jni.stop_timer_service();
                }
                jni.set_keep_screen_on(running);
                self.last_running_bar = running;
            }
            HitAction::ResetTimer => {
                self.timer.reset();
                jni.stop_timer_service();
                jni.set_keep_screen_on(false);
                self.last_running_bar = false;
            }
            HitAction::CloseModal | HitAction::ModalBgDismiss => {
                self.modal = Modal::None;
            }
            HitAction::CloseLangPicker => {
                self.modal = Modal::Settings;
            }
            HitAction::SelectField(f) => {
                self.active_field = f;
            }
            HitAction::StepField(f, delta) => {
                self.active_field = f;
                let v = self.field_mut(f);
                *v = (*v + delta).clamp(0, if f == 0 { 999 } else { 59 });
            }
            HitAction::KeypadDigit(d) => {
                let max_val = if self.active_field == 0 { 999 } else { 59 };
                let v = self.field_mut(self.active_field);
                let next = (*v * 10 + d).min(max_val);
                *v = next;
            }
            HitAction::KeypadBackspace => {
                let v = self.field_mut(self.active_field);
                *v /= 10;
            }
            HitAction::SaveTime => {
                let total_ms = (self.inp_h * 3600 + self.inp_m * 60 + self.inp_s) * 1000;
                if total_ms > 0 {
                    self.timer.set_duration_hms(self.inp_h, self.inp_m, self.inp_s);
                    jni.stop_timer_service();
                    self.save_prefs();
                }
                self.modal = Modal::None;
            }
            HitAction::SelectTheme(idx) => {
                self.theme = ThemeKind::from_index(idx);
                self.last_applied_theme = None;
                self.save_prefs();
            }
            HitAction::OpenLangPicker => {
                self.modal = Modal::LanguagePicker;
            }
            HitAction::SelectLang(idx) => {
                if idx < LANGUAGES.len() {
                    self.lang_idx = idx;
                    self.save_prefs();
                }
                self.modal = Modal::Settings;
            }
            HitAction::ToggleUnit(u) => {
                match u {
                    0 => self.units.hours = !self.units.hours,
                    1 => self.units.minutes = !self.units.minutes,
                    2 => self.units.seconds = !self.units.seconds,
                    3 => self.units.millis = !self.units.millis,
                    _ => {}
                }
                self.save_prefs();
            }
            HitAction::OpenGithub => {
                jni.open_url(GITHUB_URL);
            }
        }
    }

    fn field_mut(&mut self, f: u8) -> &mut i64 {
        match f {
            0 => &mut self.inp_h,
            1 => &mut self.inp_m,
            _ => &mut self.inp_s,
        }
    }

    pub fn render(&mut self, r: &mut Renderer, jni: &JniBridge, w: i32, h: i32, density: f32) {
        self.sync_platform(jni);
        self.hits.clear();

        let p = self.theme.palette();
        let t = i18n::by_index(self.lang_idx);
        let dp = |v: f32| v * density;
        let wf = w.max(1) as f32;
        let hf = h.max(1) as f32;

        r.begin_frame(w, h, p.bg);

        // --- Header ---
        let header_h = dp(72.0);
        let header_cy = dp(42.0);
        let pad_x = dp(24.0);

        let (logo_w, _) = r.draw_text(jni, "Busya", pad_x, header_cy, dp(24.0), p.text, 700, 0);
        r.draw_text(
            jni,
            "TM",
            pad_x + logo_w - dp(4.0),
            header_cy - dp(7.0),
            dp(11.0),
            p.text,
            500,
            0,
        );

        let gear_size = dp(46.0);
        let gear_cx = wf - pad_x - gear_size * 0.35;
        let gear_r = dp(12.5);
        r.draw_gear_icon(gear_cx, header_cy, gear_r, p.text, p.bg);
        self.hits.push(HitZone {
            x: gear_cx - gear_size * 0.6,
            y: header_cy - gear_size * 0.6,
            w: gear_size * 1.2,
            h: gear_size * 1.2,
            action: HitAction::OpenSettings,
        });

        // --- Main Display ---
        let time_str = self.timer.format_display(self.units);
        let char_count = time_str.chars().count().max(1) as f32;
        let max_size_by_width = (wf - dp(40.0)) / (char_count * 0.62);
        let time_font_px = max_size_by_width.min(dp(96.0)).max(dp(36.0));
        let main_cy = hf * 0.45;

        r.draw_text(jni, &time_str, wf * 0.5, main_cy, time_font_px, p.text, 300, 1);
        let tap_w = (wf - dp(48.0)).max(dp(180.0));
        let tap_h = time_font_px * 1.35;
        self.hits.push(HitZone {
            x: (wf - tap_w) * 0.5,
            y: main_cy - tap_h * 0.5,
            w: tap_w,
            h: tap_h,
            action: HitAction::OpenTimeModal,
        });

        // --- Controls ---
        let ctrl_cy = main_cy + time_font_px * 0.95 + dp(34.0);
        let btn_h = dp(52.0);
        let start_label = if self.timer.is_running { t.pause } else { t.start };
        let start_w = dp(148.0).max(start_label.chars().count() as f32 * dp(13.0) + dp(48.0));
        let reset_w = dp(100.0).max(t.reset.chars().count() as f32 * dp(11.0) + dp(28.0));
        let gap = dp(14.0);
        let total_w = start_w + gap + reset_w;
        let start_x = (wf - total_w) * 0.5;
        let reset_x = start_x + start_w + gap;

        if !self.timer.is_running {
            r.fill_rect(start_x, ctrl_cy - btn_h * 0.5, start_w, btn_h, btn_h * 0.5, p.text);
            r.draw_text(
                jni,
                start_label,
                start_x + start_w * 0.5,
                ctrl_cy,
                dp(18.0),
                p.bg,
                700,
                1,
            );
        } else {
            r.draw_rect(
                start_x,
                ctrl_cy - btn_h * 0.5,
                start_w,
                btn_h,
                btn_h * 0.5,
                dp(2.0),
                [0.0, 0.0, 0.0, 0.0],
                p.text,
            );
            r.draw_text(
                jni,
                start_label,
                start_x + start_w * 0.5,
                ctrl_cy,
                dp(18.0),
                p.text,
                700,
                1,
            );
        }
        self.hits.push(HitZone {
            x: start_x,
            y: ctrl_cy - btn_h * 0.5,
            w: start_w,
            h: btn_h,
            action: HitAction::ToggleTimer,
        });

        r.draw_text(
            jni,
            t.reset,
            reset_x + reset_w * 0.5,
            ctrl_cy,
            dp(17.0),
            p.muted,
            600,
            1,
        );
        self.hits.push(HitZone {
            x: reset_x,
            y: ctrl_cy - btn_h * 0.5,
            w: reset_w,
            h: btn_h,
            action: HitAction::ResetTimer,
        });

        // --- Legal Footer ---
        let mut foot_col = p.muted;
        foot_col[3] = 0.85;
        let foot_size = dp(11.5);
        let max_foot_chars = ((wf - dp(32.0)) / dp(6.4)).max(24.0) as usize;
        let mut lines: Vec<String> = Vec::with_capacity(5);
        lines.push("By BusyaTM - protect your privacy".to_string());
        wrap_into(t.law, max_foot_chars, &mut lines);
        wrap_into(t.tm, max_foot_chars, &mut lines);

        let line_h = dp(16.5);
        let mut fy = hf - dp(24.0) - (lines.len().saturating_sub(1) as f32) * line_h;
        for line in &lines {
            r.draw_text(jni, line, wf * 0.5, fy, foot_size, foot_col, 400, 1);
            fy += line_h;
        }

        // Prevent unused warning on header_h
        let _ = header_h;

        // --- Active Modal ---
        match self.modal {
            Modal::None => {}
            Modal::TimeInput => self.render_time_modal(r, jni, wf, hf, dp),
            Modal::Settings => self.render_settings_modal(r, jni, wf, hf, dp),
            Modal::LanguagePicker => self.render_lang_picker(r, jni, wf, hf, dp),
        }

        self.dirty = false;
    }

    fn render_time_modal(
        &mut self,
        r: &mut Renderer,
        jni: &JniBridge,
        wf: f32,
        hf: f32,
        dp: impl Fn(f32) -> f32,
    ) {
        let p = self.theme.palette();
        let t = i18n::by_index(self.lang_idx);

        // Backdrop
        r.fill_rect(0.0, 0.0, wf, hf, 0.0, p.overlay);
        self.hits.push(HitZone {
            x: 0.0,
            y: 0.0,
            w: wf,
            h: hf,
            action: HitAction::ModalBgDismiss,
        });

        let mw = (wf - dp(32.0)).min(dp(380.0));
        let mh = dp(430.0);
        let mx = (wf - mw) * 0.5;
        let my = (hf - mh) * 0.5;

        r.draw_rect(mx, my, mw, mh, dp(20.0), dp(1.0), p.modal_bg, p.border);
        // Swallow taps inside modal card so they don't dismiss
        self.hits.push(HitZone {
            x: mx,
            y: my,
            w: mw,
            h: mh,
            action: HitAction::SelectField(self.active_field),
        });

        let pad = dp(20.0);
        let title_y = my + dp(34.0);
        r.draw_text(jni, t.prompt, mx + pad, title_y, dp(20.0), p.text, 600, 0);

        // Close button
        let close_cx = mx + mw - dp(30.0);
        r.draw_text(jni, "×", close_cx, title_y, dp(28.0), p.muted, 400, 1);
        self.hits.push(HitZone {
            x: close_cx - dp(22.0),
            y: title_y - dp(22.0),
            w: dp(44.0),
            h: dp(44.0),
            action: HitAction::CloseModal,
        });

        // 3 time columns (H : M : S)
        let box_w = dp(74.0);
        let box_h = dp(58.0);
        let colon_w = dp(20.0);
        let row_w = box_w * 3.0 + colon_w * 2.0;
        let rx = mx + (mw - row_w) * 0.5;
        let ry = my + dp(70.0);
        let vals = [self.inp_h, self.inp_m, self.inp_s];
        let labels = [t.h, t.m, t.s];

        for i in 0..3 {
            let bx = rx + (i as f32) * (box_w + colon_w);
            let active = self.active_field == i as u8;
            let border_col = if active { p.text } else { p.border };
            let border_w = if active { dp(2.0) } else { dp(1.0) };
            r.draw_rect(bx, ry, box_w, box_h, dp(12.0), border_w, p.input_bg, border_col);

            let num_str = format!("{:02}", vals[i]);
            r.draw_text(
                jni,
                &num_str,
                bx + box_w * 0.5,
                ry + box_h * 0.5,
                dp(28.0),
                p.text,
                400,
                1,
            );
            self.hits.push(HitZone {
                x: bx,
                y: ry,
                w: box_w,
                h: box_h,
                action: HitAction::SelectField(i as u8),
            });

            // +/- mini steppers directly below label
            r.draw_text(
                jni,
                labels[i],
                bx + box_w * 0.5,
                ry + box_h + dp(14.0),
                dp(11.0),
                p.muted,
                500,
                1,
            );

            let step_y = ry + box_h + dp(28.0);
            let sw = box_w * 0.46;
            let sh = dp(26.0);
            r.draw_rect(bx, step_y, sw, sh, dp(7.0), dp(1.0), p.input_bg, p.border);
            r.draw_text(jni, "−", bx + sw * 0.5, step_y + sh * 0.5, dp(16.0), p.text, 600, 1);
            self.hits.push(HitZone {
                x: bx,
                y: step_y,
                w: sw,
                h: sh,
                action: HitAction::StepField(i as u8, -1),
            });

            let px_x = bx + box_w - sw;
            r.draw_rect(px_x, step_y, sw, sh, dp(7.0), dp(1.0), p.input_bg, p.border);
            r.draw_text(jni, "+", px_x + sw * 0.5, step_y + sh * 0.5, dp(16.0), p.text, 600, 1);
            self.hits.push(HitZone {
                x: px_x,
                y: step_y,
                w: sw,
                h: sh,
                action: HitAction::StepField(i as u8, 1),
            });

            if i < 2 {
                r.draw_text(
                    jni,
                    ":",
                    bx + box_w + colon_w * 0.5,
                    ry + box_h * 0.5,
                    dp(28.0),
                    p.text,
                    300,
                    1,
                );
            }
        }

        // Compact numeric keypad (4 rows x 3 cols)
        let kp_top = ry + box_h + dp(68.0);
        let kp_gap = dp(8.0);
        let kw = (mw - pad * 2.0 - kp_gap * 2.0) / 3.0;
        let kh = dp(38.0);
        let keys: [(Option<i64>, &str); 12] = [
            (Some(1), "1"),
            (Some(2), "2"),
            (Some(3), "3"),
            (Some(4), "4"),
            (Some(5), "5"),
            (Some(6), "6"),
            (Some(7), "7"),
            (Some(8), "8"),
            (Some(9), "9"),
            (None, "C"),
            (Some(0), "0"),
            (Some(-1), "⌫"),
        ];
        for (idx, (val, label)) in keys.iter().enumerate() {
            let col = (idx % 3) as f32;
            let row = (idx / 3) as f32;
            let kx = mx + pad + col * (kw + kp_gap);
            let ky = kp_top + row * (kh + kp_gap);
            r.draw_rect(kx, ky, kw, kh, dp(10.0), dp(1.0), p.input_bg, p.border);
            r.draw_text(jni, label, kx + kw * 0.5, ky + kh * 0.5, dp(17.0), p.text, 500, 1);
            let act = match val {
                Some(-1) => HitAction::KeypadBackspace,
                Some(d) => HitAction::KeypadDigit(*d),
                None => HitAction::StepField(self.active_field, -999),
            };
            self.hits.push(HitZone {
                x: kx,
                y: ky,
                w: kw,
                h: kh,
                action: act,
            });
        }

        // OK Button
        let ok_y = my + mh - dp(62.0);
        let ok_h = dp(46.0);
        r.fill_rect(mx + pad, ok_y, mw - pad * 2.0, ok_h, dp(12.0), p.text);
        r.draw_text(jni, "OK", mx + mw * 0.5, ok_y + ok_h * 0.5, dp(17.0), p.bg, 700, 1);
        self.hits.push(HitZone {
            x: mx + pad,
            y: ok_y,
            w: mw - pad * 2.0,
            h: ok_h,
            action: HitAction::SaveTime,
        });
    }

    fn render_settings_modal(
        &mut self,
        r: &mut Renderer,
        jni: &JniBridge,
        wf: f32,
        hf: f32,
        dp: impl Fn(f32) -> f32,
    ) {
        let p = self.theme.palette();
        let t = i18n::by_index(self.lang_idx);

        r.fill_rect(0.0, 0.0, wf, hf, 0.0, p.overlay);
        self.hits.push(HitZone {
            x: 0.0,
            y: 0.0,
            w: wf,
            h: hf,
            action: HitAction::ModalBgDismiss,
        });

        let mw = (wf - dp(32.0)).min(dp(390.0));
        let mh = dp(450.0);
        let mx = (wf - mw) * 0.5;
        let my = (hf - mh) * 0.5;

        r.draw_rect(mx, my, mw, mh, dp(20.0), dp(1.0), p.modal_bg, p.border);
        self.hits.push(HitZone {
            x: mx,
            y: my,
            w: mw,
            h: mh,
            action: HitAction::OpenSettings,
        });

        let pad = dp(22.0);
        let content_w = mw - pad * 2.0;
        let mut cy = my + dp(34.0);

        // Header
        r.draw_text(jni, t.settings, mx + pad, cy, dp(21.0), p.text, 600, 0);
        let close_cx = mx + mw - dp(30.0);
        r.draw_text(jni, "×", close_cx, cy, dp(28.0), p.muted, 400, 1);
        self.hits.push(HitZone {
            x: close_cx - dp(22.0),
            y: cy - dp(22.0),
            w: dp(44.0),
            h: dp(44.0),
            action: HitAction::CloseModal,
        });

        // Theme selector
        cy += dp(40.0);
        r.draw_text(jni, t.theme, mx + pad, cy, dp(13.5), p.muted, 500, 0);
        cy += dp(16.0);
        let t_gap = dp(8.0);
        let tw = (content_w - t_gap * 2.0) / 3.0;
        let th = dp(42.0);
        let theme_labels = [t.t_light, t.t_dark, t.t_blue];
        for i in 0..3 {
            let tx = mx + pad + (i as f32) * (tw + t_gap);
            let selected = self.theme as usize == i;
            let fill = if selected { p.text } else { p.input_bg };
            let text_col = if selected { p.bg } else { p.text };
            let b_col = if selected { p.text } else { p.border };
            r.draw_rect(tx, cy, tw, th, dp(11.0), dp(1.2), fill, b_col);
            r.draw_text(jni, theme_labels[i], tx + tw * 0.5, cy + th * 0.5, dp(12.5), text_col, 600, 1);
            self.hits.push(HitZone {
                x: tx,
                y: cy,
                w: tw,
                h: th,
                action: HitAction::SelectTheme(i),
            });
        }

        // Language selector dropdown button
        cy += th + dp(28.0);
        r.draw_text(jni, t.lang, mx + pad, cy, dp(13.5), p.muted, 500, 0);
        cy += dp(16.0);
        let lh = dp(46.0);
        r.draw_rect(mx + pad, cy, content_w, lh, dp(12.0), dp(1.0), p.input_bg, p.border);
        r.draw_text(jni, t.label, mx + pad + dp(14.0), cy + lh * 0.5, dp(15.5), p.text, 500, 0);
        r.draw_text(jni, "▾", mx + pad + content_w - dp(18.0), cy + lh * 0.5, dp(16.0), p.muted, 600, 1);
        self.hits.push(HitZone {
            x: mx + pad,
            y: cy,
            w: content_w,
            h: lh,
            action: HitAction::OpenLangPicker,
        });

        // Time units 2x2 grid
        cy += lh + dp(28.0);
        r.draw_text(jni, t.units, mx + pad, cy, dp(13.5), p.muted, 500, 0);
        cy += dp(18.0);
        let unit_items = [
            (0u8, t.h, self.units.hours),
            (1u8, t.m, self.units.minutes),
            (2u8, t.s, self.units.seconds),
            (3u8, t.ms, self.units.millis),
        ];
        let uw = content_w * 0.5;
        let uh = dp(40.0);
        for (idx, (id, label, checked)) in unit_items.iter().enumerate() {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            let ux = mx + pad + col * uw;
            let uy = cy + row * uh;
            let box_sz = dp(22.0);
            let by = uy + (uh - box_sz) * 0.5;

            if *checked {
                r.fill_rect(ux, by, box_sz, box_sz, dp(6.0), p.text);
                r.draw_text(jni, "✓", ux + box_sz * 0.5, by + box_sz * 0.5, dp(14.0), p.bg, 700, 1);
            } else {
                r.draw_rect(ux, by, box_sz, box_sz, dp(6.0), dp(1.5), p.input_bg, p.border);
            }
            r.draw_text(jni, label, ux + box_sz + dp(10.0), uy + uh * 0.5, dp(14.5), p.text, 400, 0);
            self.hits.push(HitZone {
                x: ux,
                y: uy,
                w: uw,
                h: uh,
                action: HitAction::ToggleUnit(*id),
            });
        }

        // GitHub Link
        let gh_y = my + mh - dp(44.0);
        r.draw_text(jni, t.gh, mx + mw * 0.5, gh_y, dp(14.0), p.text, 600, 1);
        r.fill_rect(mx + mw * 0.5 - dp(72.0), gh_y + dp(11.0), dp(144.0), dp(1.2), 0.0, p.muted);
        r.draw_text(
            jni,
            "github.com/berestnevnikolaj671-kot/BusyaTimerNEW",
            mx + mw * 0.5,
            gh_y + dp(23.0),
            dp(10.0),
            p.muted,
            400,
            1,
        );
        self.hits.push(HitZone {
            x: mx + pad,
            y: gh_y - dp(18.0),
            w: content_w,
            h: dp(50.0),
            action: HitAction::OpenGithub,
        });
    }

    fn render_lang_picker(
        &mut self,
        r: &mut Renderer,
        jni: &JniBridge,
        wf: f32,
        hf: f32,
        dp: impl Fn(f32) -> f32,
    ) {
        let p = self.theme.palette();
        let t = i18n::by_index(self.lang_idx);

        r.fill_rect(0.0, 0.0, wf, hf, 0.0, p.overlay);
        self.hits.push(HitZone {
            x: 0.0,
            y: 0.0,
            w: wf,
            h: hf,
            action: HitAction::CloseLangPicker,
        });

        let mw = (wf - dp(32.0)).min(dp(390.0));
        let mh = (hf - dp(80.0)).min(dp(560.0));
        let mx = (wf - mw) * 0.5;
        let my = (hf - mh) * 0.5;

        r.draw_rect(mx, my, mw, mh, dp(20.0), dp(1.0), p.modal_bg, p.border);

        let pad = dp(20.0);
        let head_h = dp(58.0);
        r.draw_text(jni, t.lang, mx + pad, my + head_h * 0.5, dp(20.0), p.text, 600, 0);
        let close_cx = mx + mw - dp(30.0);
        r.draw_text(jni, "×", close_cx, my + head_h * 0.5, dp(28.0), p.muted, 400, 1);
        self.hits.push(HitZone {
            x: close_cx - dp(22.0),
            y: my + head_h * 0.5 - dp(22.0),
            w: dp(44.0),
            h: dp(44.0),
            action: HitAction::CloseLangPicker,
        });

        // Divider
        r.fill_rect(mx + pad, my + head_h, mw - pad * 2.0, dp(1.0), 0.0, p.border);

        let list_y = my + head_h + dp(6.0);
        let list_h = mh - head_h - dp(18.0);
        let row_h = dp(48.0);
        let total_content_h = LANGUAGES.len() as f32 * row_h;
        self.max_lang_scroll = (total_content_h - list_h).max(0.0);
        self.lang_scroll = self.lang_scroll.clamp(0.0, self.max_lang_scroll);

        r.push_scissor(mx + dp(4.0), list_y, mw - dp(8.0), list_h);
        for (i, lang) in LANGUAGES.iter().enumerate() {
            let ry = list_y + (i as f32) * row_h - self.lang_scroll;
            if ry + row_h < list_y || ry > list_y + list_h {
                continue;
            }
            if i == self.lang_idx {
                r.fill_rect(mx + dp(12.0), ry + dp(2.0), mw - dp(24.0), row_h - dp(4.0), dp(10.0), p.accent_active);
            }
            r.draw_text(
                jni,
                lang.label,
                mx + pad + dp(4.0),
                ry + row_h * 0.5,
                dp(16.0),
                p.text,
                if i == self.lang_idx { 700 } else { 400 },
                0,
            );
            if i == self.lang_idx {
                r.draw_text(jni, "✓", mx + mw - pad - dp(6.0), ry + row_h * 0.5, dp(16.0), p.text, 700, 2);
            }

            // Clip hit zone vertically to visible list viewport
            let vis_top = ry.max(list_y);
            let vis_bot = (ry + row_h).min(list_y + list_h);
            if vis_bot > vis_top {
                self.hits.push(HitZone {
                    x: mx + dp(8.0),
                    y: vis_top,
                    w: mw - dp(16.0),
                    h: vis_bot - vis_top,
                    action: HitAction::SelectLang(i),
                });
            }
        }
        r.pop_scissor();
    }

    fn save_prefs(&self) {
        let Some(ref path) = self.prefs_path else {
            return;
        };
        let lang_code = i18n::by_index(self.lang_idx).code;
        let data = format!(
            "theme={}\nlang={}\nh={}\nm={}\ns={}\nms={}\ninitial_ms={}\n",
            self.theme.code(),
            lang_code,
            self.units.hours as u8,
            self.units.minutes as u8,
            self.units.seconds as u8,
            self.units.millis as u8,
            self.timer.initial_ms
        );
        let _ = fs::write(path, data);
    }

    fn load_prefs(&mut self) {
        let Some(ref path) = self.prefs_path else {
            return;
        };
        let Ok(content) = fs::read_to_string(path) else {
            return;
        };
        for line in content.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "theme" => self.theme = ThemeKind::from_code(v),
                "lang" => self.lang_idx = i18n::index_of_code(v),
                "h" => self.units.hours = v.trim() == "1",
                "m" => self.units.minutes = v.trim() == "1",
                "s" => self.units.seconds = v.trim() == "1",
                "ms" => self.units.millis = v.trim() == "1",
                "initial_ms" => {
                    if let Ok(ms) = v.trim().parse::<i64>() {
                        if ms > 0 {
                            self.timer = TimerEngine::new(ms);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn wrap_into(text: &str, max_chars: usize, out: &mut Vec<String>) {
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let cur_len = cur.chars().count();
        let word_len = word.chars().count();
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur_len + 1 + word_len <= max_chars {
            cur.push(' ');
            cur.push_str(word);
        } else {
            out.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
}
