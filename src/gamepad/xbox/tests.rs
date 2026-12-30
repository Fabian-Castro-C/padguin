use std::thread::sleep;
use std::time::Duration;

use evdev::Device;

use super::*;
use crate::protocol::calibration::Stick;

fn pressing(buttons: &[Buttons]) -> State {
    let buttons = Buttons(buttons.iter().fold(0, |all, b| all | b.0));
    State {
        buttons,
        ..State::default()
    }
}

fn value(state: &State, kind: EventType, code: u16) -> i32 {
    let events = translate(state);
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

/// Creates a real virtual gamepad and reads it back like a game would.
#[test]
#[ignore = "needs access to /dev/uinput"]
fn a_reader_sees_the_events() {
    let mut pad = XboxPad::new().unwrap();
    let node = pad
        .device
        .enumerate_dev_nodes_blocking()
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    // udev needs a moment to grant access to the new node.
    let mut reader = (0..50)
        .find_map(|_| {
            Device::open(&node)
                .inspect_err(|_| sleep(Duration::from_millis(20)))
                .ok()
        })
        .expect("the gamepad node never became readable");

    pad.update(&pressing(&[Buttons::B, Buttons::ZR])).unwrap();
    let seen: Vec<(EventType, u16, i32)> = reader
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
