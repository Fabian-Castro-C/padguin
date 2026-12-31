use super::*;
use crate::protocol::motion::Motion;

fn holding(buttons: Buttons) -> State {
    State {
        buttons,
        ..State::default()
    }
}

#[test]
fn a_gamepad_at_rest() {
    let report = DualSense::input(&State::default(), 9, 0);
    assert_eq!(report[..9], [1, 128, 128, 128, 128, 0, 0, 9, 8]);
    assert_eq!((report[33], report[37]), (TOUCH_NONE, TOUCH_NONE));
}

#[test]
fn face_buttons_go_by_position() {
    assert_eq!(DualSense::input(&holding(Buttons::B), 0, 0)[8], 0x28);
    assert_eq!(DualSense::input(&holding(Buttons::A), 0, 0)[8], 0x48);
    assert_eq!(
        DualSense::input(&holding(Buttons::HOME | Buttons::ZR), 0, 0)[6..11],
        [255, 0, 8, 8, 1]
    );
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
    let report = DualSense::input(&state, 0, 2000);
    assert_eq!(report[16..28], motion(&state.motion));
    assert_eq!(report[28..32], 6000u32.to_le_bytes());
}

#[test]
fn reads_both_kinds_of_vibration() {
    let mut report = [0; 48];
    report[0] = OUTPUT;
    (report[3], report[4]) = (0x10, 0xFF);
    assert_eq!(DualSense::rumble(&report), Some(Rumble::default()));
    let expected = Some(Rumble {
        strong: 0xFFFF,
        weak: 0x1010,
    });
    report[1] = 0x01;
    assert_eq!(DualSense::rumble(&report), expected);
    (report[1], report[39]) = (0, 0x04);
    assert_eq!(DualSense::rumble(&report), expected);
    assert_eq!(DualSense::rumble(&[0x31; 48]), None);
    assert_eq!(DualSense::rumble(&report[..20]), None);
}
