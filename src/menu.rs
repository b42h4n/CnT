//! Экраны меню. Каждая функция рисует экран и обрабатывает нажатия.
use crate::i18n::{text, Text};
use crate::render::{draw_default_paddle_preview, COLORS};
use crate::session::{Role, Session};
use crate::ui::{rounded, INK, PINK};
use crate::{App, Screen, SettingsTab, Tab};
use caramelt_n_taffy::ai::Difficulty;
use caramelt_n_taffy::network::{client::ClientHandle, local_ip, server::ServerHandle};
use caramelt_n_taffy::settings::{import_skin, open_skins_dir, FPS_LIMITS, RESOLUTIONS};
use macroquad::prelude::*;

fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}

fn checkerboard(x: f32, y: f32, w: f32, h: f32) {
    let (scale, offset) = crate::ui::view();
    let light = Color::new(0.88, 0.88, 0.88, 1.0);
    let dark = Color::new(0.72, 0.72, 0.72, 1.0);
    let cell = 10.0 * scale;

    let left = offset.x + x * scale;
    let top = offset.y + y * scale;
    let width = w * scale;
    let height = h * scale;
    let cols = (width / cell).ceil() as i32;
    let rows = (height / cell).ceil() as i32;

    for row in 0..rows {
        for col in 0..cols {
            let cx = left + col as f32 * cell;
            let cy = top + row as f32 * cell;
            let cw = cell.min(left + width - cx);
            let ch = cell.min(top + height - cy);
            draw_rectangle(
                cx,
                cy,
                cw,
                ch,
                if (row + col) % 2 == 0 { light } else { dark },
            );
        }
    }
}

fn title(app: &App, t: &str) {
    app.ui.text(t, 640.0, 76.0, 52.0, INK);
}
fn back(app: &mut App, to: Screen) {
    let lang = app.settings.language;
    if app.ui.button(
        text(lang, Text::Back),
        r(40.0, 634.0, 180.0, 54.0),
        true,
        false,
    ) || is_key_pressed(KeyCode::Escape)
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
    if app.ui.button(
        text(app.settings.language, Text::Play),
        r(60.0, 300.0, 460.0, 88.0),
        true,
        false,
    ) {
        app.go(Screen::Play);
        app.tab = Tab::Online;
    }
    if app.ui.button(
        text(app.settings.language, Text::Settings),
        r(60.0, 410.0, 460.0, 88.0),
        true,
        false,
    ) {
        app.go(Screen::Settings);
    }
    if app.ui.button(
        text(app.settings.language, Text::Exit),
        r(60.0, 520.0, 460.0, 88.0),
        true,
        false,
    ) {
        app.quit = true;
    }
}

fn play(app: &mut App) {
    let lang = app.settings.language;
    for (i, (name, tab)) in [
        (text(lang, Text::Online), Tab::Online),
        (text(lang, Text::P2p), Tab::P2p),
        (text(lang, Text::Offline), Tab::Offline),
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
        Tab::Online => app.ui.text(text(lang, Text::Soon), 640.0, 360.0, 72.0, INK),
        Tab::P2p => {
            if app.ui.button(
                text(lang, Text::CreateRoom),
                r(420.0, 270.0, 440.0, 90.0),
                true,
                false,
            ) {
                app.go(Screen::Room);
            }
            if app.ui.button(
                text(lang, Text::Connect),
                r(420.0, 400.0, 440.0, 90.0),
                true,
                false,
            ) {
                app.go(Screen::Join);
            }
        }
        Tab::Offline => {
            app.ui
                .text(text(lang, Text::BotCount), 640.0, 180.0, 30.0, INK);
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
            app.ui
                .text(text(lang, Text::Difficulty), 640.0, 340.0, 30.0, INK);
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
                if app.ui.button(
                    text(lang, Text::Play),
                    r(440.0, 500.0, 400.0, 88.0),
                    true,
                    false,
                ) {
                    app.start(Session::offline_with_language(
                        &app.settings.nickname,
                        n,
                        app.level,
                        app.settings.language,
                    ));
                }
            }
        }
    }
    back(app, Screen::Main);
}

