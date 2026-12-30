use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V2 {
        let l = self.len();
        if l > 1e-5 {
            self * (1.0 / l)
        } else {
            V2::new(1.0, 0.0)
        }
    }
    pub fn rotate(self, a: f32) -> V2 {
        V2::new(
            self.x * a.cos() - self.y * a.sin(),
            self.x * a.sin() + self.y * a.cos(),
        )
    }
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}

pub const BALL_R: f32 = 17.0;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Ball {
    pub pos: V2,
    pub vel: V2,
}

/// Отражает мяч от круга. `surface` — скорость поверхности круга. Возвращает true при ударе.
pub fn bounce_circle(ball: &mut Ball, center: V2, radius: f32, surface: V2) -> bool {
    let delta = ball.pos - center;
    let min = radius + BALL_R;
    if delta.len() >= min {
        return false;
    }
    let n = delta.norm();
    ball.pos = center + n * min;
    let approach = (ball.vel - surface).dot(n);
    if approach >= 0.0 {
        return false;
    }
    let speed = ball.vel.len();
    ball.vel = (ball.vel - n * (2.0 * approach)).norm() * speed;
    true
}

/// Отражает мяч от квадрата со стороной 2*half, повёрнутого вдоль ворот
/// (`n` — к воротам, `d` — вдоль рельса). Возвращает true при ударе.
pub fn bounce_square(ball: &mut Ball, center: V2, n: V2, d: V2, half: f32, surface: V2) -> bool {
    let delta = ball.pos - center;
    let (u, v) = (delta.dot(d), delta.dot(n));
    let (cu, cv) = (u.clamp(-half, half), v.clamp(-half, half));
    let outside = V2::new(u - cu, v - cv);
    let dist = outside.len();
    if dist >= BALL_R {
        return false;
    }
    let normal = if dist > 1e-4 {
        (d * outside.x + n * outside.y) * (1.0 / dist)
    } else if half - u.abs() < half + v {
        d * u.signum()
    } else {
        // Центр внутри квадрата: выталкиваем в поле, а не в ворота.
        n * -1.0
    };
    let depth = if dist > 1e-4 {
        BALL_R - dist
    } else if half - u.abs() < half + v {
        half - u.abs() + BALL_R
    } else {
        half + v + BALL_R
    };
    ball.pos = ball.pos + normal * depth;
    let approach = (ball.vel - surface).dot(normal);
    if approach >= 0.0 {
        return false;
    }
    let speed = ball.vel.len();
    ball.vel = (ball.vel - normal * (2.0 * approach)).norm() * speed;
    true
}

/// Маленький генератор xorshift: отдельная зависимость не нужна.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next_f32(&mut self) -> f32 {
        self.0 |= 1;
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next_f32()
    }
}
