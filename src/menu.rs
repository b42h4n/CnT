//! Экраны меню. Каждая функция рисует экран и обрабатывает нажатия.
use crate::render::COLORS;
use crate::session::{Role, Session};
use crate::ui::{rounded, INK, PINK};
use crate::{App, Screen, Tab};
use caramelt_n_taffy::ai::Difficulty;
use caramelt_n_taffy::network::{client::ClientHandle, local_ip, server::ServerHandle};
use caramelt_n_taffy::settings::{import_skin, skin_files, FPS_LIMITS, RESOLUTIONS};
use macroquad::prelude::*;

fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
fn title(app: &App, t: &str) {
    app.ui.text(t, 640.0, 76.0, 52.0, INK);
}
fn back(app: &mut App, to: Screen) {
    if app
        .ui
        .button("Назад", r(40.0, 634.0, 180.0, 54.0), true, false)
        || is_key_pressed(KeyCode::Escape)
    {
        app.go(to);
    }
}

pub fn draw(app: &mut App) {
    if !app.notice.is_empty() {
        rounded(240.0, 646.0, 800.0, 48.0, 16.0, WHITE);
        app.ui.text(&app.notice, 640.0, 670.0, 22.0, PINK);
    }
    match app.screen {
        Screen::Main => main_menu(app),
        Screen::Play => play(app),
        Screen::Room => room(app),
        Screen::Waiting => waiting(app),
        Screen::Join => join(app),
        Screen::Settings => settings(app),
        Screen::Match => {}
    }
}

fn main_menu(app: &mut App) {
    let bob = (get_time() as f32 * 2.0).sin() * 6.0;
    let logo_width = 800.0;
    let logo_height = logo_width * app.logo.height() / app.logo.width();
    draw_texture_ex(
        &app.logo,
        40.0,
        50.0 + bob,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(logo_width, logo_height)),
            ..Default::default()
        },
    );
    if app
        .ui
        .button("Играть", r(60.0, 300.0, 460.0, 88.0), true, false)
    {
        app.go(Screen::Play);
        app.tab = Tab::Online;
    }
    if app
        .ui
        .button("Настройки", r(60.0, 410.0, 460.0, 88.0), true, false)
    {
        app.go(Screen::Settings);
    }
    if app
        .ui
        .button("Выйти", r(60.0, 520.0, 460.0, 88.0), true, false)
    {
        app.quit = true;
    }
}

fn play(app: &mut App) {
    for (i, (name, tab)) in [
        ("Онлайн", Tab::Online),
        ("P2P", Tab::P2p),
        ("Офлайн", Tab::Offline),
    ]
    .into_iter()
    .enumerate()
    {
        if app.ui.button(
            name,
            r(322.0 + i as f32 * 220.0, 50.0, 196.0, 66.0),
            true,
            app.tab == tab,
        ) {
            app.tab = tab;
            app.notice.clear();
        }
    }
    match app.tab {
        Tab::Online => app.ui.text("Скоро", 640.0, 360.0, 72.0, INK),
        Tab::P2p => {
            if app
                .ui
                .button("Создать комнату", r(420.0, 270.0, 440.0, 90.0), true, false)
            {
                app.go(Screen::Room);
            }
            if app
                .ui
                .button("Подключиться", r(420.0, 400.0, 440.0, 90.0), true, false)
            {
                app.go(Screen::Join);
            }
        }
        Tab::Offline => {
            app.ui.text("Количество ботов", 640.0, 180.0, 30.0, INK);
            for n in 1..=3 {
                if app.ui.button(
                    &format!("{n}"),
                    r(370.0 + n as f32 * 110.0, 210.0, 80.0, 70.0),
                    true,
                    app.bots == Some(n),
                ) {
                    app.bots = Some(n);
                }
            }
            app.ui.text("Сложность", 640.0, 340.0, 30.0, INK);
            let levels = [
                ("Easy", Difficulty::Easy),
                ("Normal", Difficulty::Normal),
                ("Hard", Difficulty::Hard),
            ];
            for (i, (name, d)) in levels.into_iter().enumerate() {
                if app.ui.button(
                    name,
                    r(365.0 + i as f32 * 190.0, 370.0, 170.0, 62.0),
                    true,
                    app.level == d,
                ) {
                    app.level = d;
                }
            }
            if let Some(n) = app.bots {
                if app
                    .ui
                    .button("Играть", r(440.0, 500.0, 400.0, 88.0), true, false)
                {
                    app.start(Session::offline(&app.settings.nickname, n, app.level));
                }
            }
        }
    }
    back(app, Screen::Main);
}

