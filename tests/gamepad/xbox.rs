use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use evdev::{Device, FFEffectData, FFEffectKind, FFReplay, FFTrigger};

use super::*;
use crate::gamepad::Mode;
use crate::protocol::calibration::Stick;

fn pressing(buttons: &[Buttons]) -> State {
    let buttons = Buttons(buttons.iter().fold(0, |all, b| all | b.0));
    State {
        buttons,
        ..State::default()
    }
}

fn value(state: &State, kind: EventType, code: u16) -> i32 {
    let events = translate(state, 255);
    events
        .iter()
        .find(|e| e.0 == kind && e.1 == code)
        .unwrap()
        .2
}

fn key(state: &State, key: KeyCode) -> i32 {
    value(state, EventType::KEY, key.0)
}

fn axis(state: &State, axis: AbsoluteAxisCode) -> i32 {
    value(state, EventType::ABSOLUTE, axis.0)
}

#[test]
fn face_buttons_go_by_position() {
    let bottom = pressing(&[Buttons::B]);
    assert_eq!(key(&bottom, KeyCode::BTN_SOUTH), 1);
    assert_eq!(key(&bottom, KeyCode::BTN_EAST), 0);
    assert_eq!(key(&pressing(&[Buttons::A]), KeyCode::BTN_EAST), 1);
}

#[test]
fn face_buttons_can_go_by_letter() {
    let letters = [Buttons::A, Buttons::B, Buttons::X, Buttons::Y];
    let keys = [
        KeyCode::BTN_SOUTH,
        KeyCode::BTN_EAST,
        KeyCode::BTN_NORTH,
        KeyCode::BTN_WEST,
    ];
    for (letter, name) in letters.into_iter().zip(keys) {
        let state = pressing(&[by_letter(letter)]);
        assert_eq!(key(&state, name), 1, "{letter:?}");
        assert_eq!(by_letter(by_letter(letter)), letter);
    }
    // The rest stay where they are.
    let more = Buttons::L | Buttons::UP | Buttons::HOME;
    assert_eq!(by_letter(more | Buttons::A), more | Buttons::B);
}

#[test]
fn says_which_buttons_reach_games() {
    let idle = translate(&State::default(), 255);
    for &(button, name) in Buttons::ALL {
        let reaches = translate(&pressing(&[button]), 255) != idle;
        for mode in [Mode::Xbox360, Mode::XboxOne] {
            let is_seen = mode.pressed(button, false) != Buttons::default();
            assert_eq!(is_seen, reaches, "{name}");
        }
    }
}

#[test]
fn triggers_are_all_or_nothing() {
    let state = pressing(&[Buttons::ZL]);
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_Z), 255);
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_RZ), 0);
}

#[test]
fn opposite_directions_cancel_out() {
    let up_left = pressing(&[Buttons::UP, Buttons::LEFT]);
    assert_eq!(axis(&up_left, AbsoluteAxisCode::ABS_HAT0X), -1);
    assert_eq!(axis(&up_left, AbsoluteAxisCode::ABS_HAT0Y), -1);
    let both = pressing(&[Buttons::LEFT, Buttons::RIGHT]);
    assert_eq!(axis(&both, AbsoluteAxisCode::ABS_HAT0X), 0);
}

#[test]
fn sticks_use_the_full_range_and_up_is_negative() {
    let state = State {
        left_stick: Stick { x: 1.0, y: 1.0 },
        right_stick: Stick { x: -1.0, y: -0.5 },
        ..State::default()
    };
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_X), 32767);
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_Y), -32767);
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_RX), -32767);
    assert_eq!(axis(&state, AbsoluteAxisCode::ABS_RY), 16384);
}

/// Opens a virtual gamepad like a game would.
fn open(pad: &XboxPad) -> Device {
    let mut nodes = pad
        .feedback
        .device()
        .enumerate_dev_nodes_blocking()
        .unwrap();
    let node = nodes.next().unwrap().unwrap();
    // udev needs a moment to grant access to the new node.
    (0..50)
        .find_map(|_| {
            Device::open(&node)
                .inspect_err(|_| sleep(Duration::from_millis(20)))
                .ok()
        })
        .expect("the gamepad node never became readable")
}

#[test]
#[ignore = "needs access to /dev/uinput"]
fn a_game_sees_the_events() {
    let mut pad = XboxPad::new(&XBOX_360, |_| {}).unwrap();
    let mut game = open(&pad);
    pad.update(&pressing(&[Buttons::B, Buttons::ZR])).unwrap();
    let seen: Vec<(EventType, u16, i32)> = game
        .fetch_events()
        .unwrap()
        .filter(|e| e.event_type() != EventType::SYNCHRONIZATION)
        .map(|e| (e.event_type(), e.code(), e.value()))
        .collect();
    let expected = [
        (EventType::KEY, KeyCode::BTN_SOUTH.0, 1),
        (EventType::ABSOLUTE, AbsoluteAxisCode::ABS_RZ.0, 255),
    ];
    assert_eq!(seen, expected);
}

#[test]
#[ignore = "needs access to /dev/uinput"]
fn a_game_can_make_it_rumble() {
    let (sender, rumbles) = channel();
    let pad = XboxPad::new(&XBOX_360, move |rumble| {
        sender.send(rumble).unwrap_or_default()
    })
    .unwrap();
    let mut game = open(&pad);
    let effect = |strong, weak, length| FFEffectData {
        direction: 0,
        trigger: FFTrigger::default(),
        replay: FFReplay { length, delay: 0 },
        kind: FFEffectKind::Rumble {
            strong_magnitude: strong,
            weak_magnitude: weak,
        },
    };
    let next = || rumbles.recv_timeout(Duration::from_secs(1)).unwrap();
    let silence = Rumble::default();

    // It stops when its time is up, even if the game forgets about it.
    let mut short = game.upload_ff_effect(effect(1000, 500, 100)).unwrap();
    let started = Instant::now();
    short.play(1).unwrap();
    assert_eq!(
        next(),
        Rumble {
            strong: 1000,
            weak: 500
        }
    );
    assert_eq!(next(), silence);
    let lasted = started.elapsed().as_millis();
    assert!((95..150).contains(&lasted), "lasted {lasted} ms");

    // It also stops when the game quits.
    let mut endless = game.upload_ff_effect(effect(7, 0, 0)).unwrap();
    endless.play(1).unwrap();
    assert_eq!(next(), Rumble { strong: 7, weak: 0 });
    drop((short, endless, game));
    assert_eq!(next(), silence);

    // Dropping the gamepad ends the thread, which hangs up.
    drop(pad);
    let end = rumbles.recv_timeout(Duration::from_secs(1));
    assert_eq!(end, Err(RecvTimeoutError::Disconnected));
}
