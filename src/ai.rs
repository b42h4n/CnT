//! Боты. У них та же одна кнопка, что и у человека.
use crate::arena::{side, RAIL_DIST, SIDE_DIST, TRAVEL_HALF};
use crate::game::{Event, Phase, World, STEP};
use crate::physics::{Rng, V2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

pub struct Bot {
    pub seat: usize,
    level: Difficulty,
    think: f32,
    target: f32,
    held: bool,
    rng: Rng,
}

impl Bot {
    pub fn new(seat: usize, level: Difficulty, seed: u64) -> Self {
        Bot {
            seat,
            level,
            think: 0.0,
            target: 0.5,
            held: false,
            rng: Rng(seed),
        }
    }

    /// Прогон копии мира вперёд: учитывает стойки, стены и фишки соперников.
    fn predict(&self, world: &World, horizon: f32) -> Option<f32> {
        let mut w = world.clone();
        w.lives[self.seat] = w.lives[self.seat].max(1);
        let s = side(self.seat);
        // Убираем собственную фишку с пути, чтобы найти точку прилёта.
        w.paddles[self.seat].t = 0.0;
        w.paddles[self.seat].held = false;
        let mut events: Vec<Event> = Vec::new();
        let mut t = 0.0;
        while t < horizon {
            let p: V2 = w.ball.pos;
            if p.dot(s.n) > SIDE_DIST - 45.0 && w.ball.vel.dot(s.n) > 0.0 {
                return Some(p.dot(s.d) * (RAIL_DIST / p.dot(s.n).max(1.0)).min(1.15));
            }
            w.step(STEP, &mut events);
            if events.iter().any(|e| matches!(e, Event::Goal(_))) {
                return None;
            }
            events.clear();
            t += STEP;
        }
        None
    }

    pub fn update(&mut self, world: &World, dt: f32) -> bool {
        let (delay, horizon, error, idle) = match self.level {
            Difficulty::Easy => (0.35, 0.6, 75.0, 0.2),
            Difficulty::Normal => (0.16, 1.3, 35.0, 0.45),
            Difficulty::Hard => (0.05, 3.0, 8.0, 0.5),
        };
        self.think -= dt;
        if self.think <= 0.0 {
            self.think = delay;
            let found = if matches!(world.phase, Phase::Play) {
                self.predict(world, horizon)
            } else {
                None
            };
            self.target = match found {
                Some(s) => {
                    let aim = s + self.rng.range(-error, error);
                    ((aim + TRAVEL_HALF) / (2.0 * TRAVEL_HALF)).clamp(0.0, 1.0)
                }
                None => idle,
            };
        }
        let t = world.paddles[self.seat].t;
        // Гистерезис, чтобы кнопка не дребезжала у цели.
        if t < self.target - 0.04 {
            self.held = true;
        } else if t > self.target + 0.04 {
            self.held = false;
        }
        self.held
    }
}
