//! Правила матча. Не зависит ни от графики, ни от сети.
use crate::arena::{side, NORMALS, SIDE_DIST};
use crate::obstacles::{POSTS, POST_R};
use crate::physics::{bounce_circle, bounce_square, Ball, Rng, BALL_R, V2};
use crate::player::{Paddle, HITBOX_HALF};
use serde::{Deserialize, Serialize};

pub const MAX_LIVES: u8 = 3;
pub const SERVE_TIME: f32 = 1.5;
pub const STEP: f32 = 1.0 / 120.0;
const START_SPEED: f32 = 290.0;
const MAX_SPEED: f32 = 620.0;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Phase {
    Serve { left: f32, dir: V2 },
    Play,
    Over { winner: Option<u8> },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Event {
    Wall,
    Post(u8),
    Paddle(u8),
    Goal(u8),
    Launch,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub ball: Ball,
    pub paddles: [Paddle; 4],
    pub lives: [u8; 4],
    pub phase: Phase,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug)]
pub struct World {
    pub ball: Ball,
    pub paddles: [Paddle; 4],
    /// 0 = на этой стороне стена (игрока нет или он выбыл).
    pub lives: [u8; 4],
    pub phase: Phase,
    pub rng: Rng,
    idle: f32,
}

impl World {
    pub fn new(seats: &[usize], seed: u64) -> Self {
        let mut lives = [0; 4];
        for &s in seats.iter().filter(|&&s| s < 4) {
            lives[s] = MAX_LIVES;
        }
        let mut w = World {
            ball: Ball {
                pos: V2::new(0.0, 0.0),
                vel: V2::new(0.0, 0.0),
            },
            paddles: [Paddle::new(); 4],
            lives,
            phase: Phase::Play,
            rng: Rng(seed),
            idle: 0.0,
        };
        w.serve();
        w
    }

    pub fn alive(&self) -> Vec<usize> {
        (0..4).filter(|&i| self.lives[i] > 0).collect()
    }

    fn serve(&mut self) {
        self.ball = Ball {
            pos: V2::new(0.0, 0.0),
            vel: V2::new(0.0, 0.0),
        };
        self.idle = 0.0;
        let alive = self.alive();
        self.phase = if alive.len() < 2 {
            Phase::Over {
                winner: alive.first().map(|&s| s as u8),
            }
        } else {
            let pick = (self.rng.next_f32() * alive.len() as f32) as usize;
            let target = alive[pick.min(alive.len() - 1)];
            let spread =
                self.rng.range(0.12, 0.38) * if self.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            Phase::Serve {
                left: SERVE_TIME,
                dir: NORMALS[target].rotate(spread),
            }
        };
    }

    /// Игрок вышел из матча: его ворота превращаются в стену.
    pub fn eliminate(&mut self, seat: usize) {
        if seat < 4 && self.lives[seat] > 0 {
            self.lives[seat] = 0;
            if self.alive().len() < 2 {
                self.serve();
            }
        }
    }

    pub fn step(&mut self, dt: f32, events: &mut Vec<Event>) {
        if matches!(self.phase, Phase::Over { .. }) {
            return;
        }
        for i in 0..4 {
            if self.lives[i] > 0 {
                self.paddles[i].step(dt);
            }
        }
        match self.phase {
            Phase::Serve { left, dir } => {
                if left > dt {
                    self.phase = Phase::Serve {
                        left: left - dt,
                        dir,
                    };
                } else {
                    self.ball.vel = dir * START_SPEED;
                    self.phase = Phase::Play;
                    events.push(Event::Launch);
                }
            }
            Phase::Play => self.step_ball(dt, events),
            Phase::Over { .. } => {}
        }
    }

    fn step_ball(&mut self, dt: f32, events: &mut Vec<Event>) {
        self.ball.pos = self.ball.pos + self.ball.vel * dt;
        self.idle += dt;
        for i in 0..4 {
            if self.lives[i] == 0 {
                continue;
            }
            let p = self.paddles[i];
            let s = side(i);
            if bounce_square(
                &mut self.ball,
                p.pos(i),
                s.n,
                s.d,
                HITBOX_HALF,
                p.velocity(i),
            ) {
                let speed = (self.ball.vel.len() * 1.05).min(MAX_SPEED);
                self.ball.vel = self.ball.vel.norm().rotate(self.rng.range(-0.08, 0.08)) * speed;
                self.idle = 0.0;
                events.push(Event::Paddle(i as u8));
            }
        }
        for (i, &post) in POSTS.iter().enumerate() {
            if bounce_circle(&mut self.ball, post, POST_R, V2::new(0.0, 0.0)) {
                events.push(Event::Post(i as u8));
            }
        }
        for i in 0..4 {
            let n = side(i).n;
            let out = self.ball.pos.dot(n);
            if self.lives[i] > 0 {
                if out > SIDE_DIST + BALL_R {
                    self.lives[i] -= 1;
                    events.push(Event::Goal(i as u8));
                    self.serve();
                    return;
                }
            } else if out + BALL_R > SIDE_DIST {
                self.ball.pos = self.ball.pos - n * (out + BALL_R - SIDE_DIST);
                let vn = self.ball.vel.dot(n);
                if vn > 0.0 {
                    let speed = self.ball.vel.len();
                    let mut v = self.ball.vel - n * (2.0 * vn);
                    // Не даём мячу вечно летать перпендикулярно между двумя стенами.
                    if v.norm().dot(n).abs() > 0.96 {
                        v = v.rotate(if self.rng.next_f32() < 0.5 { 0.3 } else { -0.3 });
                    }
                    self.ball.vel = v.norm() * speed;
                    events.push(Event::Wall);
                }
            }
        }
        // Страховка от зацикливания и вылета: новая подача.
        if self.idle > 14.0 || self.ball.pos.len() > 500.0 {
            self.serve();
        }
    }

    pub fn snapshot(&self, events: Vec<Event>) -> Snapshot {
        Snapshot {
            ball: self.ball,
            paddles: self.paddles,
            lives: self.lives,
            phase: self.phase,
            events,
        }
    }

    pub fn apply(&mut self, s: &Snapshot) {
        self.ball = s.ball;
        self.paddles = s.paddles;
        self.lives = s.lives;
        self.phase = s.phase;
    }
}
