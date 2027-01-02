//! What games see of each button.

use padguin::config::Choices;
use padguin::gamepad::Mode;
use padguin::protocol::buttons::Buttons;
use padguin::status::Player;

use crate::buttons;

/// Where a button ends up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    /// Each one is the button that a controller has there.
    pub places: Buttons,
    /// What games call that. Empty if it does nothing.
    pub name: String,
}

/// What a button of this player does on this gamepad with these settings.
pub fn of(
    player: &Player,
    button: Buttons,
    mode: Mode,
    choices: &Choices,
    is_on_table: bool,
) -> Outcome {
    if !buttons::of(player).contains(button) {
        return Outcome::default();
    }
    // On a table, a Joy-Con first does what it does there.
    let table = &choices.mouse.buttons;
    let (held, mut clicks) = match is_on_table {
        true => (table.apply(button), table.clicks(button).names()),
        false => (button, Vec::new()),
    };
    let held = buttons::configured(player, held);
    clicks.extend(choices.remap.clicks(held).names());
    let places = mode.pressed(choices.remap.apply(held), choices.xbox_letters);
    let clicks = clicks.into_iter().map(buttons::label);
    let names = mode.names_of(places).into_iter().map(String::from);
    Outcome {
        places,
        name: names.chain(clicks).collect::<Vec<_>>().join(" + "),
    }
}

#[cfg(test)]
#[path = "../tests/outcome.rs"]
mod tests;
