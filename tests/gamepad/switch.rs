use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use evdev::{AbsoluteAxisCode, Device, FFEffectData, FFEffectKind, FFReplay, FFTrigger, KeyCode};

use super::*;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;

/// Nobody has this many controllers, so it cannot be mistaken for a real one.
const PLAYER: usize = 0xFE;
const ADDRESS: &str = "02:53:57:32:04:FE";

fn state(clock: u32) -> State {
    State {
        buttons: Buttons::A | Buttons::ZR,
        motion: Motion {
            gyro: [0.0, 90.0, 0.0],
            accel: [0.0, 1.0, 0.0],
            clock,
        },
        ..State::default()
    }
}

/// Keeps the gamepad reporting, as a real controller does, until `done` has
/// something. The driver waits for reports before it sends anything.
fn play<T>(pad: &mut SwitchPro, mut done: impl FnMut() -> Option<T>) -> Option<T> {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(5) {
        let clock = started.elapsed().as_millis() as u32;
        pad.update(&state(clock)).unwrap();
        if let Some(value) = done() {
            return Some(value);
        }
        sleep(Duration::from_millis(8));
    }
    None
}

fn find(wanted: impl Fn(&Device) -> bool) -> Option<Device> {
    let mut all = evdev::enumerate().map(|(_, d)| d);
    all.find(|d| d.unique_name() == Some(ADDRESS) && wanted(d))
}

fn axis(device: &Device, axis: AbsoluteAxisCode) -> i32 {
    device.get_abs_state().unwrap()[usize::from(axis.0)].value
}

#[test]
#[ignore = "needs access to /dev/uhid"]
fn the_kernel_driver_accepts_it() {
    let (sender, rumbles) = channel();
    let on_rumble = move |rumble| sender.send(rumble).unwrap_or_default();
    let mut pad = SwitchPro::new(PLAYER, on_rumble).unwrap();
    let is_gamepad = |d: &Device| {
        d.supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::BTN_SOUTH))
    };
    let mut game =
        play(&mut pad, || find(is_gamepad)).expect("the driver did not create a gamepad");

    let mut reports = 0..20;
    play(&mut pad, || reports.next().is_none().then_some(()));
    let keys = game.get_key_state().unwrap();
    // The driver calls A the east button, which is where it is.
    assert!(keys.contains(KeyCode::BTN_EAST) && !keys.contains(KeyCode::BTN_SOUTH));
    assert!(keys.contains(KeyCode::BTN_TR2));
    assert_eq!(axis(&game, AbsoluteAxisCode::ABS_X), 0);

    // Desktops may keep the sensors to themselves, so this part is optional.
    let is_sensor = |d: &Device| d.name().is_some_and(|n| n.ends_with("(IMU)"));
    match find(is_sensor) {
        Some(sensors) => {
            // The driver uses about 14247 units per degree per second and 4096 per g.
            let yaw = axis(&sensors, AbsoluteAxisCode::ABS_RZ) as f32 / 14247.0;
            assert!((yaw - 90.0).abs() < 1.0, "yaw {yaw}");
            assert_eq!(axis(&sensors, AbsoluteAxisCode::ABS_Z), 4096);
        }
        None => eprintln!("no access to the motion sensors, not checked"),
    }

    let mut effect = game
        .upload_ff_effect(FFEffectData {
            direction: 0,
            trigger: FFTrigger::default(),
            replay: FFReplay {
                length: 300,
                delay: 0,
            },
            kind: FFEffectKind::Rumble {
                strong_magnitude: 0xFFFF,
                weak_magnitude: 0,
            },
        })
        .unwrap();
    effect.play(1).unwrap();
    // The driver plays both frequencies on the side of each motor.
    let full = Rumble {
        strong: 0xFFFF,
        weak: 0xFFFF,
    };
    assert_eq!(play(&mut pad, || rumbles.try_recv().ok()), Some(full));
    let end = play(&mut pad, || rumbles.try_recv().ok());
    assert_eq!(end, Some(Rumble::default()));
}
