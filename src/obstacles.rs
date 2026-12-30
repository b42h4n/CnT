//! Неподвижные препятствия: конфетные стойки в углах ромба и стены вместо свободных ворот.
use crate::arena::VERTEX;
use crate::physics::V2;

pub const POST_R: f32 = 29.0;
pub const POSTS: [V2; 4] = [
    V2::new(0.0, -VERTEX),
    V2::new(VERTEX, 0.0),
    V2::new(0.0, VERTEX),
    V2::new(-VERTEX, 0.0),
];
