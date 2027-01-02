//! What each setting says now, and what comes before and after that.

use super::{Change, Choices, Key};
use crate::cemuhook::Port;
use crate::gamepad::Mode;
use crate::mouse::{Clicks, Gyro};
use crate::named::Named;
use crate::protocol::buttons::Buttons;
use crate::remap::NOTHING;

/// In percent.
const VIBRATION_STEP: u8 = 10;
const SPEED_STEP: f32 = 0.1;
/// The one that rests under a finger that has nothing to do in most games.
const HOLD: Buttons = Buttons::ZL;

/// Every setting that there can be, for every game or for one.
pub fn keys(is_game: bool) -> Vec<Key> {
    let button = |&(button, _): &(Buttons, _)| Key::Button(button);
    let one = [Key::Mode, Key::Vibration, Key::XboxLetters].into_iter();
    let mouse = [Key::Table, Key::TableSpeed, Key::Gyro, Key::GyroSpeed];
    let shared = [Key::Cemuhook, Key::CemuhookPort];
    one.filter(|&key| is_game || key != Key::Mode)
        .chain(mouse)
        .chain(shared.into_iter().filter(|_| !is_game))
        .chain(Buttons::ALL.iter().map(button))
        .chain(table_buttons().map(Key::TableButton))
        .collect()
}

/// Those of the Joy-Con. The Pro Controller cannot be a mouse on a table.
pub fn table_buttons() -> impl Iterator<Item = Buttons> {
    let all = Buttons::ALL.iter().map(|&(button, _)| button);
    all.filter(|&button| button != Buttons::GL && button != Buttons::GR)
}

impl Key {
    /// As [`Key::change`] takes it. `None` if it is as usual and has no name of its own:
    /// a button that does its own job, or a game that needs no gamepad.
    pub fn value(self, choices: &Choices) -> Option<String> {
        let on = |on: bool| if on { "on" } else { "off" }.to_string();
        Some(match self {
            Self::Mode => return choices.mode.map(|mode| mode.name().to_string()),
            Self::Vibration => choices.vibration.get().to_string(),
            Self::XboxLetters => on(choices.xbox_letters),
            Self::Button(button) => {
                let all = choices.buttons.iter().chain(&choices.usual_buttons);
                return target(all, button);
            }
            Self::TableButton(button) => {
                return target(choices.mouse.buttons.entries().iter(), button);
            }
            Self::Buttons | Self::TableButtons => return None,
            Self::Table => on(choices.mouse.table),
            Self::TableSpeed => choices.mouse.table_speed.get().to_string(),
            Self::Gyro => choices.mouse.gyro.to_string(),
            Self::GyroSpeed => choices.mouse.gyro_speed.get().to_string(),
            Self::Cemuhook => on(choices.cemuhook.enabled),
            Self::CemuhookPort => choices.cemuhook.port.get().to_string(),
        })
    }

    /// The change to the value after this one, or before it. `None` at the ends.
    pub fn step(self, choices: &Choices, up: bool) -> Option<Change> {
        let faster = |speed: f32| {
            let next = speed + if up { SPEED_STEP } else { -SPEED_STEP };
            self.change(&format!("{next:.1}")).ok()
        };
        let act = |options: Vec<String>| {
            let options = options.into_iter().map(Some);
            let options: Vec<_> = [None].into_iter().chain(options).collect();
            let next = around(&options, &self.value(choices), up)?;
            match next {
                Some(next) => self.change(&next).ok(),
                None => Some(Change::Forget(self)),
            }
        };
        match self {
            Self::Mode => act(Mode::VALUES.iter().map(|(_, n)| n.to_string()).collect()),
            Self::Vibration => {
                let next = choices.vibration.step(up, VIBRATION_STEP);
                (next != choices.vibration).then_some(Change::Vibration(next))
            }
            Self::XboxLetters => Some(Change::XboxLetters(!choices.xbox_letters)),
            Self::Button(_) | Self::TableButton(_) => act(targets()),
            Self::Buttons | Self::TableButtons => None,
            Self::Table => Some(Change::Table(!choices.mouse.table)),
            Self::TableSpeed => faster(choices.mouse.table_speed.get()),
            Self::GyroSpeed => faster(choices.mouse.gyro_speed.get()),
            Self::Gyro => {
                let hold = match choices.mouse.gyro {
                    hold @ Gyro::While(_) => hold,
                    _ => Gyro::While(HOLD),
                };
                around(&[Gyro::Off, hold, Gyro::Always], &choices.mouse.gyro, up).map(Change::Gyro)
            }
            Self::Cemuhook => Some(Change::Cemuhook(!choices.cemuhook.enabled)),
            Self::CemuhookPort => {
                let port = i64::from(choices.cemuhook.port.get());
                let next = Port::try_from(if up { port + 1 } else { port - 1 });
                next.ok().map(Change::CemuhookPort)
            }
        }
    }
}

/// What a button can do besides its own job, by name. Nothing goes first.
fn targets() -> Vec<String> {
    let buttons = Buttons::ALL.iter().map(|(_, name)| *name);
    let clicks = Clicks::ALL.names().into_iter();
    let all = [NOTHING].into_iter().chain(buttons).chain(clicks);
    all.map(str::to_string).collect()
}

fn target<'a>(
    mut entries: impl Iterator<Item = &'a (Buttons, String)>,
    button: Buttons,
) -> Option<String> {
    let found = entries.find(|(from, _)| *from == button);
    found.map(|(_, to)| to.clone())
}

/// The one next to `now`, starting again after the last one.
fn around<T: Clone + PartialEq>(options: &[T], now: &T, up: bool) -> Option<T> {
    let at = options.iter().position(|option| option == now).unwrap_or(0);
    let by = if up { 1 } else { options.len().checked_sub(1)? };
    options.get((at + by) % options.len()).cloned()
}

#[cfg(test)]
#[path = "../../tests/config/value.rs"]
mod tests;