fn room(app: &mut App) {
    title(app, "Настройки комнаты");
    app.ui.text("Максимум игроков", 640.0, 190.0, 30.0, INK);
    for n in 2..=4 {
        if app.ui.button(
            &format!("{n} игрока"),
            r(275.0 + (n - 2) as f32 * 250.0, 220.0, 230.0, 70.0),
            true,
            app.max == n,
        ) {
            app.max = n;
        }
    }
    app.ui.text("TCP-порт", 640.0, 355.0, 30.0, INK);
    app.ui.field(&mut app.port, r(520.0, 385.0, 240.0, 62.0), 5);
    if app
        .ui
        .button("Создать комнату", r(420.0, 510.0, 440.0, 84.0), true, false)
    {
        match app.port.parse::<u16>() {
            Ok(port) if port >= 1024 => {
                match ServerHandle::start(port, app.max, &app.settings.nickname) {
                    Ok(server) => {
                        app.settings.port = port;
                        app.save();
                        let ip = local_ip()
                            .map(|i| i.to_string())
                            .unwrap_or_else(|| "127.0.0.1".into());
                        let s = Session::host(server, app.max, &app.settings.nickname, ip);
                        app.session = Some(s);
                        app.go(Screen::Waiting);
                    }
                    Err(e) => app.notice = e,
                }
            }
            _ => app.notice = "Порт должен быть от 1024 до 65535".into(),
        }
    }
    back(app, Screen::Play);
}

fn player_list(app: &App, s: &Session, y: f32) {
    let free = s.names.len().saturating_sub(s.count());
    app.ui.text(
        &format!(
            "Игроки: занято {} из {}, свободно {free}",
            s.count(),
            s.names.len()
        ),
        640.0,
        y,
        26.0,
        INK,
    );
    for (i, n) in s.names.iter().enumerate() {
        let y = y + 30.0 + i as f32 * 48.0;
        rounded(420.0, y, 440.0, 42.0, 14.0, WHITE);
        rounded(432.0, y + 8.0, 26.0, 26.0, 13.0, COLORS[i % 4].0);
        let mut label = n.clone().unwrap_or_else(|| "свободно".into());
        if i == 0 && n.is_some() {
            label += " (хост)";
        }
        if i == s.me && n.is_some() {
            label += " — вы";
        }
        app.ui.text(
            &label,
            650.0,
            y + 21.0,
            24.0,
            if n.is_some() { INK } else { GRAY },
        );
    }
}

fn waiting(app: &mut App) {
    let Some(s) = app.session.take() else {
        return app.go(Screen::Play);
    };
    let leave;
    let mut begin = false;
    match &s.role {
        Role::Host { server, ip, .. } => {
            let address = format!("{ip}:{}", server.port);
            app.ui
                .text("Ваш IP для подключения к комнате", 640.0, 46.0, 38.0, INK);
            app.ui.text(
                &format!("Локальный IP: {ip}    Порт: {}", server.port),
                640.0,
                98.0,
                24.0,
                INK,
            );
            app.ui.text(&address, 640.0, 156.0, 56.0, PINK);
            if app.ui.button(
                "Копировать адрес",
                r(490.0, 200.0, 300.0, 50.0),
                true,
                false,
            ) {
                macroquad::miniquad::window::clipboard_set(&address);
                app.notice = "Адрес скопирован".into();
            }
            app.ui.text("Этот адрес работает в одной сети. Через интернет: публичный IP и проброс порта (README).", 640.0, 286.0, 19.0, INK);
            player_list(app, &s, 330.0);
            leave = app
                .ui
                .button("Отмена", r(330.0, 570.0, 290.0, 68.0), true, false)
                || is_key_pressed(KeyCode::Escape);
            begin = app.ui.button(
                "Начать игру",
                r(660.0, 570.0, 290.0, 68.0),
                s.count() >= 2,
                false,
            );
        }
        Role::Client { .. } => {
            title(app, "Комната ожидания");
            if s.joined {
                app.ui.text("Статус: подключено", 640.0, 140.0, 28.0, INK);
                app.ui.text(
                    &format!("Ваш никнейм: {}", app.settings.nickname),
                    640.0,
                    185.0,
                    28.0,
                    INK,
                );
                player_list(app, &s, 250.0);
                app.ui
                    .text("Ожидание начала игры хостом...", 640.0, 520.0, 32.0, PINK);
            } else {
                app.ui
                    .text("Статус: подключение...", 640.0, 340.0, 36.0, INK);
            }
            leave = app
                .ui
                .button("Отмена", r(495.0, 570.0, 290.0, 68.0), true, false)
                || is_key_pressed(KeyCode::Escape);
        }
        Role::Offline { .. } => leave = true,
    }
    if leave {
        // Drop сессии закрывает комнату или соединение.
        app.tab = Tab::P2p;
        app.go(Screen::Play);
        return;
    }
    let mut s = s;
    if begin {
        s.restart();
    }
    app.session = Some(s);
}

fn join(app: &mut App) {
    title(app, "Подключение к комнате");
    app.ui.text("IP-адрес хоста", 640.0, 210.0, 28.0, INK);
    app.ui
        .field(&mut app.address, r(390.0, 245.0, 500.0, 70.0), 48);
    app.ui.text(
        "Формат: 192.168.1.100:7777  (вставка Ctrl+V)",
        640.0,
        350.0,
        22.0,
        INK,
    );
    let go = app
        .ui
        .button("Подключиться", r(440.0, 420.0, 400.0, 80.0), true, false)
        || is_key_pressed(KeyCode::Enter);
    if go {
        match ClientHandle::connect(&app.address, &app.settings.nickname) {
            Ok(link) => {
                app.session = Some(Session::client(link));
                app.go(Screen::Waiting);
            }
            Err(e) => app.notice = e,
        }
    }
    back(app, Screen::Play);
}

