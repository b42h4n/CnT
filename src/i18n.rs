use caramelt_n_taffy::settings::Language;

#[derive(Clone, Copy)]
pub enum Text {
    Back,
    Play,
    Settings,
    Exit,
    Online,
    P2p,
    Offline,
    Soon,
    CreateRoom,
    Connect,
    BotCount,
    Difficulty,
    Easy,
    Normal,
    Hard,
    RoomSettings,
    MaxPlayers,
    TcpPort,
    PortRange,
    Players,
    Free,
    Host,
    You,
    RoomIpTitle,
    CopyAddress,
    AddressCopied,
    WaitingRoom,
    Connected,
    Nickname,
    WaitingHost,
    Connecting,
    Cancel,
    StartGame,
    JoinRoom,
    HostIp,
    PasteHint,
    Volume,
    Fullscreen,
    Enabled,
    Disabled,
    Resolution,
    FpsLimit,
    Unlimited,
    ControlKey,
    PressKey,
    InvalidKey,
    ChipSkin,
    DefaultSkin,
    CustomSkin,
    Upload,
    OpenSkinsFolder,
    RefreshSkins,
    ImageFilter,
    ChooseSkin,
    SkinLoaded,
    SkinHint,
    Eliminated,
    HoldKey,
    Victory,
    Defeat,
    Pause,
    MatchContinues,
    Resume,
    HostStartsRematch,
    Restart,
    MainMenu,
    Serve,
    Match,
    MatchOver,
    LocalIp,
    Port,
    NetworkHint,
    Language,
    Russian,
    English,
    Main,
    Skins,
}

