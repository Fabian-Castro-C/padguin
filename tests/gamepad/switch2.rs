use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use evdev::{AbsoluteAxisCode, Device, FFEffectData, FFEffectKind, FFReplay, FFTrigger, KeyCode};

use super::*;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::Stick;

#[test]
fn descriptors_add_up() {
    let Descriptors { configuration, .. } = descriptors();
    let total = u16::from_le_bytes([configuration[2], configuration[3]]);
    assert_eq!(usize::from(total), configuration.len());
    assert_eq!(report::DESCRIPTOR.len(), 97);
}

/// Finds what the kernel's driver made for our gamepad.
fn find() -> Option<Device> {
    let ours =
        |device: &Device| device.unique_name() == Some("0253573206FE") && device.name().is_some();
    evdev::enumerate().map(|(_, d)| d).find(ours)
}

#[test]
#[ignore = "needs access to virtual USB ports, and the hid-nintendo driver"]
fn the_kernel_driver_understands_it() {
    let (sender, vibrations) = channel();
    let tell = move |vibration| sender.send(vibration).unwrap_or_default();
    let mut pad = Switch2Pro::new(0xFE, tell).unwrap();
    let mut state = State {
        buttons: Buttons::GL | Buttons::ZR,
        left_stick: Stick { x: 1.0, y: 1.0 },
        ..State::default()
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut device = loop {
        pad.update(&state).unwrap();
        match find() {
            Some(device) => break device,
            None if Instant::now() > deadline => panic!("no gamepad"),
            None => sleep(Duration::from_millis(50)),
        }
    };
    for clock in 1..20 {
        state.motion.clock = clock * 8;
        pad.update(&state).unwrap();
        sleep(Duration::from_millis(8));
    }
    let keys = device.get_key_state().unwrap();
    assert!(keys.contains(KeyCode::BTN_TR2), "{keys:?}");
    assert_eq!(keys.iter().count(), 2, "{keys:?}");
    let axes = device.get_abs_state().unwrap();
    let axis = |code: AbsoluteAxisCode| axes[usize::from(code.0)].value;
    assert_eq!(axis(AbsoluteAxisCode::ABS_X), 32767);
    assert_eq!(axis(AbsoluteAxisCode::ABS_Y), -32768);
    assert_eq!(axis(AbsoluteAxisCode::ABS_RX), 0);

    let effect = FFEffectData {
        direction: 0,
        trigger: FFTrigger::default(),
        replay: FFReplay {
            length: 100,
            delay: 0,
        },
        kind: FFEffectKind::Rumble {
            strong_magnitude: 0xFFFF,
            weak_magnitude: 0,
        },
    };
    device.upload_ff_effect(effect).unwrap().play(1).unwrap();
    let next = || vibrations.recv_timeout(Duration::from_secs(2)).unwrap();
    let shake = next();
    assert!(shake.left.strong > 0xF000 && shake.left == shake.right);
    assert_eq!(shake.left.weak, 0);
    assert_eq!(next(), Vibration::default());
}