fn settings(app: &mut App) {
    title(app, "Настройки");
    let old = app.settings.clone();
    let row = |app: &App, t: &str, y: f32| app.ui.text(t, 330.0, y + 27.0, 28.0, INK);
    row(app, "Никнейм", 130.0);
    if app.rebinding {
        clear_input_queue();
    }
    let mut nick = std::mem::take(&mut app.settings.nickname);
    if !app.rebinding {
        app.ui.field(&mut nick, r(540.0, 130.0, 440.0, 54.0), 16);
    }
    app.settings.nickname = nick;
    row(
        app,
        &format!("Громкость {}%", (app.settings.volume * 100.0).round()),
        205.0,
    );
    if app
        .ui
        .button("−", r(540.0, 205.0, 100.0, 54.0), true, false)
    {
        app.settings.volume = (app.settings.volume - 0.1).max(0.0);
    }
    if app
        .ui
        .button("+", r(660.0, 205.0, 100.0, 54.0), true, false)
    {
        app.settings.volume = (app.settings.volume + 0.1).min(1.0);
    }
    row(app, "Полный экран", 280.0);
    let fs = if app.settings.fullscreen {
        "Включён"
    } else {
        "Выключен"
    };
    if app.ui.button(fs, r(540.0, 280.0, 440.0, 54.0), true, false) {
        app.settings.fullscreen = !app.settings.fullscreen;
    }
    row(app, "Разрешение окна", 355.0);
    let (w, h) = app.settings.resolution;
    if app.ui.button(
        &format!("{w} × {h}"),
        r(540.0, 355.0, 440.0, 54.0),
        !app.settings.fullscreen,
        false,
    ) {
        let i = RESOLUTIONS.iter().position(|&x| x == (w, h)).unwrap_or(0);
        app.settings.resolution = RESOLUTIONS[(i + 1) % RESOLUTIONS.len()];
    }
    row(app, "Лимит FPS", 430.0);
    let fps = app.settings.fps_limit;
    let label = if fps == 0 {
        "Без лимита".into()
    } else {
        fps.to_string()
    };
    if app
        .ui
        .button(&label, r(540.0, 430.0, 440.0, 54.0), true, false)
    {
        let i = FPS_LIMITS.iter().position(|&x| x == fps).unwrap_or(0);
        app.settings.fps_limit = FPS_LIMITS[(i + 1) % FPS_LIMITS.len()];
    }
    row(app, "Клавиша управления", 505.0);
    let key = if app.rebinding {
        "Нажмите клавишу…".to_string()
    } else {
        app.settings.action_key.clone()
    };
    if app.rebinding {
        if let Some(k) = get_last_key_pressed() {
            if k != KeyCode::Escape {
                if crate::key_by_name(&format!("{k:?}")).is_some() {
                    app.settings.action_key = format!("{k:?}");
                } else {
                    app.notice = "Эту клавишу назначить нельзя".into();
                }
            }
            app.rebinding = false;
            app.ui
                .button(&key, r(540.0, 505.0, 440.0, 54.0), true, true);
            app.apply_settings(&old);
            return;
        }
    }
    if app
        .ui
        .button(&key, r(540.0, 505.0, 440.0, 54.0), true, app.rebinding)
    {
        app.rebinding = true;
    }
    row(app, "Скин фишки", 565.0);
    let mut choices = vec![String::new()];
    choices.extend(
        skin_files()
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned()),
    );
    let current_name = if app.settings.skin_path.is_empty() {
        "Стандартный".to_string()
    } else {
        std::path::Path::new(&app.settings.skin_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Свой скин")
            .to_string()
    };
    if app
        .ui
        .button(&current_name, r(540.0, 565.0, 220.0, 54.0), true, false)
    {
        let i = choices
            .iter()
            .position(|p| p == &app.settings.skin_path)
            .unwrap_or(0);
        app.settings.skin_path = choices[(i + 1) % choices.len()].clone();
        app.load_skin_texture();
    }
    if app
        .ui
        .button("Загрузить...", r(780.0, 565.0, 200.0, 54.0), true, false)
    {
        if let Some(source) = rfd::FileDialog::new()
            .add_filter("Изображения", &["png", "jpg", "jpeg", "webp"])
            .set_title("Выберите квадратный скин")
            .pick_file()
        {
            match import_skin(&source) {
                Ok(path) => {
                    app.settings.skin_path = path.to_string_lossy().into_owned();
                    app.load_skin_texture();
                    app.notice = "Скин загружен".into();
                }
                Err(error) => app.notice = error,
            }
        }
    }
    app.ui.text(
        "Квадратная картинка 1:1. Также работает левая кнопка мыши.",
        640.0,
        615.0,
        18.0,
        INK,
    );
    app.apply_settings(&old);
    back(app, Screen::Main);
}