pub fn text(language: Language, key: Text) -> &'static str {
    let en = matches!(language, Language::En);
    match key {
        Text::Back => {
            if en {
                "Back"
            } else {
                "Назад"
            }
        }
        Text::Play => {
            if en {
                "Play"
            } else {
                "Играть"
            }
        }
        Text::Settings => {
            if en {
                "Settings"
            } else {
                "Настройки"
            }
        }
        Text::Exit => {
            if en {
                "Exit"
            } else {
                "Выйти"
            }
        }
        Text::Online => {
            if en {
                "Online"
            } else {
                "Онлайн"
            }
        }
        Text::P2p => "P2P",
        Text::Offline => {
            if en {
                "Offline"
            } else {
                "Офлайн"
            }
        }
        Text::Soon => {
            if en {
                "Soon"
            } else {
                "Скоро"
            }
        }
        Text::CreateRoom => {
            if en {
                "Create room"
            } else {
                "Создать комнату"
            }
        }
        Text::Connect => {
            if en {
                "Connect"
            } else {
                "Подключиться"
            }
        }
        Text::BotCount => {
            if en {
                "Number of bots"
            } else {
                "Количество ботов"
            }
        }
        Text::Difficulty => {
            if en {
                "Difficulty"
            } else {
                "Сложность"
            }
        }
        Text::Easy => "Easy",
        Text::Normal => "Normal",
        Text::Hard => "Hard",
        Text::RoomSettings => {
            if en {
                "Room settings"
            } else {
                "Настройки комнаты"
            }
        }
        Text::MaxPlayers => {
            if en {
                "Maximum players"
            } else {
                "Максимум игроков"
            }
        }
        Text::TcpPort => "TCP-порт",
        Text::PortRange => {
            if en {
                "Port must be from 1024 to 65535"
            } else {
                "Порт должен быть от 1024 до 65535"
            }
        }
        Text::Players => {
            if en {
                "Players"
            } else {
                "Игроки"
            }
        }
        Text::Free => {
            if en {
                "free"
            } else {
                "свободно"
            }
        }
        Text::Host => {
            if en {
                "host"
            } else {
                "хост"
            }
        }
        Text::You => {
            if en {
                "you"
            } else {
                "вы"
            }
        }
        Text::RoomIpTitle => {
            if en {
                "Your IP for connecting to the room"
            } else {
                "Ваш IP для подключения к комнате"
            }
        }
        Text::CopyAddress => {
            if en {
                "Copy address"
            } else {
                "Копировать адрес"
            }
        }
        Text::AddressCopied => {
            if en {
                "Address copied"
            } else {
                "Адрес скопирован"
            }
        }
        Text::WaitingRoom => {
            if en {
                "Waiting room"
            } else {
                "Комната ожидания"
            }
        }
        Text::Connected => {
            if en {
                "Status: connected"
            } else {
                "Статус: подключено"
            }
        }
        Text::Nickname => {
            if en {
                "Nickname"
            } else {
                "Никнейм"
            }
        }
        Text::WaitingHost => {
            if en {
                "Waiting for the host to start the game..."
            } else {
                "Ожидание начала игры хостом..."
            }
        }
        Text::Connecting => {
            if en {
                "Status: connecting..."
            } else {
                "Статус: подключение..."
            }
        }
        Text::Cancel => {
            if en {
                "Cancel"
            } else {
                "Отмена"
            }
        }
        Text::StartGame => {
            if en {
                "Start game"
            } else {
                "Начать игру"
            }
        }
        Text::JoinRoom => {
            if en {
                "Join room"
            } else {
                "Подключение к комнате"
            }
        }
        Text::HostIp => {
            if en {
                "Host IP address"
            } else {
                "IP-адрес хоста"
            }
        }
        Text::PasteHint => {
            if en {
                "Format: 192.168.1.100:7777 (paste with Ctrl+V)"
            } else {
                "Формат: 192.168.1.100:7777  (вставка Ctrl+V)"
            }
        }
        Text::Volume => {
            if en {
                "Volume"
            } else {
                "Громкость"
            }
        }
        Text::Fullscreen => {
            if en {
                "Fullscreen"
            } else {
                "Полный экран"
            }
        }
        Text::Enabled => {
            if en {
                "On"
            } else {
                "Включён"
            }
        }
        Text::Disabled => {
            if en {
                "Off"
            } else {
                "Выключен"
            }
        }
        Text::Resolution => {
            if en {
                "Window resolution"
            } else {
                "Разрешение окна"
            }
        }
        Text::FpsLimit => "FPS",
        Text::Unlimited => {
            if en {
                "Unlimited"
            } else {
                "Без лимита"
            }
        }
        Text::ControlKey => {
            if en {
                "Control key"
            } else {
                "Клавиша управления"
            }
        }
        Text::PressKey => {
            if en {
                "Press a key..."
            } else {
                "Нажмите клавишу…"
            }
        }
        Text::InvalidKey => {
            if en {
                "This key cannot be assigned"
            } else {
                "Эту клавишу назначить нельзя"
            }
        }
        Text::ChipSkin => {
            if en {
                "Chip skin"
            } else {
                "Скин фишки"
            }
        }
        Text::DefaultSkin => {
            if en {
                "Default"
            } else {
                "Стандартный"
            }
        }
        Text::CustomSkin => {
            if en {
                "Custom skin"
            } else {
                "Свой скин"
            }
        }
        Text::Upload => {
            if en {
                "Upload..."
            } else {
                "Загрузить..."
            }
        }
        Text::OpenSkinsFolder => {
            if en {
                "Skins folder..."
            } else {
                "Папка со скинами..."
            }
        }
        Text::RefreshSkins => {
            if en {
                "Refresh"
            } else {
                "Обновить"
            }
        }
        Text::ImageFilter => {
            if en {
                "Images"
            } else {
                "Изображения"
            }
        }
        Text::ChooseSkin => {
            if en {
                "Choose a square skin"
            } else {
                "Выберите квадратный скин"
            }
        }
        Text::SkinLoaded => {
            if en {
                "Skin loaded"
            } else {
                "Скин загружен"
            }
        }
        Text::SkinHint => {
            if en {
                "Square 1:1 image. Left mouse button also works."
            } else {
                "Квадратная картинка 1:1. Также работает левая кнопка мыши."
            }
        }
        Text::Eliminated => {
            if en {
                "You are eliminated — spectating"
            } else {
                "Вы выбыли — наблюдаете за матчем"
            }
        }
        Text::HoldKey => {
            if en {
                "Hold"
            } else {
                "Держите"
            }
        }
        Text::Victory => {
            if en {
                "Victory!"
            } else {
                "Победа!"
            }
        }
        Text::Defeat => {
            if en {
                "Defeat"
            } else {
                "Поражение"
            }
        }
        Text::Pause => {
            if en {
                "Pause"
            } else {
                "Пауза"
            }
        }
        Text::MatchContinues => {
            if en {
                "Match continues for other players"
            } else {
                "Матч у других игроков продолжается"
            }
        }
        Text::Resume => {
            if en {
                "Resume"
            } else {
                "Продолжить"
            }
        }
        Text::HostStartsRematch => {
            if en {
                "The host starts the rematch"
            } else {
                "Реванш запускает хост"
            }
        }
        Text::Restart => {
            if en {
                "Restart"
            } else {
                "Начать заново"
            }
        }
        Text::MainMenu => {
            if en {
                "Main menu"
            } else {
                "В главное меню"
            }
        }
        Text::Serve => {
            if en {
                "Serve"
            } else {
                "Подача"
            }
        }
        Text::Match => {
            if en {
                "Match in progress"
            } else {
                "Идёт матч"
            }
        }
        Text::MatchOver => {
            if en {
                "Match over"
            } else {
                "Матч окончен"
            }
        }
        Text::LocalIp => {
            if en {
                "Local IP"
            } else {
                "Локальный IP"
            }
        }
        Text::Port => {
            if en {
                "Port"
            } else {
                "Порт"
            }
        }
        Text::NetworkHint => {
            if en {
                "This address works on one network. Internet: public IP and port forwarding (README)."
            } else {
                "Этот адрес работает в одной сети. Через интернет: публичный IP и проброс порта (README)."
            }
        }
        Text::Language => {
            if en {
                "Language"
            } else {
                "Язык"
            }
        }
        Text::Russian => "Русский",
        Text::English => "English",
        Text::Main => {
            if en {
                "Main"
            } else {
                "Основное"
            }
        }
        Text::Skins => {
            if en {
                "Skins"
            } else {
                "Скины"
            }
        }
    }
}

pub fn network_error(language: Language, reason: &str) -> String {
    if !matches!(language, Language::En) {
        return reason.to_string();
    }
    if reason.contains("Неверный IP-адрес") {
        "Invalid IP address. Format: 192.168.1.100:7777".into()
    } else if reason.contains("Сервер недоступен") {
        reason.replace("Сервер недоступен", "Server unavailable")
    } else if reason.contains("Соединение потеряно") {
        "Connection lost".into()
    } else if reason.contains("Комната заполнена") {
        "Room is full".into()
    } else if reason.contains("Комната уже началась") {
        "Room has already started".into()
    } else if reason.contains("Разные версии игры") {
        "Different game versions".into()
    } else if reason.contains("Хост закрыл комнату") {
        "The host closed the room".into()
    } else {
        reason.to_string()
    }
}