fn room(app: &mut App) {
    let lang = app.settings.language;
    title(app, text(lang, Text::RoomSettings));
    app.ui
        .text(text(lang, Text::MaxPlayers), 640.0, 190.0, 30.0, INK);
    for n in 2..=4 {
        if app.ui.button(
            &format!(
                "{n}{}",
                if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                    " players"
                } else {
                    " игрока"
                }
            ),
            r(275.0 + (n - 2) as f32 * 250.0, 220.0, 230.0, 70.0),
            true,
            app.max == n,
        ) {
            app.max = n;
        }
    }
    app.ui
        .text(text(lang, Text::TcpPort), 640.0, 355.0, 30.0, INK);
    app.ui.field(&mut app.port, r(520.0, 385.0, 240.0, 62.0), 5);
    if app.ui.button(
        text(lang, Text::CreateRoom),
        r(420.0, 510.0, 440.0, 84.0),
        true,
        false,
    ) {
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
                    Err(e) => app.notice = crate::i18n::network_error(app.settings.language, &e),
                }
            }
            _ => app.notice = text(lang, Text::PortRange).into(),
        }
    }
    back(app, Screen::Play);
}

fn player_list(app: &App, s: &Session, y: f32) {
    let lang = app.settings.language;
    let free = s.names.len().saturating_sub(s.count());
    app.ui.text(
        &if matches!(lang, caramelt_n_taffy::settings::Language::En) {
            format!(
                "Players: occupied {} of {}, {} free",
                s.count(),
                s.names.len(),
                free
            )
        } else {
            format!(
                "Игроки: занято {} из {}, свободно {free}",
                s.count(),
                s.names.len()
            )
        },
        640.0,
        y,
        26.0,
        INK,
    );
    for (i, n) in s.names.iter().enumerate() {
        let y = y + 30.0 + i as f32 * 48.0;
        rounded(420.0, y, 440.0, 42.0, 14.0, WHITE);
        rounded(432.0, y + 8.0, 26.0, 26.0, 13.0, COLORS[i % 4].0);
        let mut label = n.clone().unwrap_or_else(|| text(lang, Text::Free).into());
        if i == 0 && n.is_some() {
            label += if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                " (host)"
            } else {
                " (хост)"
            };
        }
        if i == s.me && n.is_some() {
            label += if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                " — you"
            } else {
                " — вы"
            };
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
    let lang = app.settings.language;
    let Some(s) = app.session.take() else {
        return app.go(Screen::Play);
    };
    let leave;
    let mut begin = false;
    match &s.role {
        Role::Host { server, ip, .. } => {
            let address = format!("{ip}:{}", server.port);
            app.ui
                .text(text(lang, Text::RoomIpTitle), 640.0, 46.0, 38.0, INK);
            app.ui.text(
                &if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                    format!("Local IP: {ip}    Port: {}", server.port)
                } else {
                    format!("Локальный IP: {ip}    Порт: {}", server.port)
                },
                640.0,
                98.0,
                24.0,
                INK,
            );
            app.ui.text(&address, 640.0, 156.0, 56.0, PINK);
            if app.ui.button(
                text(lang, Text::CopyAddress),
                r(490.0, 200.0, 300.0, 50.0),
                true,
                false,
            ) {
                macroquad::miniquad::window::clipboard_set(&address);
                app.notice = text(lang, Text::AddressCopied).into();
            }
            app.ui
                .text(text(lang, Text::NetworkHint), 640.0, 286.0, 19.0, INK);
            player_list(app, &s, 330.0);
            leave = app.ui.button(
                text(lang, Text::Cancel),
                r(330.0, 570.0, 290.0, 68.0),
                true,
                false,
            ) || is_key_pressed(KeyCode::Escape);
            begin = app.ui.button(
                text(lang, Text::StartGame),
                r(660.0, 570.0, 290.0, 68.0),
                s.count() >= 2,
                false,
            );
        }
        Role::Client { .. } => {
            title(app, text(lang, Text::WaitingRoom));
            if s.joined {
                app.ui
                    .text(text(lang, Text::Connected), 640.0, 140.0, 28.0, INK);
                app.ui.text(
                    &if matches!(lang, caramelt_n_taffy::settings::Language::En) {
                        format!("Your nickname: {}", app.settings.nickname)
                    } else {
                        format!("Ваш никнейм: {}", app.settings.nickname)
                    },
                    640.0,
                    185.0,
                    28.0,
                    INK,
                );
                player_list(app, &s, 250.0);
                app.ui
                    .text(text(lang, Text::WaitingHost), 640.0, 520.0, 32.0, PINK);
            } else {
                app.ui
                    .text(text(lang, Text::Connecting), 640.0, 340.0, 36.0, INK);
            }
            leave = app.ui.button(
                text(lang, Text::Cancel),
                r(495.0, 570.0, 290.0, 68.0),
                true,
                false,
            ) || is_key_pressed(KeyCode::Escape);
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
    let lang = app.settings.language;
    title(app, text(lang, Text::JoinRoom));
    app.ui
        .text(text(lang, Text::HostIp), 640.0, 210.0, 28.0, INK);
    app.ui
        .field(&mut app.address, r(390.0, 245.0, 500.0, 70.0), 48);
    app.ui
        .text(text(lang, Text::PasteHint), 640.0, 350.0, 22.0, INK);
    let go = app.ui.button(
        text(lang, Text::Connect),
        r(440.0, 420.0, 400.0, 80.0),
        true,
        false,
    ) || is_key_pressed(KeyCode::Enter);
    if go {
        match ClientHandle::connect(&app.address, &app.settings.nickname) {
            Ok(link) => {
                app.session = Some(Session::client(link));
                app.go(Screen::Waiting);
            }
            Err(e) => app.notice = crate::i18n::network_error(app.settings.language, &e),
        }
    }
    back(app, Screen::Play);
}

fn settings(app: &mut App) {
    let lang = app.settings.language;
    title(app, text(lang, Text::Settings));

    for (i, (name, tab)) in [
        (text(lang, Text::Main), SettingsTab::Main),
        (text(lang, Text::Skins), SettingsTab::Skins),
    ]
    .into_iter()
    .enumerate()
    {
        if app.ui.button(
            name,
            r(390.0 + i as f32 * 250.0, 118.0, 230.0, 58.0),
            true,
            app.settings_tab == tab,
        ) {
            app.settings_tab = tab;
            if tab == SettingsTab::Skins {
                app.refresh_skin_previews();
            }
        }
    }

    match app.settings_tab {
        SettingsTab::Main => settings_main(app),
        SettingsTab::Skins => settings_skins(app),
    }

    back(app, Screen::Main);
}

fn settings_main(app: &mut App) {
    let lang = app.settings.language;
    let old = app.settings.clone();
    let language_label = text(lang, Text::Language);
    app.ui.text(language_label, 790.0, 75.0, 20.0, INK);
    let lang_label = text(
        lang,
        if matches!(lang, caramelt_n_taffy::settings::Language::Ru) {
            Text::Russian
        } else {
            Text::English
        },
    );
    if app
        .ui
        .button(lang_label, r(870.0, 52.0, 200.0, 48.0), true, false)
    {
        app.settings.language = if matches!(lang, caramelt_n_taffy::settings::Language::Ru) {
            caramelt_n_taffy::settings::Language::En
        } else {
            caramelt_n_taffy::settings::Language::Ru
        };
    }
    let row = |app: &App, t: &str, y: f32| app.ui.text(t, 330.0, y + 27.0, 28.0, INK);
    let lang = app.settings.language;
    row(app, text(lang, Text::Nickname), 190.0);
    if app.rebinding {
        clear_input_queue();
    }
    let mut nick = std::mem::take(&mut app.settings.nickname);
    if !app.rebinding {
        app.ui.field(&mut nick, r(540.0, 190.0, 440.0, 54.0), 16);
    }
    app.settings.nickname = nick;
    row(
        app,
        &format!(
            "{} {}%",
            text(lang, Text::Volume),
            (app.settings.volume * 100.0).round()
        ),
        265.0,
    );
    if app
        .ui
        .button("−", r(540.0, 265.0, 100.0, 54.0), true, false)
    {
        app.settings.volume = (app.settings.volume - 0.1).max(0.0);
    }
    if app
        .ui
        .button("+", r(660.0, 265.0, 100.0, 54.0), true, false)
    {
        app.settings.volume = (app.settings.volume + 0.1).min(1.0);
    }
    row(app, text(lang, Text::Fullscreen), 340.0);
    let fs = if app.settings.fullscreen {
        text(lang, Text::Enabled)
    } else {
        text(lang, Text::Disabled)
    };
    if app.ui.button(fs, r(540.0, 340.0, 440.0, 54.0), true, false) {
        app.settings.fullscreen = !app.settings.fullscreen;
    }
    row(app, text(lang, Text::Resolution), 415.0);
    let (w, h) = app.settings.resolution;
    if app.ui.button(
        &format!("{w} × {h}"),
        r(540.0, 415.0, 440.0, 54.0),
        !app.settings.fullscreen,
        false,
    ) {
        let i = RESOLUTIONS.iter().position(|&x| x == (w, h)).unwrap_or(0);
        app.settings.resolution = RESOLUTIONS[(i + 1) % RESOLUTIONS.len()];
    }
    row(app, text(lang, Text::FpsLimit), 490.0);
    let fps = app.settings.fps_limit;
    let label = if fps == 0 {
        text(lang, Text::Unlimited).into()
    } else {
        fps.to_string()
    };
    if app
        .ui
        .button(&label, r(540.0, 490.0, 440.0, 54.0), true, false)
    {
        let i = FPS_LIMITS.iter().position(|&x| x == fps).unwrap_or(0);
        app.settings.fps_limit = FPS_LIMITS[(i + 1) % FPS_LIMITS.len()];
    }
    row(app, text(lang, Text::ControlKey), 565.0);
    let key = if app.rebinding {
        text(lang, Text::PressKey).to_string()
    } else {
        app.settings.action_key.clone()
    };
    if app.rebinding {
        if let Some(k) = get_last_key_pressed() {
            if k != KeyCode::Escape {
                if crate::key_by_name(&format!("{k:?}")).is_some() {
                    app.settings.action_key = format!("{k:?}");
                } else {
                    app.notice = text(lang, Text::InvalidKey).into();
                }
            }
            app.rebinding = false;
            app.ui
                .button(&key, r(540.0, 565.0, 440.0, 54.0), true, true);
            app.apply_settings(&old);
            return;
        }
    }
    if app
        .ui
        .button(&key, r(540.0, 565.0, 440.0, 54.0), true, app.rebinding)
    {
        app.rebinding = true;
    }
    app.apply_settings(&old);
}

fn skin_display_name(path: &str) -> String {
    let stem = std::path::Path::new(path)
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("Skin");
    let name = stem
        .rsplit_once('-')
        .filter(|(_, suffix)| suffix.chars().all(|c| c.is_ascii_digit()))
        .map(|(prefix, _)| prefix)
        .unwrap_or(stem);
    name.replace(['_', '-'], " ")
}

fn settings_skins(app: &mut App) {
    let lang = app.settings.language;
    let old = app.settings.clone();
    if app.skin_previews.is_empty() {
        app.refresh_skin_previews();
    }

    const VIEW_TOP: f32 = 190.0;
    const VIEW_BOTTOM: f32 = 610.0;
    const CARD_STEP_Y: f32 = 250.0;
    const CARD_HEIGHT: f32 = 220.0;

    let rows = (app.skin_previews.len() + 1).div_ceil(4);
    let content_height = (rows - 1) as f32 * CARD_STEP_Y + CARD_HEIGHT;
    // Если всё помещается, max_scroll = 0 и листать нельзя.
    let max_scroll = (content_height - (VIEW_BOTTOM - VIEW_TOP)).max(0.0);

    let view = r(20.0, VIEW_TOP - 8.0, 1240.0, VIEW_BOTTOM - VIEW_TOP + 8.0);
    let mouse = crate::ui::Ui::mouse();
    let hovered = view.contains(mouse);
    let dt = get_frame_time().min(0.05);

    if max_scroll > 0.0 && hovered {
        let (_, wheel_y) = mouse_wheel();
        // clamp: на разных системах один щелчок даёт 1 или 120
        app.skins_scroll_target -= wheel_y.clamp(-1.0, 1.0) * 80.0;
        if is_key_down(KeyCode::Down) {
            app.skins_scroll_target += 500.0 * dt;
        }
        if is_key_down(KeyCode::Up) {
            app.skins_scroll_target -= 500.0 * dt;
        }
    }
    app.skins_scroll_target = app.skins_scroll_target.clamp(0.0, max_scroll);

    // Плавно догоняем цель, скорость не зависит от FPS.
    app.skins_scroll += (app.skins_scroll_target - app.skins_scroll) * (1.0 - (-14.0 * dt).exp());
    if (app.skins_scroll_target - app.skins_scroll).abs() < 0.5 {
        app.skins_scroll = app.skins_scroll_target;
    }
    app.skins_scroll = app.skins_scroll.clamp(0.0, max_scroll);

    // Обрезаем всё, что выходит за область списка.
    let (scale, offset) = crate::ui::view();
    let vx = offset.x + view.x * scale;
    let vy = offset.y + view.y * scale;
    let vw = view.w * scale;
    let vh = view.h * scale;
    let dpi = screen_dpi_scale();
    set_camera(&Camera2D {
        target: vec2(vx + vw / 2.0, vy + vh / 2.0),
        zoom: vec2(2.0 / vw, 2.0 / vh),
        viewport: Some((
            (vx * dpi) as i32,
            ((screen_height() - vy - vh) * dpi) as i32,
            (vw * dpi) as i32,
            (vh * dpi) as i32,
        )),
        ..Default::default()
    });

    let previews = app.skin_previews.clone();
    for i in 0..=previews.len() {
        let x = 40.0 + (i % 4) as f32 * 300.0;
        let y = VIEW_TOP + (i / 4) as f32 * CARD_STEP_Y - app.skins_scroll;
        // Пропускаем только полностью невидимые карточки.
        if y + CARD_HEIGHT < view.y || y > VIEW_BOTTOM {
            continue;
        }
        let item = i.checked_sub(1).map(|n| &previews[n]);
        let selected = match item {
            Some((path, _)) => app.settings.skin_path == *path,
            None => app.settings.skin_path.is_empty(),
        };
        // Клик по обрезанной части карточки не считается.
        if app
            .ui
            .button("", r(x, y, 280.0, CARD_HEIGHT), true, selected)
            && hovered
        {
            app.settings.skin_path = item.map(|(p, _)| p.clone()).unwrap_or_default();
            app.load_skin_texture();
        }
        checkerboard(x + 30.0, y + 30.0, 220.0, 120.0);
        let name = match item {
            Some((path, texture)) => {
                if let Some(texture) = texture {
                    draw_texture_ex(
                        texture,
                        offset.x + (x + 90.0) * scale,
                        offset.y + (y + 40.0) * scale,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(100.0 * scale, 100.0 * scale)),
                            ..Default::default()
                        },
                    );
                }
                skin_display_name(path)
            }
            None => {
                draw_default_paddle_preview(
                    vec2(
                        offset.x + (x + 140.0) * scale,
                        offset.y + (y + 90.0) * scale,
                    ),
                    53.0 * scale,
                    COLORS[0].0,
                    COLORS[0].1,
                    COLORS[0].2,
                );
                text(lang, Text::DefaultSkin).into()
            }
        };
        app.ui.text(&name, x + 140.0, y + 182.0, 24.0, INK);
    }
    set_default_camera();

    if app.ui.button(
        text(lang, Text::Upload),
        r(240.0, 620.0, 300.0, 58.0),
        true,
        false,
    ) {
        if let Some(source) = rfd::FileDialog::new()
            .add_filter(
                text(lang, Text::ImageFilter),
                &["png", "jpg", "jpeg", "webp"],
            )
            .set_title(text(lang, Text::ChooseSkin))
            .pick_file()
        {
            match import_skin(&source) {
                Ok(path) => {
                    app.settings.skin_path = path.to_string_lossy().into_owned();
                    app.load_skin_texture();
                    app.refresh_skin_previews();
                    app.notice = text(lang, Text::SkinLoaded).into();
                }
                Err(error) => app.notice = error,
            }
        }
    }
    if app.ui.button(
        text(lang, Text::OpenSkinsFolder),
        r(560.0, 620.0, 420.0, 58.0),
        true,
        false,
    ) {
        if let Err(error) = open_skins_dir() {
            app.notice = error;
        }
    }
    if app.ui.button(
        text(lang, Text::RefreshSkins),
        r(1000.0, 620.0, 240.0, 58.0),
        true,
        false,
    ) {
        app.refresh_skin_previews();
        app.skins_scroll_target = 0.0;
    }
    app.apply_settings(&old);
}
