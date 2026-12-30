//! Виджеты в виртуальных координатах 1280x720, масштабируются под окно.
use macroquad::prelude::*;
use std::collections::HashMap;

pub const INK: Color = Color::new(0.20, 0.12, 0.30, 1.0);
pub const PINK: Color = Color::new(1.0, 0.29, 0.55, 1.0);
pub const YELLOW_BG: Color = Color::new(1.0, 0.99, 0.60, 1.0);

pub struct Ui {
    pub font: Font,
    anim: HashMap<String, f32>,
    pub clicked_any: bool,
    pub fade: f32,
}

pub fn view() -> (f32, Vec2) {
    let s = (screen_width() / 1280.0).min(screen_height() / 720.0);
    (
        s,
        vec2(
            (screen_width() - 1280.0 * s) / 2.0,
            (screen_height() - 720.0 * s) / 2.0,
        ),
    )
}

pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let (s, o) = view();
    let (x, y, w, h, r) = (
        o.x + x * s,
        o.y + y * s,
        w * s,
        h * s,
        (r * s).min(w * s / 2.0).min(h * s / 2.0),
    );
    // Без наложения частей, чтобы полупрозрачные цвета не давали швов.
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    for (cx, cy, a) in [
        (x + r, y + r, 180.0),
        (x + w - r, y + r, 270.0),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
    ] {
        draw_arc(cx, cy, 12, 0.0, a, r, 90.0, c);
    }
}

impl Ui {
    pub fn new(font: Font) -> Self {
        Ui {
            font,
            anim: HashMap::new(),
            clicked_any: false,
            fade: 1.0,
        }
    }
    pub fn mouse() -> Vec2 {
        let (s, o) = view();
        (Vec2::from(mouse_position()) - o) / s
    }
    /// Текст с центром в (x, y).
    pub fn text(&self, t: &str, x: f32, y: f32, size: f32, color: Color) {
        let (s, o) = view();
        let fs = (size * s).max(1.0) as u16;
        let m = measure_text(t, Some(&self.font), fs, 1.0);
        draw_text_ex(
            t,
            o.x + x * s - m.width / 2.0,
            o.y + y * s + size * s * 0.35,
            TextParams {
                font: Some(&self.font),
                font_size: fs,
                color,
                ..Default::default()
            },
        );
    }
    pub fn button(&mut self, label: &str, r: Rect, enabled: bool, selected: bool) -> bool {
        let hover = enabled && r.contains(Self::mouse());
        let key = format!("{label}{}{}", r.x, r.y);
        let a = self.anim.entry(key).or_insert(0.0);
        *a += ((hover as u8 as f32) - *a) * (get_frame_time() * 12.0).min(1.0);
        let a = *a;
        let down = hover && is_mouse_button_down(MouseButton::Left);
        let (gx, gy) = (a * 8.0, a * 4.0);
        let lift = if down { 2.0 } else { -3.0 * a };
        let (bg, fg) = match (enabled, selected) {
            (false, _) => (
                Color::new(0.82, 0.80, 0.62, 1.0),
                Color::new(0.5, 0.48, 0.4, 1.0),
            ),
            (true, true) => (PINK, WHITE),
            (true, false) => (Color::new(1.0, 1.0, 1.0 - a * 0.12, 1.0), INK),
        };
        rounded(
            r.x - gx,
            r.y - gy + 7.0,
            r.w + 2.0 * gx,
            r.h + 2.0 * gy,
            22.0,
            Color::new(0.3, 0.2, 0.0, 0.16),
        );
        rounded(
            r.x - gx,
            r.y - gy + lift,
            r.w + 2.0 * gx,
            r.h + 2.0 * gy,
            22.0,
            bg,
        );
        self.text(
            label,
            r.x + r.w / 2.0,
            r.y + r.h / 2.0 + lift,
            (r.h * 0.42).min(34.0) + a * 2.0,
            fg,
        );
        let click = hover && is_mouse_button_pressed(MouseButton::Left);
        self.clicked_any |= click;
        click
    }
    pub fn field(&mut self, value: &mut String, r: Rect, max: usize) {
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && value.chars().count() < max && !is_key_down(KeyCode::LeftControl)
            {
                value.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            value.pop();
        }
        if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::V) {
            if let Some(t) = macroquad::miniquad::window::clipboard_get() {
                value.extend(t.trim().chars().filter(|c| !c.is_control()));
                *value = value.chars().take(max).collect();
            }
        }
        rounded(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 19.0, PINK);
        rounded(r.x, r.y, r.w, r.h, 16.0, WHITE);
        let caret = if get_time() % 1.0 < 0.5 { "|" } else { " " };
        self.text(
            &format!("{value}{caret}"),
            r.x + r.w / 2.0,
            r.y + r.h / 2.0,
            30.0,
            INK,
        );
    }
}
