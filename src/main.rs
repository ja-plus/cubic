#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{Bitmap, Options};
use cubic::config::{AppConfig, DEFAULT_WINDOW_SIZE, MIN_WINDOW_SIZE, clamp_window_size};
use cubic::i18n::tr;
use cubic::ui::CubicApp;

fn main() -> Result<(), cpui::Error> {
    let config = AppConfig::load();
    let size = clamp_window_size(config.window_size.unwrap_or(DEFAULT_WINDOW_SIZE), None);
    let mut options = Options::new(format!("Cubic · {}", tr("Docker 管理器")))
        .size(size.0, size.1)
        .min_size(MIN_WINDOW_SIZE.0, MIN_WINDOW_SIZE.1)
        .centered()
        .appearance(config.theme.appearance())
        .locale(config.language.locale());
    if let Ok(icon) = Bitmap::from_png(include_bytes!("../icons/window.png")) {
        options = options.icon(icon);
    }
    cpui::run(options, CubicApp::default())
}
