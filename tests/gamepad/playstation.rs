use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use evdev::{AbsoluteAxisCode, Device, FFEffectData, FFEffectKind, FFReplay, FFTrigger, KeyCode};

use super::*;
use crate::protocol::calibration::Stick;

/// Nobody has this many controllers, so it cannot be mistaken for a real one.
const PLAYER: usize = 0xFE;

#[test]
fn the_dpad_goes_clockwise() {
    assert_eq!(buttons(Buttons::default()), 8);
    assert_eq!(buttons(Buttons::UP), 0);
    assert_eq!(buttons(Buttons::UP | Buttons::RIGHT), 1);
    assert_eq!(buttons(Buttons::DOWN), 4);
    assert_eq!(buttons(Buttons::LEFT), 6);
    assert_eq!(buttons(Buttons::LEFT | Buttons::RIGHT), 8);
}

#[test]
fn says_which_buttons_reach_games() {
    fn check<K: Kind>() {
        for &(buttons, name) in Buttons::ALL {
            let state = State {
                buttons,
                ..State::default()
            };
            let reaches = K::input(&state, 0, 0) != K::input(&State::default(), 0, 0);
            let is_seen = K::MODE.pressed(buttons, false) != Buttons::default();
            assert_eq!(is_seen, reaches, "{name} on {:?}", K::MODE);
        }
    }
    check::<DualSense>();
    check::<DualShock4>();
}

#[test]
fn sticks_reach_both_ends() {
    let state = State {
        left_stick: Stick { x: 1.0, y: 1.0 },
        right_stick: Stick { x: -1.0, y: -1.0 },
        ..State::default()
    };
    assert_eq!(sticks(&state), [255, 0, 0, 255]);
}

#[test]
fn motion_matches_the_calibration() {
    let bytes = motion(&Motion {
        gyro: [540.0, 0.0, -9999.0],
        accel: [0.0, 1.0, 0.0],
        clock: 0,
    });
    let (words, _) = bytes.as_chunks();
    let words: Vec<i16> = words.iter().map(|&w| i16::from_le_bytes(w)).collect();
    let g = ACCEL_PER_G;
    assert_eq!(words, [GYRO_AT_TEST_SPEED, 0, i16::MIN, 0, g, 0]);
}

#[test]
fn the_address_goes_backwards() {
    let report = pairing(9, [1, 2, 3, 4, 5, 6], 16);
    assert_eq!(report[..8], [9, 6, 5, 4, 3, 2, 1, 0]);
    assert_eq!(report.len(), 16);
}

/// The driver creates several devices. Waits until `wanted` accepts one of ours.
fn open(address: &str, wanted: impl Fn(&Device) -> bool) -> Option<Device> {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let mut ours = evdev::enumerate().map(|(_, d)| d);
        if let Some(device) = ours.find(|d| d.unique_name() == Some(address) && wanted(d)) {
            return Some(device);
        }
        sleep(Duration::from_millis(50));
    }
    None
}

fn axis(device: &Device, axis: AbsoluteAxisCode) -> i32 {
    device.get_abs_state().unwrap()[usize::from(axis.0)].value
}

#[test]
#[ignore = "needs access to /dev/uhid"]
fn the_kernel_driver_accepts_the_ps5_one() {
    the_kernel_driver_accepts::<DualSense>("02:53:57:32:00:fe");
}

#[test]
#[ignore = "needs access to /dev/uhid"]
fn the_kernel_driver_accepts_the_ps4_one() {
    the_kernel_driver_accepts::<DualShock4>("02:53:57:32:02:fe");
}

fn the_kernel_driver_accepts<K: Kind>(address: &str) {
    let (sender, rumbles) = channel();
    let on_rumble = move |rumble| sender.send(rumble).unwrap_or_default();
    let mut pad = PlayStation::<K>::new(PLAYER, on_rumble).unwrap();
    let is_gamepad = |d: &Device| {
        d.supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::BTN_SOUTH))
    };
    let mut game = open(address, is_gamepad).expect("the driver did not create a gamepad");

    pad.update(&State {
        buttons: Buttons::B | Buttons::ZR,
        motion: Motion {
            gyro: [90.0, 0.0, -45.0],
            accel: [0.0, 1.0, 0.0],
            clock: 5,
        },
        ..State::default()
    })
    .unwrap();
    sleep(Duration::from_millis(50));
    let keys = game.get_key_state().unwrap();
    assert!(keys.contains(KeyCode::BTN_SOUTH) && !keys.contains(KeyCode::BTN_EAST));
    assert_eq!(axis(&game, AbsoluteAxisCode::ABS_RZ), 255);

    // Desktops may keep the sensors to themselves, so this part is optional.
    let is_sensor = |d: &Device| d.name().is_some_and(|n| n.ends_with("Motion Sensors"));
    match open(address, is_sensor) {
        Some(sensors) => {
            // The driver uses 1024 units per degree per second and 8192 per g.
            let pitch = axis(&sensors, AbsoluteAxisCode::ABS_RX);
            let roll = axis(&sensors, AbsoluteAxisCode::ABS_RZ);
            assert!((pitch - 90 * 1024).abs() < 100, "pitch {pitch}");
            assert!((roll + 45 * 1024).abs() < 100, "roll {roll}");
            assert_eq!(axis(&sensors, AbsoluteAxisCode::ABS_Y), 8192);
        }
        None => eprintln!("no access to the motion sensors, not checked"),
    }

    let mut effect = game
        .upload_ff_effect(FFEffectData {
            direction: 0,
            trigger: FFTrigger::default(),
            replay: FFReplay {
                length: 200,
                delay: 0,
            },
            kind: FFEffectKind::Rumble {
                strong_magnitude: 0xFFFF,
                weak_magnitude: 0x8000,
            },
        })
        .unwrap();
    effect.play(1).unwrap();
    let next = || rumbles.recv_timeout(Duration::from_secs(1)).unwrap();
    let expected = Rumble {
        strong: 0xFFFF,
        weak: 0x8080,
    };
    assert_eq!(next(), expected);
    assert_eq!(next(), Rumble::default());
}
