use super::*;
use crate::protocol::calibration::Stick;
use crate::protocol::motion::Motion;

fn sent(state: &State) -> [u8; 80] {
    let moment = Moment {
        state: Some(state),
        micros: 0x0102_0304_0506,
    };
    data(1, 9, &moment)
}

fn holding(buttons: Buttons) -> [u8; 80] {
    sent(&State {
        buttons,
        ..State::default()
    })
}

pub fn floats(contents: &[u8]) -> Vec<f32> {
    let (floats, _) = contents[56..80].as_chunks();
    floats.iter().map(|&f| f32::from_le_bytes(f)).collect()
}

#[test]
fn says_who_is_in_a_slot() {
    let taken = [2, 2, 2, 2, 0x02, 0x53, 0x57, 0x32, 0xFF, 3, 0, 0];
    assert_eq!(slot(2, true), taken);
    // Dolphin would think that an empty slot without its number is the first one.
    assert_eq!(slot(2, false), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn starts_with_the_player() {
    let contents = sent(&State::default());
    assert_eq!(contents[..11], slot(1, true)[..11]);
    assert_eq!(contents[11], 1);
    assert_eq!(contents[12..16], [9, 0, 0, 0]);
    assert_eq!(contents[16..20], [0; 4]);
    assert_eq!(contents[20..24], [128; 4]);
    assert_eq!(contents[24..48], [0; 24]);
    assert_eq!(contents[48..56], [6, 5, 4, 3, 2, 1, 0, 0]);
}

#[test]
fn every_button_has_its_place() {
    // The byte and bit that say it is held, and the byte that says how hard.
    for (button, byte, bit, analog) in [
        (Buttons::LEFT, 16, 0x80, Some(24)),
        (Buttons::DOWN, 16, 0x40, Some(25)),
        (Buttons::RIGHT, 16, 0x20, Some(26)),
        (Buttons::UP, 16, 0x10, Some(27)),
        (Buttons::PLUS, 16, 0x08, None),
        (Buttons::RIGHT_STICK, 16, 0x04, None),
        (Buttons::LEFT_STICK, 16, 0x02, None),
        (Buttons::MINUS, 16, 0x01, None),
        (Buttons::Y, 17, 0x80, Some(28)),
        (Buttons::B, 17, 0x40, Some(29)),
        (Buttons::A, 17, 0x20, Some(30)),
        (Buttons::X, 17, 0x10, Some(31)),
        (Buttons::R, 17, 0x08, Some(32)),
        (Buttons::L, 17, 0x04, Some(33)),
        (Buttons::ZR, 17, 0x02, Some(34)),
        (Buttons::ZL, 17, 0x01, Some(35)),
        (Buttons::HOME, 18, 1, None),
        (Buttons::CAPTURE, 19, 1, None),
    ] {
        let mut expected = sent(&State::default());
        expected[byte] = bit;
        if let Some(analog) = analog {
            expected[analog] = 0xFF;
        }
        assert_eq!(holding(button), expected, "{:?}", button.names());
    }
}

#[test]
fn right_and_up_are_positive() {
    let contents = sent(&State {
        left_stick: Stick { x: 1.0, y: -1.0 },
        right_stick: Stick { x: -0.5, y: 1.2 },
        ..State::default()
    });
    assert_eq!(contents[20..24], [255, 0, 64, 255]);
}

#[test]
fn motion_goes_the_way_emulators_expect() {
    let motion = |accel, gyro| {
        let motion = Motion {
            accel,
            gyro,
            clock: 0,
        };
        floats(&sent(&State {
            motion,
            ..State::default()
        }))
    };
    // Flat on a table. Dolphin reads "up" from a negative Y.
    let flat = motion([0.0, 1.0, 0.0], [0.0; 3]);
    assert_eq!(flat, [0.0, -1.0, 0.0, 0.0, 0.0, 0.0]);
    // On its left side: what was its right is up, which Dolphin reads from a
    // negative X. And standing with the player's side up, from a negative Z.
    assert_eq!(motion([1.0, 0.0, 0.0], [0.0; 3])[0], -1.0);
    assert_eq!(motion([0.0, 0.0, 1.0], [0.0; 3])[2], -1.0);
    // Raising the far side is positive, but turning or rolling left is negative.
    let turning = motion([0.0; 3], [10.0, 20.0, 30.0]);
    assert_eq!(turning[3..], [10.0, -20.0, -30.0]);
}

#[test]
fn whoever_leaves_lets_go_of_everything() {
    let gone = Moment {
        state: None,
        micros: 5,
    };
    let contents = data(3, 1, &gone);
    assert_eq!(contents[..12], slot(3, false));
    assert_eq!(contents[16..20], [0; 4]);
    assert_eq!(contents[20..24], [128; 4]);
    assert_eq!(floats(&contents), [0.0; 6]);
}
