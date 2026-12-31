#![forbid(unsafe_code)]
mod audio;
mod i18n;
mod menu;
mod render;
mod session;
mod ui;
use i18n::{network_error, text, Text};

use audio::Audio;
use caramelt_n_taffy::ai::Difficulty;
use caramelt_n_taffy::game::Phase;
use caramelt_n_taffy::settings::{default_path, Settings};
use macroquad::prelude::*;
use render::{Fx, COLORS};
use session::{Role, Session};
use ui::{Ui, INK};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Main,
    Play,
    Room,
    Waiting,
    Join,
    Settings,
    Match,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Online,
    P2p,
    Offline,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SettingsTab {
    Main,
    Skins,
}

pub struct App {
    pub ui: Ui,
    pub logo: Texture2D,
    pub skin_texture: Option<Texture2D>,
    pub skin_previews: Vec<(String, Option<Texture2D>)>,
    pub skins_scroll: f32,
    pub skins_scroll_target: f32,
    pub screen: Screen,
    pub tab: Tab,
    pub settings_tab: SettingsTab,
    pub settings: Settings,
    pub session: Option<Session>,
    pub audio: Audio,
    pub fx: Fx,
    pub bots: Option<usize>,
    pub level: Difficulty,
    pub max: usize,
    pub port: String,
    pub address: String,
    pub notice: String,
    pub rebinding: bool,
    pub paused: bool,
    pub quit: bool,
}

pub fn key_by_name(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    [
        Space,
        Enter,
        Tab,
        LeftShift,
        RightShift,
        LeftControl,
        RightControl,
        Up,
        Down,
        Left,
        Right,
        A,
        B,
        C,
        D,
        E,
        F,
        G,
        H,
        I,
        J,
        K,
        L,
        M,
        N,
        O,
        P,
        Q,
        R,
        S,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
    ]
    .into_iter()
    .find(|k| format!("{k:?}") == name)
}

impl App {
    pub fn load_skin_texture(&mut self) {
        self.skin_texture = None;
        if self.settings.skin_path.is_empty() {
            return;
        }
        let bytes = match std::fs::read(&self.settings.skin_path) {
            Ok(bytes) => bytes,
            Err(_) => return,
        };
        self.skin_texture = Some(Texture2D::from_file_with_format(&bytes, None));
    }

    pub fn refresh_skin_previews(&mut self) {
        self.skin_previews = caramelt_n_taffy::settings::skin_files()
            .into_iter()
            .filter_map(|path| {
                let path_string = path.to_string_lossy().into_owned();
                let texture = std::fs::read(&path).ok().and_then(|bytes| {
                    let texture = Texture2D::from_file_with_format(&bytes, None);
                    Some(texture)
                });
                Some((path_string, texture))
            })
            .collect();
    }

    pub fn go(&mut self, to: Screen) {
        if to == Screen::Settings || self.screen == Screen::Settings {
            self.rebinding = false;
        }
        if self.screen == Screen::Settings {
            self.save();
        }
        if matches!(to, Screen::Main | Screen::Play) {
            self.session = None;
        }
        self.screen = to;
        self.notice.clear();
        self.paused = false;
        self.ui.fade = 1.0;
        clear_input_queue();
    }
    pub fn start(&mut self, s: Session) {
        self.session = Some(s);
        self.fx = Fx::default();
        self.go(Screen::Match);
    }
    pub fn save(&mut self) {
        if let Err(e) = self.settings.save(&default_path()) {
            self.notice = if matches!(
                self.settings.language,
                caramelt_n_taffy::settings::Language::En
            ) {
                format!("Settings not saved: {e}")
            } else {
                format!("Настройки не сохранены: {e}")
            };
        }
    }
    pub fn apply_settings(&mut self, old: &Settings) {
        if *old == self.settings {
            return;
        }
        self.audio.volume = self.settings.volume;
        if old.fullscreen != self.settings.fullscreen {
            set_fullscreen(self.settings.fullscreen);
        }
        if !self.settings.fullscreen
            && (old.resolution != self.settings.resolution || old.fullscreen)
        {
            request_new_screen_size(
                self.settings.resolution.0 as f32,
                self.settings.resolution.1 as f32,
            );
        }
        self.save();
    }

