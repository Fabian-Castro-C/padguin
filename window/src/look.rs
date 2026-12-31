//! Remembers whether the window is dark or light.

use padguin::named::Named;
use padguin::settings::{self, Setting};
use slint::ComponentHandle;

use crate::ui::{App, Scheme, State, Theme};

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

/// By its place in the list of the window. The error says why it will not be remembered.
pub fn choose(app: &App, place: i32) -> std::io::Result<()> {
    let look = Look::VALUES.get(place as usize);
    let look = look.map_or(Look::default(), |(look, _)| *look);
    apply(app, look);
    settings::save(look)
}

fn apply(app: &App, look: Look) {
    let place = Look::VALUES.iter().position(|(other, _)| *other == look);
    app.global::<State>()
        .set_look(place.unwrap_or_default() as i32);
    app.global::<Theme>().set_scheme(match look {
        Look::System => Scheme::System,
        Look::Dark => Scheme::Dark,
        Look::Light => Scheme::Light,
    });
}
