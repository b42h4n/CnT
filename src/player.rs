use crate::arena::{side, RAIL_DIST, TRAVEL_HALF};
use crate::physics::V2;
use serde::{Deserialize, Serialize};

/// Радиус нарисованной фишки.
pub const PADDLE_R: f32 = 53.0;
/// Половина стороны квадратного хитбокса: чем больше, тем легче отбивать.
pub const HITBOX_HALF: f32 = 62.0;
pub const PADDLE_SPEED: f32 = 360.0;
const PADDLE_COLLISION_SPEED: f32 = 270.0;

/// Фишка на рельсе. `t`: 0 = исходная точка, 1 = дальний конец.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Paddle {
    pub t: f32,
    pub held: bool,
}

impl Paddle {
    pub fn new() -> Self {
        Self {
            t: 0.0,
            held: false,
        }
    }
    /// Кнопка зажата: едем вперёд; отпущена: возвращаемся.
    pub fn step(&mut self, dt: f32) {
        let dir = if self.held { 1.0 } else { -1.0 };
        self.t = (self.t + dir * PADDLE_SPEED * dt / (2.0 * TRAVEL_HALF)).clamp(0.0, 1.0);
    }
    pub fn pos(&self, seat: usize) -> V2 {
        let s = side(seat);
        s.n * RAIL_DIST + s.d * (-TRAVEL_HALF + self.t * 2.0 * TRAVEL_HALF)
    }
    pub fn velocity(&self, seat: usize) -> V2 {
        let moving = if self.held {
            self.t < 1.0
        } else {
            self.t > 0.0
        };
        if !moving {
            return V2::new(0.0, 0.0);
        }
        side(seat).d
            * if self.held {
                PADDLE_COLLISION_SPEED
            } else {
                -PADDLE_COLLISION_SPEED
            }
    }
}

impl Default for Paddle {
    fn default() -> Self {
        Self::new()
    }
}
