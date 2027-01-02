use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};

use super::*;
use crate::controller::State;
use crate::mouse::{Clicks, Pointer, Pointing};
use crate::profile::Game;
use crate::protocol::buttons::Buttons;
use crate::protocol::vibration::Rumble;

#[derive(Default)]
pub struct FakePad {
    state: State,
    letters: bool,
}

impl Gamepad for FakePad {
    fn update(&mut self, state: &State) -> io::Result<()> {
        self.state = *state;
        Ok(())
    }

    fn match_letters(&mut self, on: bool) {
        self.letters = on;
    }
}

pub const LEFT: Model = Model::JoyConLeft;
pub const RIGHT: Model = Model::JoyConRight;
pub const PRO: Model = Model::ProController;

fn players(grip: Grip) -> Players<FakePad> {
    let no_mouse = || Err(refuse("nobody should need a mouse"));
    Players::new(|_| Ok(FakePad::default()), no_mouse, grip, Mode::Ps5)
}

/// Connects controllers with IDs 1, 2, 3...
pub fn with(grip: Grip, models: &[Model]) -> (Players<FakePad>, Vec<Receiver<Order>>) {
    let mut players = players(grip);
    let inboxes = (1..)
        .zip(models)
        .map(|(id, &model)| connect(&mut players, id, model))
        .collect();
    (players, inboxes)
}

pub fn connect(players: &mut Players<FakePad>, id: Id, model: Model) -> Receiver<Order> {
    let (orders, inbox) = channel();
    players
        .connect(Device::new(id, model, false, orders))
        .unwrap();
    inbox
}

