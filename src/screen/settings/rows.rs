//! What the settings view lists.

use std::env;
use std::path::Path;

use super::Around;
use crate::config::{self, Choices, Key};
use crate::grip::Grip;
use crate::remap::NOTHING;
use crate::status::Emulators;

/// For a game that does not say otherwise.
const AS_ALWAYS: &str = "as always";

/// Something to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Item {
    /// Whose settings the view shows.
    #[default]
    Scope,
    /// Something that the file says.
    Key(Key),
    /// The gamepad for everyone.
    Mode,
    Grip,
    Autostart,
    /// The file itself.
    File,
}

pub struct Row {
    pub item: Item,
    /// Starts another part of the list.
    pub title: Option<&'static str>,
    pub label: String,
    pub value: String,
    /// Nothing that the user chose here.
    pub is_usual: bool,
    pub note: &'static str,
}

impl Item {
    /// The rest has only a few values, and the arrows are enough.
    pub fn can_be_typed(self) -> bool {
        match self {
            Self::Scope => true,
            Self::Key(key) => !matches!(key, Key::Mode | Key::Table | Key::Cemuhook),
            _ => false,
        }
    }

    /// What can be typed.
    pub fn help(self) -> &'static str {
        match self {
            Self::Scope => "the name of a game, or nothing for every game",
            Self::Key(Key::Vibration) => "0 to 100",
            Self::Key(Key::TableSpeed | Key::GyroSpeed) => "0.1 to 10",
            Self::Key(Key::Gyro) => "a button to hold, always or off",
            Self::Key(Key::CemuhookPort) => "1024 to 65535",
            Self::Key(Key::Button(_) | Key::TableButton(_)) => {
                "A, L+ZL, LeftClick... or none. Nothing to do its own job"
            }
            _ => "",
        }
    }
}

pub fn rows(game: Option<&str>, choices: &Choices, around: Around) -> Vec<Row> {
    let keys = config::keys(game.is_some());
    let part = |is_in: fn(Key) -> bool| {
        let keys = keys.iter().filter(move |key| is_in(**key));
        let rows = keys.map(|&key| {
            let has_value = key.value(choices).is_some();
            let is_inherited = game.is_some() && !choices.is_own(key);
            Row {
                is_usual: is_inherited || !has_value,
                note: if is_inherited && has_value {
                    AS_ALWAYS
                } else {
                    ""
                },
                ..row(Item::Key(key), &label(key), value(key, choices, around))
            }
        });
        rows.collect::<Vec<_>>()
    };
    let scope = game.unwrap_or("Every game").to_string();
    let mut program = part(Key::is_shared);
    if game.is_none() {
        program.extend(of_the_program(around));
    }
    let is_mouse = |key| {
        let all = [Key::Table, Key::TableSpeed, Key::Gyro, Key::GyroSpeed];
        all.contains(&key)
    };
    [
        vec![row(Item::Scope, "Settings for", scope)],
        part(|key| matches!(key, Key::Mode | Key::Vibration)),
        titled("Mouse", part(is_mouse)),
        titled("sw2pad", program),
        titled("Buttons", part(|key| matches!(key, Key::Button(_)))),
        titled(
            "Buttons of a Joy-Con on a table",
            part(|key| matches!(key, Key::TableButton(_))),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What does not depend on the game nor on the file.
fn of_the_program(around: Around) -> [Row; 4] {
    let joycons = match around.status.grip {
        Grip::Joined => "join on their own",
        Grip::Separate => "stay separate",
    };
    let path = config::path().map_or(String::new(), |path| short(&path));
    let mode = around.status.mode.label().to_string();
    [
        row(Item::Mode, "Gamepad for everyone", mode),
        row(Item::Grip, "Joy-Con", joycons.to_string()),
        row(
            Item::Autostart,
            "Start when you log in",
            on(around.autostart),
        ),
        row(Item::File, "Configuration file", path),
    ]
}

fn row(item: Item, label: &str, value: String) -> Row {
    Row {
        item,
        title: None,
        label: label.to_string(),
        value,
        is_usual: false,
        note: "",
    }
}

fn titled(title: &'static str, mut rows: Vec<Row>) -> Vec<Row> {
    if let Some(first) = rows.first_mut() {
        first.title = Some(title);
    }
    rows
}

fn label(key: Key) -> String {
    match key {
        Key::Button(button) | Key::TableButton(button) => return button.names().join("+"),
        Key::Mode => "Gamepad",
        Key::Vibration => "Vibration",
        Key::Table => "A Joy-Con on a table is a mouse",
        Key::TableSpeed => "Speed on a table",
        Key::Gyro => "Turning moves the pointer",
        Key::GyroSpeed => "Speed when turning",
        Key::Cemuhook => "Emulators can read motion",
        Key::CemuhookPort => "Port for emulators",
        Key::Buttons | Key::TableButtons => "",
    }
    .to_string()
}

fn value(key: Key, choices: &Choices, around: Around) -> String {
    let text = key.value(choices);
    match (key, text) {
        (Key::Mode, _) => choices
            .mode
            .map_or("the one of each player", |mode| mode.label())
            .to_string(),
        (Key::Vibration, Some(text)) => format!("{text}%"),
        (Key::Gyro, Some(text)) if text != "off" && text != "always" => {
            format!("while holding {text}")
        }
        (Key::CemuhookPort, Some(text)) => match around.status.emulators {
            Emulators::Blocked(_) => format!("{text}, in use by something else"),
            _ => text,
        },
        (Key::Button(_) | Key::TableButton(_), None) => "itself".into(),
        (Key::Button(_) | Key::TableButton(_), Some(text)) if text == NOTHING => "nothing".into(),
        (_, text) => text.unwrap_or_default(),
    }
}

/// The way people write it.
fn short(path: &Path) -> String {
    let home = env::var_os("HOME").unwrap_or_default();
    match path.strip_prefix(home) {
        Ok(rest) => Path::new("~").join(rest).display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

fn on(on: bool) -> String {
    if on { "on" } else { "off" }.to_string()
}
