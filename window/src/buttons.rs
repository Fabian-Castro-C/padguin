//! Which buttons each controller has, and what to call what they do.

use padguin::layout;
use padguin::protocol::advertisement::Model;
use padguin::protocol::buttons::Buttons;
use padguin::status::Player;

/// How many numbers buttons use.
pub const COUNT: usize = 26;

const SIDES: [(Model, Buttons); 2] = [
    (Model::JoyConLeft, Buttons(0x00FF_2900)),
    (Model::JoyConRight, Buttons(0x0000_56FF)),
];
const RAILS: Buttons = Buttons(1 << 4 | 1 << 5 | 1 << 20 | 1 << 21);

pub fn from_number(number: i32) -> Option<Buttons> {
    let number = u32::try_from(number).ok()?;
    ((number as usize) < COUNT).then(|| Buttons(1 << number))
}

/// Those that the controllers of a player have.
pub fn of(player: &Player) -> Buttons {
    let models = player.controllers.iter().map(|c| c.model);
    let all = models.map(|model| {
        let side = SIDES.iter().find(|(m, _)| *m == model);
        side.map_or(everything().without(RAILS), |&(_, buttons)| buttons)
    });
    all.fold(Buttons::default(), |all, buttons| all | buttons)
}

/// The one to start with: those on the back have no job in most games.
pub fn first(player: &Player) -> i32 {
    let own = of(player);
    let best = [Buttons(1 << 25), Buttons::A, Buttons::UP];
    let best = best.into_iter().find(|b| own.contains(*b));
    best.map_or(0, |b| b.0.trailing_zeros() as i32)
}

/// What the configuration calls a button of this player. A Joy-Con on its own is held
/// sideways, and then its buttons count as others.
pub fn configured(player: &Player, button: Buttons) -> Buttons {
    match player.controllers[..] {
        [only] if !player.joined => layout::name_alone(only.model, button),
        _ => button,
    }
}

/// The other way around: which of their own buttons count as these. Those that the
/// player lacks stay as they are.
pub fn behind(player: &Player, wanted: Buttons) -> Buttons {
    let all = (0..COUNT).map(|i| Buttons(1 << i));
    let own = all.filter(|b| of(player).contains(*b));
    let found = own.filter(|b| {
        let name = configured(player, *b);
        name != Buttons::default() && wanted.contains(name)
    });
    let found = found.fold(Buttons::default(), |all, b| all | b);
    if found == Buttons::default() {
        wanted
    } else {
        found
    }
}

/// Short names for people.
pub fn label(name: &str) -> String {
    let one = |name: &str| match name {
        "LStick" => "L3".to_string(),
        "RStick" => "R3".to_string(),
        "LeftSL" | "RightSL" => "SL".to_string(),
        "LeftSR" | "RightSR" => "SR".to_string(),
        "none" => "Nothing".to_string(),
        "BackClick" => "Mouse back".to_string(),
        "ForwardClick" => "Mouse forward".to_string(),
        _ => name.replace("Click", " click"),
    };
    let names: Vec<_> = name.split('+').map(one).collect();
    names.join(" + ")
}

/// Says which SL and SR, for a player who has two of each.
pub fn full_label(player: &Player, button: Buttons) -> String {
    let name = button.names()[0];
    let side = ["Left", "Right"].into_iter().find(|side| {
        let rest = name.strip_prefix(side);
        rest.is_some_and(|rest| !rest.is_empty())
    });
    match side {
        Some(side) if player.controllers.len() > 1 => format!("{side} {}", label(name)),
        _ => label(name),
    }
}

fn everything() -> Buttons {
    Buttons::ALL
        .iter()
        .fold(Buttons::default(), |all, (b, _)| all | *b)
}

#[cfg(test)]
#[path = "../tests/buttons.rs"]
mod tests;
