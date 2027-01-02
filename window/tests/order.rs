use super::*;
use padguin::gamepad::Mode;
use padguin::status::Input;

#[test]
fn those_in_between_make_room() {
    let moved = |from, to| {
        let mut items = ['a', 'b', 'c', 'd'];
        reorder(&mut items, from, to);
        items.iter().collect::<String>()
    };
    assert_eq!(moved(0, 2), "bcad");
    assert_eq!(moved(3, 1), "adbc");
    assert_eq!(moved(2, 2), "abcd");
}

#[test]
fn numbers_stay_in_order() {
    let player = |(number, mode)| Player {
        number,
        mode,
        joined: false,
        controllers: Vec::new(),
        input: Input::default(),
        output: Input::default(),
    };
    // Player 2 left a while ago.
    let mut players = [(1, Mode::Ps5), (3, Mode::Xbox360), (4, Mode::Ps4)].map(player);
    renumber(&mut players, 2, 0);
    let list = players.map(|p| (p.number, p.mode));
    assert_eq!(list, [(1, Mode::Ps4), (3, Mode::Ps5), (4, Mode::Xbox360)]);
}
