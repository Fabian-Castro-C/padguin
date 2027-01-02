use super::*;
use crate::gamepad::Mode;
use crate::protocol::calibration::Stick;
use crate::protocol::motion::Motion;
use crate::protocol::report::InputReport;

fn held(buttons: Buttons) -> [u8; 3] {
    let state = State {
        buttons,
        ..State::default()
    };
    let report = pro(0, &state, None);
    [report[3], report[4], report[5]]
}

#[test]
fn buttons_keep_their_letters() {
    assert_eq!(held(Buttons::A | Buttons::X), [0x0A, 0, 0]);
    assert_eq!(held(Buttons::ZL | Buttons::UP), [0, 0x28, 0]);
    assert_eq!(held(Buttons::GL | Buttons::GR | Buttons::C), [0, 0, 0x1C]);
}

#[test]
fn says_which_buttons_reach_games() {
    for &(button, name) in Buttons::ALL {
        let is_seen = Mode::Switch2.pressed(button, false) != Buttons::default();
        assert_eq!(is_seen, held(button) != [0; 3], "{name}");
    }
}

#[test]
fn everything_has_its_place() {
    let state = State {
        left_stick: Stick { x: 1.0, y: 0.0 },
        right_stick: Stick { x: 0.0, y: -1.0 },
        ..State::default()
    };
    let report = pro(7, &state, Some([5; 30]));
    assert_eq!(report[..3], [0x09, 7, 0x25]);
    assert_eq!(report[6..12], [0x00, 0x0F, 0x80, 0x00, 0x08, 0x10]);
    assert_eq!(report[14..17], [0, 30, 5]);
    assert_eq!(report[45..47], [5, 0]);
    assert_eq!(pro(7, &state, None)[15], 0);
}

#[test]
fn we_would_understand_the_common_one_too() {
    let state = State {
        buttons: Buttons::A | Buttons::GL | Buttons::LEFT,
        left_stick: Stick { x: 1.0, y: 0.0 },
        right_stick: Stick { x: 0.0, y: -1.0 },
        motion: Motion {
            gyro: [30.0, 60.0, -90.0],
            accel: [0.25, 1.0, -0.5],
            clock: 1234,
        },
        ..State::default()
    };
    let report = common(&state, 0x0102_0304);
    assert_eq!(report[0], 5);
    assert_eq!(report[0x2B..0x2F], [4, 3, 2, 1]);
    let read = InputReport::parse(&report[1..]).unwrap();
    assert_eq!((read.buttons, read.clock), (state.buttons, 1234));
    assert_eq!(read.left_stick, (0xF00, 0x800));
    assert_eq!(read.right_stick, (0x800, 0x100));
    assert_eq!(read.motion.accel, [1024, 2048, 4096]);
    let [x, y, z] = read.motion.gyro.map(|v| f32::from(v) * 34.8 / 32767.0);
    let degrees = [x, z, -y].map(|v| v.to_degrees().round());
    assert_eq!(degrees, state.motion.gyro);
}
