//! Remembers whether the window is dark or light.

use slint::ComponentHandle;
use sw2pad::named::Named;
use sw2pad::settings::{self, Setting};

use crate::ui::{App, Scheme, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Look {
    /// Like the rest of the desktop.
    #[default]
    System,
    Dark,
    Light,
}

impl Named for Look {
    const VALUES: &[(Self, &str)] = &[
        (Self::System, "system"),
        (Self::Dark, "dark"),
        (Self::Light, "light"),
    ];
}

impl Setting for Look {
    const KEY: &str = "look";
}

pub fn restore(app: &App) {
    apply(app, settings::load());
}

/// The error says why it will not be remembered.
pub fn set_dark(app: &App, dark: bool) -> std::io::Result<()> {
    let look = if dark { Look::Dark } else { Look::Light };
    apply(app, look);
    settings::save(look)
}

fn apply(app: &App, look: Look) {
    app.global::<Theme>().set_scheme(match look {
        Look::System => Scheme::System,
        Look::Dark => Scheme::Dark,
        Look::Light => Scheme::Light,
    });
}
