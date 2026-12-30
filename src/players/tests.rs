use std::sync::mpsc::{Receiver, channel};

use super::*;
use crate::protocol::buttons::Buttons;

#[derive(Default)]
struct FakePad(State);

impl Gamepad for FakePad {
    fn update(&mut self, state: &State) -> io::Result<()> {
        self.0 = *state;
        Ok(())
    }
}

const LEFT: Model = Model::JoyConLeft;
const RIGHT: Model = Model::JoyConRight;
const PRO: Model = Model::ProController;

fn players(grip: Grip) -> Players<FakePad> {
    Players::new(|| Ok(FakePad::default()), grip)
}

/// Connects controllers with IDs 1, 2, 3...
fn with(grip: Grip, models: &[Model]) -> (Players<FakePad>, Vec<Receiver<Order>>) {
    let mut players = players(grip);
    let inboxes = (1..)
        .zip(models)
        .map(|(id, &model)| connect(&mut players, id, model))
        .collect();
    (players, inboxes)
}

fn connect(players: &mut Players<FakePad>, id: Id, model: Model) -> Receiver<Order> {
    let (orders, inbox) = channel();
    players.connect(Device::new(id, model, orders)).unwrap();
    inbox
}

fn press(players: &mut Players<FakePad>, id: Id, buttons: Buttons) {
    players
        .moved(
            id,
            State {
                buttons,
                ..State::default()
            },
        )
        .unwrap();
}

/// The models of each player, by number.
fn seating(players: &Players<FakePad>) -> Vec<Vec<Model>> {
    let models = |s: &Seat<FakePad>| s.devices.iter().map(|d| d.model).collect();
    players
        .seats
        .iter()
        .map(|s| s.as_ref().map_or(Vec::new(), models))
        .collect()
}

fn held(players: &Players<FakePad>, player: usize) -> Buttons {
    players.seat(player).unwrap().gamepad.0.buttons
}

#[test]
fn a_left_and_a_right_joycon_join_on_their_own() {
    for order in [[LEFT, RIGHT], [RIGHT, LEFT]] {
        let (mut players, _inboxes) = with(Grip::Joined, &order);
        assert_eq!(seating(&players), [[LEFT, RIGHT]]);
        press(&mut players, 1, Buttons::UP);
        press(&mut players, 2, Buttons::A);
        assert_eq!(held(&players, 1), Buttons::UP | Buttons::A);
    }
}

#[test]
fn separate_joycons_are_held_sideways() {
    let (mut players, _inboxes) = with(Grip::Separate, &[LEFT, RIGHT]);
    assert_eq!(seating(&players), [[LEFT], [RIGHT]]);
    press(&mut players, 1, Buttons::LEFT);
    press(&mut players, 2, Buttons::X);
    assert_eq!(held(&players, 1), Buttons::B);
    assert_eq!(held(&players, 2), Buttons::A);
}

#[test]
fn only_opposite_joycons_join() {
    let (players, _inboxes) = with(Grip::Joined, &[LEFT, LEFT, PRO, RIGHT, RIGHT]);
    assert_eq!(
        seating(&players),
        [vec![LEFT, RIGHT], vec![LEFT, RIGHT], vec![PRO]]
    );
}

#[test]
fn splits_and_joins_everyone() {
    let (mut players, _inboxes) = with(Grip::Joined, &[LEFT, RIGHT]);
    press(&mut players, 1, Buttons::UP);
    players.set_grip(Grip::Separate).unwrap();
    assert_eq!(seating(&players), [[LEFT], [RIGHT]]);
    // What is held right now changes meaning too.
    assert_eq!(held(&players, 1), Buttons::Y);
    players.set_grip(Grip::Joined).unwrap();
    assert_eq!(seating(&players), [vec![LEFT, RIGHT], vec![]]);
    assert_eq!(held(&players, 1), Buttons::UP);
}

#[test]
fn joins_chosen_players() {
    let (mut players, _inboxes) = with(Grip::Separate, &[LEFT, LEFT, RIGHT, PRO]);
    assert!(players.join(1, 2).is_err());
    assert!(players.join(1, 4).is_err());
    assert!(players.join(3, 3).is_err());
    assert!(players.join(0, 9).is_err());
    assert_eq!(seating(&players).concat().len(), 4);
    players.join(3, 2).unwrap();
    assert_eq!(
        seating(&players),
        [vec![LEFT], vec![LEFT, RIGHT], vec![], vec![PRO]]
    );
    assert!(players.split(1).is_err());
    assert!(players.split(0).is_err());
    players.split(2).unwrap();
    assert_eq!(seating(&players), [[LEFT], [LEFT], [RIGHT], [PRO]]);
}

#[test]
fn half_a_pair_waits_for_the_other() {
    let (mut players, _inboxes) = with(Grip::Joined, &[LEFT, RIGHT]);
    press(&mut players, 2, Buttons::A);
    assert_eq!(players.disconnect(2).unwrap(), Some(RIGHT));
    // Nothing stays pressed, and the left one is not turned sideways.
    assert_eq!(held(&players, 1), Buttons::default());
    press(&mut players, 1, Buttons::UP);
    assert_eq!(held(&players, 1), Buttons::UP);
    let _inbox = connect(&mut players, 3, RIGHT);
    assert_eq!(seating(&players), [[LEFT, RIGHT]]);
}

#[test]
fn players_keep_their_number_until_they_leave() {
    let (mut players, inboxes) = with(Grip::Joined, &[PRO, PRO]);
    assert_eq!(inboxes[1].try_iter().last(), Some(Order::ShowPlayer(2)));
    players.disconnect(1).unwrap();
    assert_eq!(seating(&players), [vec![], vec![PRO]]);
    assert_eq!(players.disconnect(1).unwrap(), None);
    let inbox = connect(&mut players, 3, LEFT);
    assert_eq!(seating(&players), [[LEFT], [PRO]]);
    assert_eq!(inbox.try_iter().last(), Some(Order::ShowPlayer(1)));
}
