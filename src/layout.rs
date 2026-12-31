//! Turns Joy-Con input into what a full controller would report.
//!
//! Every gamepad can then treat Joy-Con like a Pro Controller.

use crate::controller::State;
use crate::protocol::advertisement::Model;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::Stick;

/// What each button becomes when the Joy-Con is held sideways, rail up.
const SIDEWAYS_LEFT: [(Buttons, Buttons); 11] = [
    (Buttons::LEFT, Buttons::B),
    (Buttons::DOWN, Buttons::A),
    (Buttons::UP, Buttons::Y),
    (Buttons::RIGHT, Buttons::X),
    (Buttons::LEFT_SL, Buttons::L),
    (Buttons::LEFT_SR, Buttons::R),
    (Buttons::L, Buttons::ZL),
    (Buttons::ZL, Buttons::ZR),
    (Buttons::MINUS, Buttons::PLUS),
    (Buttons::CAPTURE, Buttons::HOME),
    (Buttons::LEFT_STICK, Buttons::LEFT_STICK),
];
const SIDEWAYS_RIGHT: [(Buttons, Buttons); 12] = [
    (Buttons::A, Buttons::B),
    (Buttons::X, Buttons::A),
    (Buttons::B, Buttons::Y),
    (Buttons::Y, Buttons::X),
    (Buttons::RIGHT_SL, Buttons::L),
    (Buttons::RIGHT_SR, Buttons::R),
    (Buttons::R, Buttons::ZL),
    (Buttons::ZR, Buttons::ZR),
    (Buttons::PLUS, Buttons::PLUS),
    (Buttons::HOME, Buttons::HOME),
    (Buttons::C, Buttons::C),
    (Buttons::RIGHT_STICK, Buttons::LEFT_STICK),
];

/// A controller used on its own. Joy-Con are held sideways.
pub fn alone(model: Model, state: &State) -> State {
    let (left, right) = (state.left_stick, state.right_stick);
    match model {
        Model::ProController => *state,
        Model::JoyConLeft => State {
            buttons: rename(state.buttons, &SIDEWAYS_LEFT),
            left_stick: Stick {
                x: -left.y,
                y: left.x,
            },
            right_stick: Stick::default(),
            motion: state.motion.turned(|[x, y, z]| [z, y, -x]),
            slide: state.slide,
        },
        Model::JoyConRight => State {
            buttons: rename(state.buttons, &SIDEWAYS_RIGHT),
            left_stick: Stick {
                x: right.y,
                y: -right.x,
            },
            right_stick: Stick::default(),
            motion: state.motion.turned(|[x, y, z]| [-z, y, x]),
            slide: state.slide,
        },
    }
}

/// What a button counts as when its controller is used on its own.
pub fn name_alone(model: Model, button: Buttons) -> Buttons {
    match model {
        Model::ProController => button,
        Model::JoyConLeft => rename(button, &SIDEWAYS_LEFT),
        Model::JoyConRight => rename(button, &SIDEWAYS_RIGHT),
    }
}

/// A left and a right Joy-Con used as one controller. The movement is that of the
/// second one: like on the console, games aim with the right hand.
pub fn together(a: &State, b: &State) -> State {
    // Each one reports a centered stick for the one it lacks.
    let add = |a: Stick, b: Stick| Stick {
        x: a.x + b.x,
        y: a.y + b.y,
    };
    State {
        buttons: a.buttons | b.buttons,
        left_stick: add(a.left_stick, b.left_stick),
        right_stick: add(a.right_stick, b.right_stick),
        motion: b.motion,
        slide: b.slide.or(a.slide),
    }
}

fn rename(held: Buttons, names: &[(Buttons, Buttons)]) -> Buttons {
    names
        .iter()
        .filter(|(from, _)| held.contains(*from))
        .fold(Buttons::default(), |all, &(_, to)| all | to)
}

#[cfg(test)]
#[path = "../tests/layout.rs"]
mod tests;
