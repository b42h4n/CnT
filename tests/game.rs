use caramelt_n_taffy::ai::{Bot, Difficulty};
use caramelt_n_taffy::game::{Phase, World, STEP};
use caramelt_n_taffy::settings::{Language, Settings};

fn play(seats: &[usize], levels: &[Difficulty], seed: u64) -> (World, f32) {
    let mut w = World::new(seats, seed);
    let mut bots: Vec<Bot> = seats
        .iter()
        .zip(levels)
        .map(|(&s, &l)| Bot::new(s, l, seed + s as u64 * 977))
        .collect();
    let (mut t, mut ev) = (0.0, Vec::new());
    while !matches!(w.phase, Phase::Over { .. }) && t < 1800.0 {
        for b in &mut bots {
            w.paddles[b.seat].held = b.update(&w, STEP);
        }
        w.step(STEP, &mut ev);
        assert!(w.ball.pos.len() < 520.0);
        ev.clear();
        t += STEP;
    }
    (w, t)
}

#[test]
fn matches_finish_for_2_to_4_players() {
    for n in 2..=4 {
        let seats: Vec<usize> = (0..n).collect();
        let (w, t) = play(&seats, &vec![Difficulty::Normal; n], 11 + n as u64);
        assert!(
            matches!(w.phase, Phase::Over { winner: Some(_) }),
            "{n} игроков, {t} c"
        );
        println!("{n} игроков: {t:.0} c");
    }
}

#[test]
fn hard_beats_easy() {
    let wins = (0..20u64)
        .filter(|&i| {
            let (w, _) = play(&[0, 1], &[Difficulty::Hard, Difficulty::Easy], 100 + i * 31);
            matches!(w.phase, Phase::Over { winner: Some(0) })
        })
        .count();
    println!("Hard выиграл {wins}/20");
    assert!(wins >= 13);
}

#[test]
fn settings_survive_restart() {
    let p = std::env::temp_dir().join(format!("candy-{}/s.json", std::process::id()));
    let s = Settings {
        language: Language::En,
        volume: 0.3,
        fps_limit: 144,
        action_key: "W".into(),
        ..Default::default()
    };
    s.save(&p).unwrap();
    assert_eq!(Settings::load(&p), s);
    std::fs::write(&p, "мусор").unwrap();
    assert_eq!(Settings::load(&p), Settings::default());
}

#[test]
fn square_hitbox_catches_corners() {
    use caramelt_n_taffy::arena::side;
    use caramelt_n_taffy::physics::{bounce_square, Ball, V2};
    use caramelt_n_taffy::player::{Paddle, HITBOX_HALF};
    for seat in 0..4 {
        let s = side(seat);
        let c = Paddle::new().pos(seat);
        // Мяч летит в ворота у самого угла фишки: круг бы его пропустил.
        for edge in [-1.0f32, 1.0] {
            let mut ball = Ball {
                pos: c - s.n * (HITBOX_HALF + 10.0) + s.d * (edge * (HITBOX_HALF - 3.0)),
                vel: s.n * 300.0,
            };
            assert!(bounce_square(
                &mut ball,
                c,
                s.n,
                s.d,
                HITBOX_HALF,
                V2::new(0.0, 0.0)
            ));
            assert!(ball.vel.dot(s.n) < 0.0);
        }
    }
}
