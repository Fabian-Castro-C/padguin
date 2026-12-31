use super::*;
use crate::protocol::motion::Motion;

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
fn movement_turns_with_the_joycon() {
    // Tilting the far edge up is a turn around the axis that points right.
    // Sideways, that is the long axis of the Joy-Con, in opposite directions.
    let turning = |gyro| State {
        motion: Motion {
            gyro,
            ..Motion::default()
        },
        ..State::default()
    };
    let l = alone(Model::JoyConLeft, &turning([0.0, 0.0, 9.0]));
    let r = alone(Model::JoyConRight, &turning([0.0, 0.0, -9.0]));
    assert_eq!((l.motion.gyro[0], r.motion.gyro[0]), (9.0, 9.0));
}

#[test]
fn a_pair_moves_like_its_right_half() {
    let at = |clock| State {
        motion: Motion {
            clock,
            ..Motion::default()
        },
        ..State::default()
    };
    assert_eq!(together(&at(1), &at(2)).motion.clock, 2);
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
        ..State::default()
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
        ..State::default()
    };
    assert_eq!(alone(Model::ProController, &state), state);
}
