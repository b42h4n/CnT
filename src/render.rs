//! Отрисовка арены в стиле референса и эффекты.
use crate::ui::{Ui, INK, YELLOW_BG};
use caramelt_n_taffy::arena::{side, RAIL_DIST, RAIL_HALF, VERTEX};
use caramelt_n_taffy::game::{Event, Phase, World};
use caramelt_n_taffy::obstacles::{POSTS, POST_R};
use caramelt_n_taffy::physics::{BALL_R, V2};
use caramelt_n_taffy::player::PADDLE_R;
use macroquad::prelude::*;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}
/// (основной, светлый, обводка)
pub const COLORS: [(Color, Color, Color); 4] = [
    (rgb(255, 75, 135), rgb(255, 163, 194), rgb(176, 23, 86)),
    (rgb(15, 198, 217), rgb(145, 238, 255), rgb(18, 82, 110)),
    (rgb(245, 205, 20), rgb(255, 236, 130), rgb(150, 115, 0)),
    (rgb(110, 205, 55), rgb(180, 240, 130), rgb(55, 125, 25)),
];

#[derive(Default)]
pub struct Fx {
    particles: Vec<(Vec2, Vec2, f32, Color)>,
    posts: [f32; 4],
    goals: [f32; 4],
}

impl Fx {
    pub fn event(&mut self, e: &Event, w: &World) {
        let ball = vec2(w.ball.pos.x, w.ball.pos.y);
        let (at, color, n) = match *e {
            Event::Post(i) => {
                self.posts[i as usize % 4] = 0.25;
                (ball, rgb(250, 180, 20), 6)
            }
            Event::Paddle(i) => (ball, COLORS[i as usize % 4].0, 10),
            Event::Goal(i) => {
                self.goals[i as usize % 4] = 0.6;
                let p = side(i as usize).n * RAIL_DIST;
                (vec2(p.x, p.y), COLORS[i as usize % 4].0, 40)
            }
            Event::Wall => (ball, rgb(255, 160, 190), 4),
            Event::Launch => return,
        };
        for k in 0..n {
            let a = k as f32 * 2.399;
            let speed = 60.0 + (k * 37 % 160) as f32;
            self.particles
                .push((at, vec2(a.cos(), a.sin()) * speed, 0.5, color));
        }
    }
    pub fn update(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.0 += p.1 * dt;
            p.2 -= dt;
        }
        self.particles.retain(|p| p.2 > 0.0);
        for t in self.posts.iter_mut().chain(self.goals.iter_mut()) {
            *t = (*t - dt).max(0.0);
        }
    }
}

pub fn background() {
    clear_background(YELLOW_BG);
    let c = Color::new(0.95, 0.88, 0.35, 0.13);
    let step = (screen_height() / 4.2).max(80.0);
    let drift = get_time() as f32 * 0.05;
    for i in 0..(screen_width() / step) as i32 + 2 {
        for j in 0..6 {
            let p = vec2(i as f32 * step, j as f32 * step + step * 0.3);
            draw_circle_lines(p.x, p.y, step * 0.26, step * 0.04, c);
            for k in 0..6 {
                let a = drift + k as f32 * 1.047;
                draw_line(
                    p.x,
                    p.y,
                    p.x + a.cos() * step * 0.22,
                    p.y + a.sin() * step * 0.22,
                    step * 0.035,
                    c,
                );
            }
        }
    }
}

fn camera() -> (f32, Vec2) {
    let s = (screen_width() / 1150.0).min(screen_height() / 690.0);
    (s, vec2(screen_width() / 2.0, screen_height() / 2.0))
}
fn scr(p: V2) -> Vec2 {
    let (s, o) = camera();
    o + vec2(p.x, p.y) * s
}
fn line(a: V2, b: V2, width: f32, c: Color) {
    let (s, _) = camera();
    let (a, b) = (scr(a), scr(b));
    draw_line(a.x, a.y, b.x, b.y, width * s, c);
    draw_circle(a.x, a.y, width * s / 2.0, c);
    draw_circle(b.x, b.y, width * s / 2.0, c);
}
fn circle(p: V2, r: f32, c: Color) {
    let q = scr(p);
    draw_poly(q.x, q.y, 48, r * camera().0, 0.0, c);
}

pub fn draw_default_paddle_preview(
    center: Vec2,
    radius: f32,
    main: Color,
    light: Color,
    dark: Color,
) {
    draw_poly(center.x, center.y, 48, radius, 0.0, dark);
    draw_poly(
        center.x,
        center.y,
        48,
        radius - radius * 8.0 / 53.0,
        0.0,
        main,
    );

    for k in 0..6 {
        let a = k as f32 * 1.047;
        let tip = |angle: f32| {
            vec2(
                center.x + angle.cos() * radius * 43.0 / 53.0,
                center.y + angle.sin() * radius * 43.0 / 53.0,
            )
        };
        draw_triangle(center, tip(a), tip(a + 0.5), light);
    }
}

