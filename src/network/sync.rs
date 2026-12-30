//! Клиентская сторона синхронизации: состояние хоста + плавная экстраполяция между кадрами.
use crate::game::{Phase, Snapshot, World};

pub fn apply_snapshot(world: &mut World, s: &Snapshot, me: usize) {
    let predicted = world.paddles[me];
    world.apply(s);
    // Своя фишка предсказывается локально, чтобы управление не отставало на пинг.
    if (predicted.t - world.paddles[me].t).abs() < 0.3 {
        world.paddles[me] = predicted;
    }
}

pub fn extrapolate(world: &mut World, me: usize, held: bool, dt: f32) {
    world.paddles[me].held = held;
    for p in world.paddles.iter_mut() {
        p.step(dt);
    }
    if matches!(world.phase, Phase::Play) {
        world.ball.pos = world.ball.pos + world.ball.vel * dt;
    }
}
