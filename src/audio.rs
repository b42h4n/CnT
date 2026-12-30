//! Звуки синтезируются в памяти, файлы не нужны.
use caramelt_n_taffy::game::Event;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

fn tone(from: f32, to: f32, secs: f32) -> Vec<u8> {
    const RATE: u32 = 44100;
    let n = (secs * RATE as f32) as u32;
    let mut w = Vec::new();
    w.extend(b"RIFF");
    w.extend((36 + n * 2).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(RATE.to_le_bytes());
    w.extend((RATE * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend((n * 2).to_le_bytes());
    let mut phase = 0.0f32;
    for i in 0..n {
        let k = i as f32 / n as f32;
        phase += (from + (to - from) * k) / RATE as f32 * std::f32::consts::TAU;
        let env = (1.0 - k) * (k * 40.0).min(1.0);
        w.extend(((phase.sin() * env * 12000.0) as i16).to_le_bytes());
    }
    w
}

pub struct Audio {
    sounds: Vec<Option<Sound>>,
    pub volume: f32,
}

impl Audio {
    pub async fn new(volume: f32) -> Self {
        let mut sounds = Vec::new();
        // 0 стена, 1 стойка, 2 фишка, 3 гол, 4 подача, 5 клик
        for (a, b, t) in [
            (330., 260., 0.07),
            (660., 700., 0.1),
            (240., 480., 0.11),
            (520., 110., 0.5),
            (440., 880., 0.16),
            (700., 900., 0.05),
        ] {
            sounds.push(load_sound_from_bytes(&tone(a, b, t)).await.ok());
        }
        Audio { sounds, volume }
    }
    fn play(&self, i: usize) {
        if let Some(Some(s)) = self.sounds.get(i) {
            if self.volume > 0.0 {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: false,
                        volume: self.volume,
                    },
                );
            }
        }
    }
    pub fn click(&self) {
        self.play(5);
    }
    pub fn event(&self, e: &Event) {
        self.play(match e {
            Event::Wall => 0,
            Event::Post(_) => 1,
            Event::Paddle(_) => 2,
            Event::Goal(_) => 3,
            Event::Launch => 4,
        });
    }
}