pub fn arena(ui: &Ui, w: &World, fx: &Fx, seats: usize, me: usize, skin: Option<&Texture2D>) {
    for i in 0..4 {
        let s = side(i);
        let (a, b) = (
            s.n * RAIL_DIST - s.d * RAIL_HALF,
            s.n * RAIL_DIST + s.d * RAIL_HALF,
        );
        if w.lives[i] > 0 {
            line(a, b, 16.0, rgb(175, 40, 240));
            line(a, b, 8.0, rgb(100, 200, 195));
        }
        if fx.goals[i] > 0.0 {
            line(a, b, 20.0, Color::new(1.0, 1.0, 1.0, fx.goals[i] / 0.6));
        }
        if w.lives[i] == 0 {
            // Полосатая конфетная стена вместо ворот.
            let c = s.n * (VERTEX * std::f32::consts::FRAC_1_SQRT_2);
            let (a, b) = (c - s.d * 197.0, c + s.d * 197.0);
            line(a, b, 26.0, rgb(65, 180, 165));
            line(a, b, 18.0, rgb(255, 160, 190));
            for k in 0..9 {
                let m = a + s.d * (30.0 + k as f32 * 40.0);
                line(
                    m + (s.n - s.d) * 6.0,
                    m - (s.n - s.d) * 6.0,
                    9.0,
                    rgb(250, 185, 35),
                );
            }
        }
    }
    for (i, &p) in POSTS.iter().enumerate() {
        let r = POST_R * (1.0 + fx.posts[i]);
        circle(p, r, rgb(245, 30, 110));
        circle(p, r * 0.65, rgb(250, 190, 30));
    }
    for i in 0..seats {
        if w.lives[i] == 0 {
            continue;
        }
        let (main, light, dark) = COLORS[i];
        let p = w.paddles[i].pos(i);
        let custom_skin = i == me && skin.is_some();
        if let Some(texture) = if custom_skin { skin } else { None } {
            let q = scr(p);
            let size = PADDLE_R * 2.0 * camera().0;
            draw_texture_ex(
                texture,
                q.x - size / 2.0,
                q.y - size / 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                },
            );
        } else {
            circle(p, PADDLE_R, dark);
            circle(p, PADDLE_R - 8.0, main);
            let spin = w.paddles[i].t * 5.0;
            for k in 0..6 {
                let a = spin + k as f32 * 1.047;
                let tip = |a: f32, r: f32| scr(p + V2::new(a.cos(), a.sin()) * r);
                draw_triangle(scr(p), tip(a, 43.0), tip(a + 0.5, 43.0), light);
            }
        }
        // Пилюля с жизнями.
        let s = side(i);
        let c = s.n * 325.0 - s.d * 40.0;
        line(c - s.d * 34.0, c + s.d * 34.0, 34.0, dark);
        line(c - s.d * 34.0, c + s.d * 34.0, 24.0, main);
        for k in 0..w.lives[i] {
            circle(c + s.d * (k as f32 * 30.0 - 30.0), 8.0, light);
        }
    }
    match w.phase {
        Phase::Serve { left, dir } => {
            let pulse = 1.0 + (get_time() as f32 * 9.0).sin() * 0.08;
            let side_v = V2::new(-dir.y, dir.x);
            let base = dir * (34.0 * pulse);
            draw_triangle(
                scr(dir * (62.0 * pulse)),
                scr(base + side_v * 14.0),
                scr(base - side_v * 14.0),
                rgb(215, 20, 100),
            );
            circle(V2::new(0.0, 0.0), BALL_R, rgb(55, 75, 70));
            circle(V2::new(0.0, 0.0), BALL_R - 4.0, rgb(140, 185, 160));
            ui.text(
                &format!("{}", (left / 0.5).ceil() as i32),
                640.0,
                300.0,
                56.0,
                INK,
            );
        }
        Phase::Play => {
            circle(w.ball.pos, BALL_R, rgb(55, 75, 70));
            circle(w.ball.pos, BALL_R - 4.0, rgb(140, 185, 160));
        }
        Phase::Over { .. } => {}
    }
    for p in &fx.particles {
        let q = scr(V2::new(p.0.x, p.0.y));
        draw_circle(q.x, q.y, 7.0 * p.2 * camera().0 + 1.0, p.3);
    }
}
