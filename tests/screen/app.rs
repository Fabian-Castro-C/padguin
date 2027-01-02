use super::*;
use crate::gamepad::Mode;
use crate::percent::Percent;
use crate::status::Controller;

const LEFT: Model = Model::JoyConLeft;
const RIGHT: Model = Model::JoyConRight;
const PRO: Model = Model::ProController;

fn player(number: usize, models: &[Model]) -> Player {
    let controller = |&model| Controller {
        model,
        paired: false,
        power: None,
        hz: None,
    };
    Player {
        number,
        mode: Mode::Ps5,
        joined: models.len() > 1,
        controllers: models.iter().map(controller).collect(),
        input: crate::status::Input::default(),
        output: crate::status::Input::default(),
    }
}

/// Seats these controllers as players 1, 2, 3...
fn app(players: &[&[Model]]) -> App {
    let mut app = App::new(false);
    show(&mut app, (1..).zip(players).map(|(n, m)| player(n, m)));
    app
}

fn show(app: &mut App, players: impl Iterator<Item = Player>) {
    app.refresh(Ok(Status {
        players: players.collect(),
        ..Status::default()
    }));
}

fn key(app: &mut App, key: char) -> Option<Action> {
    app.press(KeyCode::Char(key))
}

fn ask(request: Request) -> Option<Action> {
    Some(Action::Ask(request))
}

#[test]
fn arrows_choose_a_player() {
    let mut app = app(&[&[PRO], &[LEFT, RIGHT]]);
    app.press(KeyCode::Up);
    assert_eq!(app.selected, 1);
    app.press(KeyCode::Down);
    app.press(KeyCode::Down);
    assert_eq!(app.selected, 2);
    assert_eq!(key(&mut app, 's'), ask(Request::Split(Some(2))));
    assert_eq!(
        key(&mut app, 'm'),
        ask(Request::Mode(Mode::Ps5Haptics, Some(2)))
    );
    assert_eq!(
        key(&mut app, 'M'),
        ask(Request::Mode(Mode::Ps5Haptics, None))
    );
}

#[test]
fn the_choice_survives_when_others_leave() {
    let mut app = app(&[&[PRO], &[PRO], &[PRO]]);
    app.selected = 3;
    show(&mut app, [player(1, &[PRO]), player(3, &[PRO])].into_iter());
    assert_eq!(app.selected, 3);
    show(&mut app, [player(1, &[PRO])].into_iter());
    assert_eq!(app.selected, 1);
}

#[test]
fn joins_the_only_pair_at_once() {
    let mut app = app(&[&[LEFT], &[PRO], &[RIGHT]]);
    assert_eq!(key(&mut app, 'j'), ask(Request::Join(Some((1, 3)))));
    app.selected = 2;
    assert_eq!(key(&mut app, 'j'), None);
    assert!(matches!(app.message, Some(Message::Info(_))));
}

#[test]
fn asks_which_one_to_join_if_there_are_more() {
    let mut app = app(&[&[LEFT], &[RIGHT], &[RIGHT]]);
    assert_eq!(key(&mut app, 'j'), None);
    assert_eq!(app.joining, Some(1));
    app.selected = 3;
    assert_eq!(key(&mut app, 'j'), ask(Request::Join(Some((1, 3)))));
    assert_eq!(app.joining, None);

    // Esc only leaves the choice, and so does the Joy-Con if it goes away.
    app.selected = 1;
    key(&mut app, 'j');
    assert_eq!(app.press(KeyCode::Esc), None);
    assert_eq!(app.joining, None);
    key(&mut app, 'j');
    show(&mut app, [player(2, &[RIGHT])].into_iter());
    assert_eq!(app.joining, None);
}

#[test]
fn asks_before_doing_harm() {
    let mut app = app(&[&[PRO]]);
    assert_eq!(key(&mut app, 'x'), None);
    assert_eq!(key(&mut app, 'n'), None);
    key(&mut app, 'x');
    assert_eq!(key(&mut app, 'y'), Some(Action::Stop));
    assert_eq!(key(&mut app, 'p'), None);
    assert_eq!(key(&mut app, 'y'), ask(Request::Pair(Some(1))));
}

#[test]
fn keys_do_nothing_without_players() {
    let mut app = app(&[]);
    for c in ['m', 'M', 's', 'j', 'p', 'f', 'd'] {
        assert_eq!(key(&mut app, c), None);
    }
    // These are also for whoever comes later.
    assert_eq!(key(&mut app, 'S'), ask(Request::Split(None)));
    assert_eq!(key(&mut app, 'J'), ask(Request::Join(None)));
    assert_eq!(key(&mut app, 'a'), Some(Action::SetAutostart(true)));
    assert_eq!(key(&mut app, 'q'), Some(Action::Quit));
}

#[test]
fn says_why_there_is_no_status() {
    let mut app = app(&[&[PRO]]);
    app.refresh(Err(io::Error::other("Padguin is not running")));
    assert!(app.status.players.is_empty());
    assert_eq!(app.status.problems, ["Padguin is not running"]);
}

#[test]
fn sideways_arrows_change_the_vibration() {
    let percent = |n| Percent::new(n).unwrap();
    let mut app = app(&[]);
    // Works with nobody connected, and never goes past the ends.
    for (now, arrow, next) in [
        (100, KeyCode::Left, 90),
        (85, KeyCode::Left, 80),
        (85, KeyCode::Right, 90),
        (0, KeyCode::Left, 0),
        (100, KeyCode::Right, 100),
    ] {
        app.status.vibration = percent(now);
        let expected = ask(Request::Vibration(percent(next)));
        assert_eq!(app.press(arrow), expected);
    }
}

#[test]
fn the_selection_goes_along_when_players_change_places() {
    let mut app = app(&[&[PRO], &[LEFT, RIGHT]]);
    assert_eq!(key(&mut app, '<'), None);
    assert_eq!(key(&mut app, '>'), ask(Request::Move(1, 2)));
    assert_eq!(app.selected, 2);
    assert_eq!(key(&mut app, '>'), None);
    assert_eq!(key(&mut app, '<'), ask(Request::Move(2, 1)));
    assert_eq!(app.selected, 1);
}

#[test]
fn e_opens_and_closes_the_port_for_emulators() {
    let mut app = app(&[]);
    for (now, wanted) in [
        (Emulators::Off, true),
        (Emulators::Ready(26760), false),
        (Emulators::Blocked(26760), false),
    ] {
        app.status.emulators = now;
        assert_eq!(key(&mut app, 'e'), ask(Request::Cemuhook(wanted)));
    }
}

#[test]
fn finds_and_disconnects_a_player() {
    let mut app = app(&[&[PRO], &[LEFT, RIGHT]]);
    app.selected = 2;
    let find = Request::Find(2, Percent::FULL);
    assert_eq!(key(&mut app, 'f'), ask(find));
    assert_eq!(key(&mut app, 'd'), ask(Request::Disconnect(2)));
}

#[test]
fn settings_have_keys_of_their_own() {
    let mut app = app(&[&[PRO]]);
    key(&mut app, 'c');
    assert_eq!(key(&mut app, 'x'), None);
    assert!(app.message.is_none());
    assert_eq!(app.press(KeyCode::Esc), None);
    assert!(app.settings.is_none());
    assert_eq!(app.press(KeyCode::Esc), Some(Action::Quit));
}
