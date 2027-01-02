use super::*;
use crate::named::Named;

const FACE: [Buttons; 4] = [Buttons::A, Buttons::B, Buttons::X, Buttons::Y];

/// What games call each of these.
fn names(mode: Mode, xbox_letters: bool) -> Vec<&'static str> {
    let names = FACE.map(|button| mode.names_of(mode.pressed(button, xbox_letters)));
    names.concat()
}

#[test]
fn each_gamepad_has_its_own_names() {
    assert_eq!(names(Mode::XboxOne, false), ["B", "A", "Y", "X"]);
    let places = ["Circle", "Cross", "Triangle", "Square"];
    assert_eq!(names(Mode::Ps5, false), places);
    assert_eq!(names(Mode::Switch, false), ["A", "B", "X", "Y"]);
    let start = |mode: Mode| mode.names_of(Buttons::PLUS);
    assert_eq!(start(Mode::Xbox360), ["Start"]);
    assert_eq!(start(Mode::XboxOne), ["Menu"]);
}

#[test]
fn only_xbox_ones_can_go_by_letter() {
    assert_eq!(names(Mode::Xbox360, true), ["A", "B", "X", "Y"]);
    for mode in [Mode::Ps5, Mode::Ps4, Mode::Switch, Mode::Switch2] {
        assert_eq!(names(mode, true), names(mode, false));
    }
}

#[test]
fn what_a_gamepad_lacks_does_nothing() {
    let back = Buttons::GL | Buttons::GR;
    assert_eq!(Mode::Ps5.pressed(back, false), Buttons::default());
    assert_eq!(Mode::Switch2.pressed(back, false), back);
    let both = Buttons::C | Buttons::UP;
    assert_eq!(Mode::Ps4.pressed(both, false), Buttons::UP);
    assert_eq!(Mode::Ps5.names_of(both), ["Up", "Mute"]);
}

#[test]
fn no_name_is_repeated() {
    for (mode, id) in Mode::VALUES {
        let everything = Buttons(u32::MAX);
        let mut names = mode.names_of(mode.pressed(everything, false));
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "{id}");
    }
}
