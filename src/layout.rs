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
        },
        Model::JoyConRight => State {
            buttons: rename(state.buttons, &SIDEWAYS_RIGHT),
            left_stick: Stick {
                x: right.y,
                y: -right.x,
            },
            right_stick: Stick::default(),
        },
    }
}

/// A left and a right Joy-Con used as one controller, in any order.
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
    }
}

fn rename(held: Buttons, names: &[(Buttons, Buttons)]) -> Buttons {
    names
        .iter()
        .filter(|(from, _)| held.contains(*from))
        .fold(Buttons::default(), |all, &(_, to)| all | to)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Stick = Stick { x: 0.0, y: 1.0 };
    const RIGHT: Stick = Stick { x: 1.0, y: 0.0 };

    fn left(buttons: Buttons, left_stick: Stick) -> State {
        State {
            buttons,
            left_stick,
            ..State::default()
        }
    }

    fn right(buttons: Buttons, right_stick: Stick) -> State {
        State {
            buttons,
            right_stick,
            ..State::default()
        }
    }

    #[test]
    fn the_bottom_button_stays_at_the_bottom() {
        let l = alone(Model::JoyConLeft, &left(Buttons::LEFT, Stick::default()));
        let r = alone(Model::JoyConRight, &right(Buttons::A, Stick::default()));
        assert_eq!((l.buttons, r.buttons), (Buttons::B, Buttons::B));
    }

    #[test]
    fn sideways_sticks_turn_with_the_joycon() {
        // Sideways, "up" is towards the rail: right on the left one, and
        // left on the right one.
        let l = alone(Model::JoyConLeft, &left(Buttons::default(), RIGHT));
        assert_eq!(l.left_stick, UP);
        let towards_rail = Stick { x: -1.0, y: 0.0 };
        let r = alone(Model::JoyConRight, &right(Buttons::default(), towards_rail));
        assert_eq!(r.left_stick, UP);
        let r = alone(Model::JoyConRight, &right(Buttons::default(), UP));
        assert_eq!(r.left_stick, RIGHT);
    }

    #[test]
    fn rail_buttons_become_shoulders() {
        let both = Buttons::LEFT_SL | Buttons::LEFT_SR;
        let l = alone(Model::JoyConLeft, &left(both, Stick::default()));
        assert_eq!(l.buttons, Buttons::L | Buttons::R);
    }

    #[test]
    fn a_pair_adds_up_to_a_full_controller() {
        let l = left(Buttons::UP, UP);
        let r = right(Buttons::A, RIGHT);
        let expected = State {
            buttons: Buttons::UP | Buttons::A,
            left_stick: UP,
            right_stick: RIGHT,
        };
        assert_eq!(together(&l, &r), expected);
        assert_eq!(together(&r, &l), expected);
    }

    #[test]
    fn a_pro_controller_is_left_alone() {
        let state = State {
            buttons: Buttons::A,
            left_stick: UP,
            right_stick: RIGHT,
        };
        assert_eq!(alone(Model::ProController, &state), state);
    }
}
