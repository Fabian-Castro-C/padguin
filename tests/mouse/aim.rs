use super::*;
use crate::protocol::buttons::Buttons;

/// Turns for a second, held with that side up. Returns the degrees it moved to the
/// right and down.
fn turn(gyro: Gyro, buttons: Buttons, up: [f32; 3], speed: [f32; 3]) -> Option<(f32, f32)> {
    let mouse = Settings {
        gyro,
        ..Settings::default()
    };
    let mut aim = Aim::default();
    let mut all = Pointing::default();
    for step in 0..=125 {
        let state = State {
            buttons,
            motion: Motion {
                gyro: speed,
                accel: up,
                clock: step * 8,
            },
            ..State::default()
        };
        all = all.and(aim.follow(&state, &mouse)?);
    }
    let degrees = |v: f32| (v / STEPS_PER_DEGREE * 10.0).round() / 10.0;
    Some((degrees(all.x), degrees(all.y)))
}

const NONE: Buttons = Buttons(0);
const FLAT: [f32; 3] = [0.0, 1.0, 0.0];

#[test]
fn follows_the_front_of_the_controller() {
    // Around X its front goes up, and around Y it goes to the left.
    let up = turn(Gyro::Always, NONE, FLAT, [10.0, 0.0, 0.0]);
    assert_eq!(up, Some((0.0, -10.0)));
    let left = turn(Gyro::Always, NONE, FLAT, [0.0, 30.0, 0.0]);
    assert_eq!(left, Some((-30.0, 0.0)));
}

#[test]
fn turns_around_the_vertical_however_it_is_held() {
    // Its face looks at the player, so the vertical goes through its front.
    let left = turn(Gyro::Always, NONE, [0.0, 0.0, -1.0], [0.0, 0.0, -30.0]);
    assert_eq!(left, Some((-30.0, 0.0)));
}

#[test]
fn a_steering_wheel_does_not_aim() {
    let (x, _) = turn(Gyro::Always, NONE, FLAT, [0.0, 0.0, 5.0]).unwrap();
    assert!(x.abs() < 0.5, "{x}");
}

#[test]
fn stays_still_in_a_steady_hand() {
    let (x, y) = turn(Gyro::Always, NONE, FLAT, [0.1, 0.1, 0.0]).unwrap();
    assert!(x.hypot(y) < 0.05, "{x} {y}");
}

#[test]
fn waits_for_its_button() {
    let gyro = Gyro::While(Buttons::ZL);
    let speed = [0.0, -30.0, 0.0];
    assert_eq!(turn(gyro, NONE, FLAT, speed), Some((0.0, 0.0)));
    assert_eq!(turn(gyro, Buttons::ZL, FLAT, speed), Some((30.0, 0.0)));
    assert_eq!(turn(Gyro::Off, Buttons::ZL, FLAT, speed), None);
}