    fn update_session(&mut self) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let key = key_by_name(&self.settings.action_key).unwrap_or(KeyCode::Space);
        let over = matches!(s.world.phase, Phase::Over { .. });
        let held = self.screen == Screen::Match
            && !self.paused
            && !over
            && (is_key_down(key) || is_mouse_button_down(MouseButton::Left));
        match s.update(get_frame_time(), held, self.paused) {
            Ok(events) => {
                for e in &events {
                    self.fx.event(e, &s.world);
                    self.audio.event(e);
                }
                if s.playing && self.screen == Screen::Waiting {
                    self.fx = Fx::default();
                    self.go(Screen::Match);
                }
            }
            Err(reason) => {
                let in_room = s.joined;
                self.session = None;
                self.tab = Tab::P2p;
                // Ошибка входа: остаёмся на экране подключения. Потеря комнаты: меню P2P.
                self.go(if in_room { Screen::Play } else { Screen::Join });
                self.notice = network_error(self.settings.language, &reason);
            }
        }
    }

    fn draw_match(&mut self) {
        let lang = self.settings.language;
        let Some(s) = self.session.as_ref() else {
            return self.go(Screen::Main);
        };
        render::arena(
            &self.ui,
            &s.world,
            &self.fx,
            s.names.len().min(4),
            s.me,
            self.skin_texture.as_ref(),
        );
        let corners = [
            (100.0, 650.0),
            (1180.0, 70.0),
            (100.0, 70.0),
            (1180.0, 650.0),
        ];
        for (i, name) in s.names.iter().enumerate().take(4) {
            let Some(name) = name else { continue };
            let (x, y) = corners[i];
            let r = if s.world.paddles[i].held { 30.0 } else { 36.0 };
            ui::rounded(x - 40.0, y - 40.0, 80.0, 80.0, 40.0, WHITE);
            ui::rounded(x - r, y - r, 2.0 * r, 2.0 * r, r, COLORS[i].0);
            self.ui
                .text(&s.world.lives[i].to_string(), x, y, 34.0, WHITE);
            let label = if i == s.me {
                if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                    format!("{name} (you)")
                } else {
                    format!("{name} (вы)")
                }
            } else {
                name.clone()
            };
            self.ui.text(
                &label,
                x,
                if y < 360.0 { y + 62.0 } else { y - 62.0 },
                22.0,
                INK,
            );
        }
        let status = match s.world.phase {
            Phase::Serve { .. } => text(lang, Text::Serve),
            Phase::Play => text(lang, Text::Match),
            Phase::Over { .. } => text(lang, Text::MatchOver),
        };
        let players_label = if matches!(lang, caramelt_n_taffy::settings::Language::En) {
            "players"
        } else {
            "игроков"
        };
        self.ui.text(
            &format!("{status} • {players_label}: {}", s.count()),
            640.0,
            24.0,
            22.0,
            INK,
        );
        let can_restart = s.can_restart();
        let client = matches!(s.role, Role::Client { .. });
        let online = !matches!(s.role, Role::Offline { .. });
        let winner = match s.world.phase {
            Phase::Over { winner } => Some(winner),
            _ => None,
        };
        let me_out = s.world.lives[s.me] == 0;
        let won = winner == Some(Some(s.me as u8));

        if is_key_pressed(KeyCode::Escape) && winner.is_none() {
            self.paused = !self.paused;
        }
        if winner.is_none() && !self.paused {
            if me_out {
                self.ui
                    .text(text(lang, Text::Eliminated), 640.0, 690.0, 26.0, INK);
            } else {
                let hint = if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                    format!("Hold {} or the mouse button", self.settings.action_key)
                } else {
                    format!("Держите {} или кнопку мыши", self.settings.action_key)
                };
                self.ui.text(&hint, 640.0, 700.0, 20.0, INK);
            }
            return;
        }
        ui::rounded(
            390.0,
            170.0,
            500.0,
            420.0,
            30.0,
            Color::new(1.0, 1.0, 1.0, 0.95),
        );
        let heading = match winner {
            Some(_) if won => text(lang, Text::Victory),
            Some(_) => text(lang, Text::Defeat),
            None => text(lang, Text::Pause),
        };
        self.ui.text(heading, 640.0, 230.0, 60.0, ui::PINK);
        if winner.is_none() && online {
            self.ui
                .text(text(lang, Text::MatchContinues), 640.0, 282.0, 20.0, INK);
        }
        if winner.is_none()
            && self.ui.button(
                text(lang, Text::Resume),
                Rect::new(460.0, 310.0, 360.0, 64.0),
                true,
                false,
            )
        {
            self.paused = false;
        }
        if client {
            if winner.is_some() {
                self.ui
                    .text(text(lang, Text::HostStartsRematch), 640.0, 420.0, 24.0, INK);
            }
        } else if self.ui.button(
            text(lang, Text::Restart),
            Rect::new(460.0, 395.0, 360.0, 64.0),
            can_restart,
            false,
        ) {
            if let Some(s) = self.session.as_mut() {
                s.restart();
            }
            self.fx = Fx::default();
            self.paused = false;
        }
        if self.ui.button(
            text(lang, Text::MainMenu),
            Rect::new(460.0, 480.0, 360.0, 64.0),
            true,
            false,
        ) {
            self.go(Screen::Main);
        }
    }
}

