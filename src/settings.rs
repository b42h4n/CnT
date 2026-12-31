use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const RESOLUTIONS: [(u32, u32); 4] = [(1024, 576), (1280, 720), (1600, 900), (1920, 1080)];
/// 0 = без ограничения.
pub const FPS_LIMITS: [u32; 7] = [30, 60, 120, 144, 240, 360, 0];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ru,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub volume: f32,
    pub fullscreen: bool,
    pub resolution: (u32, u32),
    pub fps_limit: u32,
    pub action_key: String,
    pub nickname: String,
    pub port: u16,
    pub skin_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: Language::En,
            volume: 0.6,
            fullscreen: true,
            resolution: (1280, 720),
            fps_limit: 60,
            action_key: "Space".into(),
            nickname: std::env::var("USER").unwrap_or_else(|_| "Игрок".into()),
            port: 7777,
            skin_path: String::new(),
        }
    }
}

pub fn default_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))
        .unwrap_or_else(|| ".".into());
    base.join("CnT").join("settings.json")
}

impl Settings {
    /// Отсутствующий или повреждённый файл заменяется настройками по умолчанию.
    pub fn load(path: &Path) -> Self {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        s.volume = s.volume.clamp(0.0, 1.0);
        if !RESOLUTIONS.contains(&s.resolution) {
            s.resolution = (1280, 720);
        }
        s
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)
    }
}

pub fn skins_dir() -> PathBuf {
    default_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("skins")
}

pub fn open_skins_dir() -> Result<(), String> {
    let dir = skins_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку скинов: {e}"))?;

    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("explorer");
        command.arg(&dir);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "macos")]
    command.arg(&dir);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    command.arg(&dir);

    command
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Не удалось открыть папку скинов: {e}"))
}

pub fn skin_files() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(skins_dir()) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        })
        .collect();
    files.sort();
    files
}

pub fn import_skin(source: &Path) -> Result<PathBuf, String> {
    let image = image::ImageReader::open(source)
        .map_err(|e| format!("Не удалось открыть файл: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("Не удалось определить формат: {e}"))?
        .decode()
        .map_err(|e| format!("Не удалось прочитать изображение: {e}"))?;
    if image.width() != image.height() {
        return Err("Изображение должно быть квадратным (например, 512 × 512)".into());
    }

    let size = 512u32;
    let mut rgba = image
        .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let center = (size as f32 - 1.0) / 2.0;
    let radius = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            if dx * dx + dy * dy > radius * radius {
                rgba.get_pixel_mut(x, y).0[3] = 0;
            }
        }
    }

    let dir = skins_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку скинов: {e}"))?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("skin");
    let safe_stem: String = stem
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(40)
        .collect();
    let name = format!(
        "{}-{}.png",
        if safe_stem.is_empty() {
            "skin"
        } else {
            &safe_stem
        },
        timestamp
    );
    let destination = dir.join(name);
    rgba.save(&destination)
        .map_err(|e| format!("Не удалось сохранить скин: {e}"))?;
    Ok(destination)
}
