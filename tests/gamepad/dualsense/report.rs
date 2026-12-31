use super::*;
use crate::protocol::calibration::Stick;

fn holding(buttons: Buttons) -> State {
    State {
        buttons,
        ..State::default()
    }
}

#[test]
fn a_gamepad_at_rest() {
    let report = input(&State::default(), 9, 0);
    assert_eq!(
        report[..9],
        [1, 128, 128, 128, 128, 0, 0, 9, DPAD_CENTERED as u8]
    );
    assert_eq!((report[33], report[37]), (TOUCH_NONE, TOUCH_NONE));
}

#[test]
fn face_buttons_go_by_position() {
    assert_eq!(input(&holding(Buttons::B), 0, 0)[8], 0x28);
    assert_eq!(input(&holding(Buttons::A), 0, 0)[8], 0x48);
    assert_eq!(
        input(&holding(Buttons::HOME | Buttons::ZR), 0, 0)[6..11],
        [255, 0, 8, 8, 1]
    );
}

#[test]
fn the_dpad_goes_clockwise() {
    let dpad = |buttons| input(&holding(buttons), 0, 0)[8];
    assert_eq!(dpad(Buttons::UP), 0);
    assert_eq!(dpad(Buttons::UP | Buttons::RIGHT), 1);
    assert_eq!(dpad(Buttons::DOWN), 4);
    assert_eq!(dpad(Buttons::LEFT), 6);
    assert_eq!(dpad(Buttons::LEFT | Buttons::RIGHT), 8);
}

#[test]
fn sticks_reach_both_ends() {
    let state = State {
        left_stick: Stick { x: 1.0, y: 1.0 },
        right_stick: Stick { x: -1.0, y: -1.0 },
        ..State::default()
    };
    assert_eq!(input(&state, 0, 0)[1..5], [255, 0, 0, 255]);
}

#[test]
fn motion_matches_the_calibration() {
    let state = State {
        motion: Motion {
            gyro: [540.0, 0.0, -9999.0],
            accel: [0.0, 1.0, 0.0],
            clock: 0,
        },
        ..State::default()
    };
    let report = input(&state, 0, 6000);
    let word = |at: usize| i16::from_le_bytes([report[at], report[at + 1]]);
    assert_eq!(
        [word(16), word(18), word(20)],
        [GYRO_AT_TEST_SPEED, 0, i16::MIN]
    );
    assert_eq!([word(22), word(24), word(26)], [0, ACCEL_PER_G, 0]);
    assert_eq!(report[28..32], 6000u32.to_le_bytes());
}

#[test]
fn reads_both_kinds_of_vibration() {
    let mut report = [0; 48];
    report[0] = OUTPUT;
    (report[3], report[4]) = (0x10, 0xFF);
    assert_eq!(rumble(&report), Some(Rumble::default()));
    let expected = Some(Rumble {
        strong: 0xFFFF,
        weak: 0x1010,
    });
    report[1] = 0x01;
    assert_eq!(rumble(&report), expected);
    (report[1], report[39]) = (0, 0x04);
    assert_eq!(rumble(&report), expected);
    assert_eq!(rumble(&[0x31; 48]), None);
    assert_eq!(rumble(&report[..20]), None);
}
