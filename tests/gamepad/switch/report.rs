use super::*;

#[test]
fn buttons_keep_their_letters() {
    let state = State {
        buttons: Buttons::A | Buttons::PLUS | Buttons::ZL,
        ..State::default()
    };
    let report = input(7, &Controls::new(&state), &state.motion);
    assert_eq!(report[..6], [0x30, 7, 0x81, 0x08, 0x02, 0x80]);
}

#[test]
fn buttons_it_does_not_have_are_left_out() {
    let state = State {
        buttons: Buttons::C | Buttons::GL | Buttons::GR,
        ..State::default()
    };
    assert_eq!(Controls::new(&state), Controls::new(&State::default()));
}

#[test]
fn sticks_are_packed_in_three_bytes() {
    assert_eq!(pack(0xABC, 0x123), [0xBC, 0x3A, 0x12]);
    assert_eq!(stick(Stick { x: 1.0, y: -1.0 }), pack(0xF00, 0x100));
}

#[test]
fn motion_follows_the_axes_of_this_controller() {
    let motion = Motion {
        gyro: [70.0, 0.0, 0.0],
        accel: [0.0, 1.0, 0.0],
        clock: 0,
    };
    let report = input(0, &Controls::new(&State::default()), &motion);
    let (words, _) = report[13..49].as_chunks();
    let words: Vec<i16> = words.iter().map(|&w| i16::from_le_bytes(w)).collect();
    // Flat on a table while the far edge goes up, three times.
    assert_eq!(words, [0, 0, 4096, 0, -1000, 0].repeat(3));
}
