//! Desktop light/dark appearance for `ThemeMode::Auto`.
//!
//! CPUI reads `org.freedesktop.portal.Settings` on Linux. DDE does not offer that portal, so
//! CPUI falls back to light even when the desktop uses a dark GTK theme. Read DDE's own
//! appearance service instead; elsewhere `appearance()` returns `None` and CPUI decides.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

use cpui::{Appearance, Waker};

const LIGHT: u8 = 1;
const DARK: u8 = 2;

/// How often the background thread asks DDE for its GTK theme.
const POLL: Duration = Duration::from_secs(1);

#[derive(Clone, Default)]
pub struct SystemTheme {
    value: Arc<AtomicU8>,
    started: Arc<AtomicBool>,
}

impl SystemTheme {
    /// Read the desktop before the window is created, so the first frame has the right theme.
    pub fn probe(&self) {
        #[cfg(target_os = "linux")]
        if deepin()
            && let Some(theme) = gtk_theme()
        {
            self.value.store(mode(&theme), Ordering::Relaxed);
        }
    }

    /// Follow desktop changes from a background thread; `wake` redraws the app on a change.
    pub fn watch(&self, wake: Waker) {
        #[cfg(target_os = "linux")]
        if deepin() && !self.started.swap(true, Ordering::Relaxed) {
            let value = Arc::clone(&self.value);
            let _ = std::thread::Builder::new()
                .name("cubic-theme".into())
                .spawn(move || {
                    loop {
                        if let Some(theme) = gtk_theme() {
                            let next = mode(&theme);
                            if value.load(Ordering::Relaxed) != next {
                                value.store(next, Ordering::Relaxed);
                                wake.wake();
                            }
                        }
                        std::thread::sleep(POLL);
                    }
                });
        }
        #[cfg(not(target_os = "linux"))]
        let _ = wake;
    }

    /// The appearance for `ThemeMode::Auto`, or `None` to let CPUI follow the system itself.
    pub fn appearance(&self) -> Option<Appearance> {
        match self.value.load(Ordering::Relaxed) {
            LIGHT => Some(Appearance::Light),
            DARK => Some(Appearance::Dark),
            _ => None,
        }
    }
}

#[cfg(target_os = "linux")]
fn mode(theme: &str) -> u8 {
    if theme.to_ascii_lowercase().contains("dark") {
        DARK
    } else {
        LIGHT
    }
}

#[cfg(target_os = "linux")]
fn deepin() -> bool {
    ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .any(|value| {
            let value = value.to_ascii_lowercase();
            value.contains("dde") || value == "deepin"
        })
}

#[cfg(target_os = "linux")]
fn gtk_theme() -> Option<String> {
    use zbus::blocking::{Connection, Proxy};

    let connection = Connection::session().ok()?;
    let proxy = Proxy::new(
        &connection,
        "org.deepin.dde.Appearance1",
        "/org/deepin/dde/Appearance1",
        "org.deepin.dde.Appearance1",
    )
    .ok()?;
    proxy.get_property::<String>("GtkTheme").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_until_the_desktop_is_read() {
        let theme = SystemTheme::default();
        assert_eq!(theme.appearance(), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dde_dark_theme() {
        assert_eq!(mode("deepin-dark"), DARK);
        assert_eq!(mode("deepin"), LIGHT);
    }
}
