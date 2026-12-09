#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{Bitmap, Options};
use dockerc::config::AppConfig;
use dockerc::ui::DockApp;

fn main() -> Result<(), cpui::Error> {
    let config = AppConfig::load();
    let mut options = Options::new("DockRC · Docker Manager")
        .size(1280, 800)
        .min_size(960, 600)
        .centered()
        .appearance(config.theme.appearance());
    if let Ok(icon) = Bitmap::from_png(include_bytes!("../icons/window.png")) {
        options = options.icon(icon);
    }
    cpui::run(options, DockApp::default())
}