pub fn press(players: &mut Players<FakePad>, id: Id, buttons: Buttons) {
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
pub fn seating(players: &Players<FakePad>) -> Vec<Vec<Model>> {
    let models = |s: &Seat<FakePad>| s.devices.iter().map(|d| d.model).collect();
    players
        .seats
        .iter()
        .map(|s| s.as_ref().map_or(Vec::new(), models))
        .collect()
}

pub fn held(players: &Players<FakePad>, player: usize) -> Buttons {
    players.seat(player).unwrap().gamepad.state.buttons
}

/// The last number its lights were told to show.
pub fn player_shown(inbox: &Receiver<Order>) -> Option<usize> {
    let number = |order| match order {
        Order::ShowPlayer(number) => Some(number),
        _ => None,
    };
    inbox.try_iter().filter_map(number).last()
}

/// The last vibration it was told to make.
pub fn shaking(inbox: &Receiver<Order>) -> Option<Vibration> {
    let vibration = |order| match order {
        Order::Vibrate(vibration) => Some(vibration),
        _ => None,
    };
    inbox.try_iter().filter_map(vibration).last()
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
    assert_eq!(player_shown(&inboxes[1]), Some(2));
    players.disconnect(1).unwrap();
    assert_eq!(seating(&players), [vec![], vec![PRO]]);
    assert_eq!(players.disconnect(1).unwrap(), None);
    let inbox = connect(&mut players, 3, LEFT);
    assert_eq!(seating(&players), [[LEFT], [PRO]]);
    assert_eq!(player_shown(&inbox), Some(1));
}

#[test]
fn each_player_can_have_another_gamepad() {
    let (mut players, inboxes) = with(Grip::Joined, &[PRO, PRO]);
    let pads = |players: &Players<FakePad>| [1, 2].map(|p| players.seat(p).unwrap().pad);
    let before = pads(&players);
    press(&mut players, 2, Buttons::A);
    players.vibrate(before[1], Rumble { strong: 9, weak: 1 }.into());
    players.set_mode(Mode::Xbox360, Some(2)).unwrap();
    let after = pads(&players);
    assert_eq!(after[0], before[0]);
    assert_ne!(after[1], before[1]);
    // The new gamepad knows what is held, and nobody makes it vibrate yet.
    assert_eq!(held(&players, 2), Buttons::A);
    assert_eq!(shaking(&inboxes[1]), Some(Vibration::default()));
    assert!(players.set_mode(Mode::Xbox360, Some(3)).is_err());

    // For everyone, including those who come later.
    players.set_mode(Mode::Xbox360, None).unwrap();
    assert_eq!(pads(&players)[1], after[1]);
    let _inbox = connect(&mut players, 3, PRO);
    assert!(
        players
            .seats
            .iter()
            .flatten()
            .all(|s| s.mode == Mode::Xbox360)
    );
}

#[test]
fn vibration_follows_the_gamepad() {
    let (mut players, inboxes) = with(Grip::Joined, &[LEFT, RIGHT]);
    let vibration = Vibration {
        left: Rumble { strong: 9, weak: 1 },
        right: Rumble { strong: 2, weak: 7 },
    };
    let pad = players.seat(1).unwrap().pad;
    players.vibrate(pad, vibration);
    assert_eq!(shaking(&inboxes[0]), Some(vibration));
    assert_eq!(shaking(&inboxes[1]), Some(vibration));
    // The right one gets a new gamepad, and nobody makes that one vibrate.
    players.split(1).unwrap();
    // The left one now stands for both sides.
    let both = Rumble { strong: 9, weak: 7 }.into();
    assert_eq!(shaking(&inboxes[0]), Some(both));
    assert_eq!(shaking(&inboxes[1]), Some(Vibration::default()));
}

#[test]
fn pairs_only_who_needs_it() {
    let (mut players, inboxes) = with(Grip::Joined, &[LEFT, RIGHT, PRO]);
    let asked = |inbox: &Receiver<Order>| inbox.try_iter().any(|o| o == Order::Pair);
    players.set_paired(1);
    players.pair(Some(1)).unwrap();
    assert_eq!([0, 1, 2].map(|i| asked(&inboxes[i])), [false, true, false]);
    players.set_paired(2);
    assert!(players.pair(Some(1)).is_err());
    players.pair(None).unwrap();
    assert!(asked(&inboxes[2]));
    players.set_paired(3);
    assert!(players.pair(None).is_err());
}

#[test]
fn tells_who_is_playing() {
    let (mut players, _inboxes) = with(Grip::Joined, &[PRO, LEFT, RIGHT]);
    players.set_power(3, Power::decode("5").unwrap());
    players.disconnect(1).unwrap();
    let status = players.status();
    assert_eq!(status.len(), 1);
    assert_eq!((status[0].number, status[0].joined), (2, true));
    let power: Vec<_> = status[0].controllers.iter().map(|c| c.power).collect();
    assert_eq!(power, [None, Power::decode("5")]);
}

fn profile(game: Option<&str>, mode: Option<Mode>) -> Profile {
    Profile {
        game: game.map(|label| Game {
            label: label.into(),
            key: None,
        }),
        mode,
        ..Profile::default()
    }
}

pub fn modes(players: &Players<FakePad>) -> Vec<Mode> {
    players.status().iter().map(|p| p.mode).collect()
}

#[test]
fn a_game_borrows_the_gamepad() {
    let (mut players, _inboxes) = with(Grip::Joined, &[PRO, PRO]);
    players.set_mode(Mode::Xbox360, Some(2)).unwrap();
    let game = profile(Some("Game"), Some(Mode::Xbox360));
    players.set_profile(game).unwrap();
    // It also applies to who arrives later.
    let _inbox = connect(&mut players, 3, PRO);
    assert_eq!(modes(&players), [Mode::Xbox360; 3]);

    players.set_profile(Profile::default()).unwrap();
    assert_eq!(modes(&players), [Mode::Ps5, Mode::Xbox360, Mode::Ps5]);
}

#[test]
fn a_player_has_the_last_word_during_a_game() {
    let (mut players, _inboxes) = with(Grip::Joined, &[PRO]);
    let mut game = profile(Some("Game"), Some(Mode::Xbox360));
    players.set_profile(game.clone()).unwrap();
    players.set_mode(Mode::Ps5, Some(1)).unwrap();
    // Other changes during the same game do not take it back.
    game.vibration = Percent::new(50).unwrap();
    players.set_profile(game).unwrap();
    assert_eq!(modes(&players), [Mode::Ps5]);
}

#[test]
fn tells_what_games_see() {
    let (mut players, _inboxes) = with(Grip::Joined, &[PRO]);
    players.set_mode(Mode::XboxOne, None).unwrap();
    press(&mut players, 1, Buttons::B | Buttons::GL);
    let seen = |players: &Players<FakePad>| {
        let status = players.status().remove(0);
        assert_eq!(status.input.buttons, Buttons::B | Buttons::GL);
        status.mode.names_of(status.output.buttons)
    };
    assert_eq!(seen(&players), ["A"]);
    assert!(!players.seat(1).unwrap().gamepad.letters);

    let profile = Profile {
        xbox_letters: true,
        buttons: toml_edit::de::from_str("GL = 'L'").unwrap(),
        ..Profile::default()
    };
    players.set_profile(profile).unwrap();
    assert!(players.seat(1).unwrap().gamepad.letters);
    assert_eq!(seen(&players), ["B", "LB"]);
}

#[test]
fn buttons_change_right_away() {
    let (mut players, _inboxes) = with(Grip::Joined, &[PRO]);
    press(&mut players, 1, Buttons::GL);
    assert_eq!(held(&players, 1), Buttons::GL);
    let buttons = toml_edit::de::from_str("GL = 'A'").unwrap();
    players
        .set_profile(Profile {
            buttons,
            ..Profile::default()
        })
        .unwrap();
    assert_eq!(held(&players, 1), Buttons::A);
}

#[test]
fn the_vibration_level_applies_to_what_is_already_shaking() {
    let (mut players, inboxes) = with(Grip::Joined, &[PRO]);
    let pad = players.seat(1).unwrap().pad;
    let full = Rumble {
        strong: 1000,
        weak: 500,
    };
    players.vibrate(pad, full.into());
    assert_eq!(shaking(&inboxes[0]), Some(full.into()));
    for (level, strong, weak) in [(50, 500, 250), (0, 0, 0), (100, 1000, 500)] {
        players.set_vibration(Percent::new(level).unwrap()).unwrap();
        assert_eq!(shaking(&inboxes[0]), Some(Rumble { strong, weak }.into()));
    }
}

/// Remembers what the mouse did last.
#[derive(Clone, Default)]
struct FakeMouse(Rc<Cell<Option<Pointing>>>);

impl Pointer for FakeMouse {
    fn update(&mut self, pointing: &Pointing) -> io::Result<()> {
        self.0.set(Some(*pointing));
        Ok(())
    }
}

/// Players who share a mouse, to look at.
fn with_mouse(grip: Grip) -> (Players<FakePad>, FakeMouse) {
    let mouse = FakeMouse::default();
    let copy = mouse.clone();
    let new_mouse = move || Ok(Box::new(copy.clone()) as Mouse);
    let create = |_| Ok(FakePad::default());
    (Players::new(create, new_mouse, grip, Mode::Ps5), mouse)
}

#[test]
fn half_of_a_pair_can_be_a_mouse() {
    let (mut players, mouse) = with_mouse(Grip::Joined);
    let _left = connect(&mut players, 1, LEFT);
    let _right = connect(&mut players, 2, RIGHT);
    press(&mut players, 1, Buttons::L);
    assert_eq!(mouse.0.get(), None);
    let mut state = State {
        buttons: Buttons::R | Buttons::A,
        slide: Some((0, 0)),
        ..State::default()
    };
    state.motion.accel = [1.0, 0.0, 0.0];
    for _ in 0..50 {
        state.motion.clock += 8;
        players.moved(2, state).unwrap();
    }
    assert_eq!(mouse.0.get().unwrap().clicks, Clicks::LEFT);
    // The rest of the pair is still a gamepad.
    assert_eq!(held(&players, 1), Buttons::L | Buttons::A);
    // What the other half does must not repeat the last movement.
    state.slide = Some((9, 0));
    players.moved(2, state).unwrap();
    assert!(mouse.0.get().unwrap().x > 0.0);
    press(&mut players, 1, Buttons::ZL);
    let pointing = mouse.0.get().unwrap();
    assert_eq!((pointing.x, pointing.clicks), (0.0, Clicks::LEFT));
}

#[test]
fn any_button_can_click() {
    let (mut players, mouse) = with_mouse(Grip::Joined);
    let _pro = connect(&mut players, 1, PRO);
    let buttons = toml_edit::de::from_str("GL = 'LeftClick'").unwrap();
    let profile = Profile {
        buttons,
        ..Profile::default()
    };
    players.set_profile(profile).unwrap();
    // It exists before the first click, so that the desktop does not miss it.
    assert_eq!(mouse.0.get(), Some(Pointing::default()));
    press(&mut players, 1, Buttons::GL);
    assert_eq!(mouse.0.get().unwrap().clicks, Clicks::LEFT);
    // Lets go if the button means something else now.
    players.set_profile(Profile::default()).unwrap();
    assert_eq!(mouse.0.get(), Some(Pointing::default()));
}

#[test]
fn tells_what_a_player_holds_by_the_names_on_the_controllers() {
    let (mut players, _inboxes) = with(Grip::Joined, &[LEFT, RIGHT]);
    press(&mut players, 1, Buttons::LEFT);
    press(&mut players, 2, Buttons::A);
    let input = players.status()[0].input;
    assert_eq!(input.buttons, Buttons::LEFT | Buttons::A);
    // Sideways, games get another button.
    let (mut players, _inboxes) = with(Grip::Separate, &[LEFT]);
    press(&mut players, 1, Buttons::LEFT);
    assert_eq!(held(&players, 1), Buttons::B);
    assert_eq!(players.status()[0].input.buttons, Buttons::LEFT);
}

#[test]
fn finds_and_lets_go_of_the_controllers_of_a_player() {
    let (mut players, inboxes) = with(Grip::Joined, &[LEFT, RIGHT, PRO]);
    let shaken = |inbox: &Receiver<Order>| inbox.try_iter().any(|o| matches!(o, Order::Shake(_)));
    players.find(1, Percent::FULL).unwrap();
    let all: Vec<bool> = inboxes.iter().map(shaken).collect();
    assert_eq!(all, [true, true, false]);
    players.dismiss(1).unwrap();
    // Hanging up is what disconnects them.
    let gone = |inbox: &Receiver<Order>| inbox.try_iter().count() == 0 && inbox.recv().is_err();
    assert!(gone(&inboxes[0]) && gone(&inboxes[1]));
    assert_eq!(seating(&players), [vec![], vec![PRO]]);
    assert!(players.disconnect(1).unwrap().is_none());
    assert!(players.find(1, Percent::FULL).is_err());
    assert!(players.dismiss(7).is_err());
}

#[test]
fn plays_on_without_a_mouse() {
    let no_mouse = || Err(refuse("no access"));
    let create = |_| Ok(FakePad::default());
    let mut players = Players::new(create, no_mouse, Grip::Joined, Mode::Ps5);
    let _pro = connect(&mut players, 1, PRO);
    assert_eq!(players.mouse_problem(), None);
    let profile = Profile {
        buttons: toml_edit::de::from_str("GL = 'LeftClick'").unwrap(),
        ..Profile::default()
    };
    players.set_profile(profile).unwrap();
    press(&mut players, 1, Buttons::GL | Buttons::A);
    assert_eq!(held(&players, 1), Buttons::A);
    assert_eq!(players.mouse_problem(), Some("no access"));
}