fn conf() -> Conf {
    let s = Settings::load(&default_path());
    Conf {
        window_title: "Caramelt-n-Taffy".into(),
        window_width: s.resolution.0 as i32,
        window_height: s.resolution.1 as i32,
        fullscreen: s.fullscreen,
        sample_count: 4,
        // Частоту кадров ограничивает настройка игры, а не vsync.
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(0),
            linux_backend: macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let settings = Settings::load(&default_path());
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf"))
        .expect("встроенный шрифт повреждён");
    let logo = Texture2D::from_file_with_format(include_bytes!("../assets/logo.png"), None);
    let audio = Audio::new(settings.volume).await;
    let port = settings.port.to_string();
    let mut app = App {
        ui: Ui::new(font),
        logo,
        screen: Screen::Main,
        tab: Tab::Online,
        settings_tab: SettingsTab::Main,
        settings,
        session: None,
        audio,
        fx: Fx::default(),
        bots: None,
        level: Difficulty::Normal,
        max: 2,
        port,
        skin_texture: None,
        skin_previews: Vec::new(),
        skins_scroll: 0.0,
        skins_scroll_target: 0.0,
        address: String::new(),
        notice: String::new(),
        rebinding: false,
        paused: false,
        quit: false,
    };
    app.load_skin_texture();
    prevent_quit();
    while !app.quit && !is_quit_requested() {
        let frame = std::time::Instant::now();
        render::background();
        app.fx.update(get_frame_time());
        app.update_session();
        if app.screen == Screen::Match {
            app.draw_match();
        } else {
            menu::draw(&mut app);
        }
        if std::mem::take(&mut app.ui.clicked_any) {
            app.audio.click();
        }
        if app.ui.fade > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color {
                    a: app.ui.fade,
                    ..ui::YELLOW_BG
                },
            );
            app.ui.fade = (app.ui.fade - get_frame_time().min(0.05) * 5.0).max(0.0);
        }
        if app.settings.fps_limit > 0 {
            let budget = std::time::Duration::from_secs_f64(1.0 / app.settings.fps_limit as f64);
            std::thread::sleep(budget.saturating_sub(frame.elapsed()));
        }
        next_frame().await;
    }
    eprintln!(
        "выход из цикла: кнопка «Выйти» = {}, запрос закрытия окна = {}",
        app.quit,
        is_quit_requested()
    );
    app.save();
    // Корректно закрываем комнату или соединение перед выходом.
    app.session = None;
}
