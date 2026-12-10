//! Small JSON settings file shared by the UI and the worker.

use crate::i18n::{self, Language};
use cpui::Appearance;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Follow the operating system.
    #[default]
    Auto,
    /// Always use the light theme.
    Light,
    /// Always use the dark theme.
    Dark,
}

impl ThemeMode {
    pub fn appearance(self) -> Appearance {
        match self {
            Self::Auto => Appearance::System,
            Self::Light => Appearance::Light,
            Self::Dark => Appearance::Dark,
        }
    }
}

/// The window size a first launch opens at, in logical pixels.
pub const DEFAULT_WINDOW_SIZE: (f32, f32) = (1080.0, 700.0);
/// The smallest the window may be dragged, in logical pixels.
pub const MIN_WINDOW_SIZE: (f32, f32) = (960.0, 600.0);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: ThemeMode,
    /// Chosen once, on install or first launch; an app update reads it back unchanged.
    #[serde(default = "Language::detect")]
    pub language: Language,
    pub compose_dir: String,
    pub build_context: String,
    pub build_tag: String,
    /// The window size the user left it at, in logical pixels; `None` until they resize it.
    pub window_size: Option<(f32, f32)>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Auto,
            language: Language::detect(),
            compose_dir: String::new(),
            build_context: String::new(),
            build_tag: String::new(),
            window_size: None,
        }
    }
}

/// Keeps a saved window size usable: at least the minimum, and never wider or taller than
/// `bounds`, which is the screen's work area when it is known.
pub fn clamp_window_size(size: (f32, f32), bounds: Option<(f32, f32)>) -> (f32, f32) {
    let mut width = size.0.max(MIN_WINDOW_SIZE.0);
    let mut height = size.1.max(MIN_WINDOW_SIZE.1);
    if let Some((max_width, max_height)) = bounds {
        width = width.min(max_width.max(MIN_WINDOW_SIZE.0));
        height = height.min(max_height.max(MIN_WINDOW_SIZE.1));
    }
    (width.round(), height.round())
}

/// The per-user directory the platform keeps application settings in.
fn config_base() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));

    base.unwrap_or_else(|| PathBuf::from("."))
}

impl AppConfig {
    pub fn path() -> PathBuf {
        config_base().join("cubic").join("config.json")
    }

    /// Settings written while the app was still called `dockerc`.
    fn legacy_path() -> PathBuf {
        config_base().join("dockerc").join("config.json")
    }

    /// Decodes a settings file and reports whether it already named a language. A file written
    /// before translations existed gets the detected language saved back, so a later app update
    /// never re-detects it.
    fn decode(text: &str) -> Option<(Self, bool)> {
        let config: Self = serde_json::from_str(text).ok()?;
        let had_language = serde_json::from_str::<Value>(text)
            .ok()?
            .get("language")
            .is_some();
        Some((config, had_language))
    }

    fn adopt(config: Self, had_language: bool) -> Self {
        if !had_language {
            let _ = config.save();
        }
        i18n::set_language(config.language);
        config
    }

    pub fn load() -> Self {
        if let Ok(text) = std::fs::read_to_string(Self::path()) {
            if let Some((config, had_language)) = Self::decode(&text) {
                return Self::adopt(config, had_language);
            }
        }
        // First launch after the rename: adopt the settings saved under the old
        // directory. The old file is left in place as a backup.
        if let Ok(text) = std::fs::read_to_string(Self::legacy_path()) {
            if let Some((config, had_language)) = Self::decode(&text) {
                let adopted = Self::adopt(config, had_language);
                let _ = adopted.save();
                return adopted;
            }
        }
        // A fresh install: choose the language from the system now and write it down, so
        // updating the app later leaves the choice alone.
        let config = Self::default();
        let _ = config.save();
        Self::adopt(config, true)
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        std::fs::write(path, text).map_err(|error| error.to_string())
    }
}
