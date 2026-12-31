use super::*;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;

#[test]
fn a_gamepad_at_rest() {
    let report = DualShock4::input(&State::default(), 0, 0);
    assert_eq!(report[..10], [1, 128, 128, 128, 128, 8, 0, 0, 0, 0]);
    // One touch report where no finger touches.
    assert_eq!((report[33], report[35], report[39]), (1, 0x80, 0x80));
}

#[test]
fn buttons_share_a_byte_with_the_sequence() {
    let state = State {
        buttons: Buttons::B | Buttons::ZR | Buttons::HOME,
        ..State::default()
    };
    let report = DualShock4::input(&state, 0xFF, 0);
    assert_eq!(report[5..10], [0x28, 0x08, 0xFD, 0, 255]);
}

#[test]
fn motion_comes_with_its_clock() {
    let state = State {
        motion: Motion {
            gyro: [540.0, 0.0, 0.0],
            accel: [0.0, 1.0, 0.0],
            clock: 0,
        },
        ..State::default()
    };
    let report = DualShock4::input(&state, 0, 1_600_000);
    assert_eq!(report[13..25], motion(&state.motion));
    // 300 000 ticks, which wrap around.
    assert_eq!(report[10..12], (300_000u32 as u16).to_le_bytes());
}

#[test]
fn answers_what_drivers_ask_for() {
    let size = |id| DualShock4::feature(id, [0; 6]).map(|report| report.len());
    let sizes = [CALIBRATION, PAIRING, VERSION, 0x99].map(size);
    assert_eq!(sizes, [Some(37), Some(16), Some(49), None]);
}

#[test]
fn lights_do_not_stop_the_vibration() {
    let mut report = [0; 32];
    report[0] = OUTPUT;
    (report[1], report[4], report[5]) = (0x02, 0x10, 0xFF);
    assert_eq!(DualShock4::rumble(&report), None);
    report[1] = 0x03;
    let expected = Rumble {
        strong: 0xFFFF,
        weak: 0x1010,
    };
    assert_eq!(DualShock4::rumble(&report), Some(expected));
}
