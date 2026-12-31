use std::sync::mpsc::Receiver;

use super::*;
use crate::event::Order;
use crate::players::Grip;
use crate::players::tests::{
    FakePad, LEFT, PRO, RIGHT, connect, held, modes, player_shown, press, seating, shaking, with,
};
use crate::protocol::buttons::Buttons;
use crate::protocol::vibration::{Rumble, Vibration};

fn pads(players: &Players<FakePad>) -> Vec<u32> {
    players.seats.iter().flatten().map(|s| s.pad).collect()
}

/// A Pro Controller, a pair and another Pro Controller, with IDs 1, 2 and 3, and 4.
fn three() -> (Players<FakePad>, Vec<Receiver<Order>>) {
    with(Grip::Joined, &[PRO, LEFT, RIGHT, PRO])
}

#[test]
fn those_in_between_make_room() {
    let (mut players, inboxes) = three();
    let before = pads(&players);
    players.renumber(3, 1).unwrap();
    press(&mut players, 4, Buttons::X);
    assert_eq!(seating(&players), [vec![PRO], vec![PRO], vec![LEFT, RIGHT]]);
    assert_eq!(held(&players, 1), Buttons::X);
    let shown: Vec<_> = inboxes.iter().map(player_shown).collect();
    assert_eq!(shown, [Some(2), Some(3), Some(3), Some(1)]);

    players.renumber(1, 3).unwrap();
    assert_eq!(seating(&players), [vec![PRO], vec![LEFT, RIGHT], vec![PRO]]);
    assert_eq!(held(&players, 3), Buttons::X);
    // No game saw a gamepad come or go.
    assert_eq!(pads(&players), before);
}

#[test]
fn a_pair_stays_joined() {
    let (mut players, _inboxes) = three();
    players.renumber(2, 1).unwrap();
    press(&mut players, 2, Buttons::UP);
    press(&mut players, 3, Buttons::A);
    assert_eq!(held(&players, 1), Buttons::UP | Buttons::A);
    assert_eq!(held(&players, 2), Buttons::default());
}

#[test]
fn everyone_keeps_their_kind_of_gamepad() {
    let (mut players, _inboxes) = three();
    players.set_mode(Mode::Xbox360, Some(1)).unwrap();
    players.renumber(1, 2).unwrap();
    assert_eq!(modes(&players), [Mode::Ps5, Mode::Xbox360, Mode::Ps5]);
}

#[test]
fn the_vibration_goes_to_who_plays_now() {
    let (mut players, inboxes) = with(Grip::Joined, &[PRO, PRO]);
    let vibration = Vibration::from(Rumble { strong: 9, weak: 5 });
    players.vibrate(players.seats[0].as_ref().unwrap().pad, vibration);
    players.renumber(2, 1).unwrap();
    assert_eq!(shaking(&inboxes[0]), Some(Vibration::default()));
    assert_eq!(shaking(&inboxes[1]), Some(vibration));
}

#[test]
fn skips_the_places_of_those_who_left() {
    let (mut players, _inboxes) = with(Grip::Separate, &[PRO, LEFT, RIGHT]);
    players.disconnect(2).unwrap();
    assert!(players.renumber(1, 2).is_err());
    players.renumber(3, 1).unwrap();
    assert_eq!(seating(&players), [vec![RIGHT], vec![], vec![PRO]]);
    let _inbox = connect(&mut players, 9, LEFT);
    assert_eq!(seating(&players), [[RIGHT], [LEFT], [PRO]]);
}

#[test]
fn only_players_have_a_number() {
    let (mut players, _inboxes) = three();
    for (player, number) in [(0, 1), (1, 0), (4, 1), (1, 4)] {
        assert!(players.renumber(player, number).is_err());
    }
    players.renumber(2, 2).unwrap();
}
