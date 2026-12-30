//! Геометрия арены из видео: ромб, начало координат в центре, единицы = пиксели кадра 1584x720.
use crate::physics::V2;

pub const VERTEX: f32 = 278.0;
pub const SIDE_DIST: f32 = VERTEX * std::f32::consts::FRAC_1_SQRT_2;
pub const RAIL_DIST: f32 = 252.0;
pub const RAIL_HALF: f32 = 174.0;
pub const TRAVEL_HALF: f32 = 130.0;
const K: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Места 0..4: красный (низ-лево), голубой (верх-право), жёлтый (верх-лево), зелёный (низ-право).
pub const NORMALS: [V2; 4] = [
    V2::new(-K, K),
    V2::new(K, -K),
    V2::new(-K, -K),
    V2::new(K, K),
];

#[derive(Clone, Copy)]
pub struct Side {
    /// Внешняя нормаль стороны.
    pub n: V2,
    /// Направление движения фишки от стартовой точки.
    pub d: V2,
}

pub fn side(seat: usize) -> Side {
    let n = NORMALS[seat % 4];
    Side {
        n,
        d: V2::new(-n.y, n.x),
    }
}
