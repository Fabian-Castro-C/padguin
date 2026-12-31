use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::*;
use crate::protocol::buttons::Buttons;

fn wired() -> (Wired<impl Fn(Vibration)>, Receiver<Vibration>) {
    let (sender, vibrations) = channel();
    let tell = move |vibration| sender.send(vibration).unwrap_or_default();
    (Wired::new([1, 2, 3, 4, 5, 6], tell), vibrations)
}

fn setup(kind: u8, request: u8, value: u16, index: u16) -> Setup {
    Setup {
        kind,
        request,
        value,
        index,
    }
}

/// An output report that sets both motors.
fn motors(level: u8) -> [u8; 48] {
    let mut report = [0; 48];
    (report[0], report[1], report[3], report[4]) = (2, 1, level, level);
    report
}

#[test]
fn descriptors_add_up() {
    let Descriptors { configuration, .. } = descriptors();
    let total = u16::from_le_bytes([configuration[2], configuration[3]]);
    assert_eq!(usize::from(total), configuration.len());
    let mut rest = &configuration[..];
    let mut interfaces = 0;
    while let [size, kind, ..] = *rest {
        // Each interface counts once, not once for each of its settings.
        interfaces += u8::from(kind == 4 && rest[3] == 0);
        rest = &rest[usize::from(size)..];
    }
    assert_eq!(interfaces, configuration[4]);
    let sound: usize = SOUND_CONTROL[9..].len();
    assert_eq!(usize::from(SOUND_CONTROL[14]), sound);
}

#[test]
fn answers_feature_requests() {
    let (mut wired, _vibrations) = wired();
    let address = wired.request(&setup(0xA1, 1, 0x0309, 3), &[]).unwrap();
    assert_eq!(address[..7], [9, 6, 5, 4, 3, 2, 1]);
    assert_eq!(wired.request(&setup(0xA1, 1, 0x0399, 3), &[]), None);
}

#[test]
fn has_a_volume_that_changes_nothing() {
    let (mut wired, _vibrations) = wired();
    let volume = |request| setup(0xA1, request, 0x0200, 0x0200);
    let set = setup(0x21, 1, 0x0200, 0x0200);
    assert_eq!(wired.request(&set, &[0, 0xF0]), Some(vec![]));
    assert_eq!(wired.request(&volume(0x81), &[]), Some(vec![0, 0xF0]));
    assert_eq!(wired.request(&volume(0x82), &[]), Some(vec![0, 0x9C]));
    assert_eq!(wired.request(&set, &[1, 2, 3]), None);
}

#[test]
fn the_strongest_of_motors_and_sound_wins() {
    let (mut wired, vibrations) = wired();
    let full = Rumble {
        strong: 0xFFFF,
        weak: 0xFFFF,
    };
    // 8 ms at full strength, only on the left.
    let sound = [0, 0, 0, 0, 0xFF, 0x7F, 0, 0].repeat(384);
    wired.receive(REPORTS_OUT, &motors(0x80));
    wired.receive(SOUND_OUT, &sound);
    wired.receive(REPORTS_OUT, &motors(0));
    wired.stream_ended();
    let seen: Vec<Vibration> = vibrations.try_iter().collect();
    let half = Rumble {
        strong: 0x8080,
        weak: 0x8080,
    };
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert_eq!(seen[0], half.into());
    assert!(seen[1].left.strong > 0xF000, "{seen:?}");
    assert!(seen[1].left.strong <= full.strong);
    assert_eq!(seen[1].right, half);
    assert_eq!(seen[2].right, Rumble::default());
    assert_eq!(seen[3], Vibration::default());
}

/// Finds the sound card that the kernel made for our gamepad.
fn sound_card() -> Option<String> {
    let cards = std::fs::read_to_string("/proc/asound/cards").ok()?;
    let mut lines = cards.lines();
    while let Some(line) = lines.next() {
        if lines.next()?.contains("vhci_hcd") {
            return line.split_whitespace().next().map(str::to_string);
        }
    }
    None
}

#[test]
#[ignore = "needs access to virtual USB ports, and aplay"]
fn games_can_play_vibration_on_it() {
    let (sender, vibrations) = channel();
    let tell = move |vibration| sender.send((Instant::now(), vibration)).unwrap_or_default();
    let mut pad = WiredDualSense::new(0xFE, tell).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let card = loop {
        pad.update(&State {
            buttons: Buttons::B,
            ..State::default()
        })
        .unwrap();
        match sound_card() {
            Some(card) => break card,
            None if Instant::now() > deadline => panic!("no sound card"),
            None => sleep(Duration::from_millis(50)),
        }
    };
    sleep(Duration::from_millis(500));

    // A second of a slow wave on the right actuator.
    let sound: Vec<u8> = (0..48_000)
        .flat_map(|i| {
            let wave = (i as f32 * 60.0 * std::f32::consts::TAU / 48_000.0).sin() * 32_000.0;
            [0, 0, 0, wave as i16]
        })
        .flat_map(i16::to_le_bytes)
        .collect();
    let mut player = Command::new("aplay")
        .args(["-q", "-t", "raw", "-f", "S16_LE", "-c", "4", "-r", "48000"])
        .args(["-D", &format!("hw:{card}")])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    player.stdin.take().unwrap().write_all(&sound).unwrap();
    assert!(player.wait().unwrap().success());
    sleep(Duration::from_millis(200));

    let seen: Vec<_> = vibrations.try_iter().collect();
    let start = seen.iter().position(|(_, v)| v.right.strong > 0x8000);
    let shaking = &seen[start.unwrap()..];
    let end = shaking.iter().find(|(_, v)| v.right == Rumble::default());
    let lasted = end.unwrap().0.duration_since(shaking[0].0).as_millis();
    assert!((900..1100).contains(&lasted), "lasted {lasted} ms");
    assert!(seen.iter().all(|(_, v)| v.left == Rumble::default()));
    assert_eq!(seen.last().unwrap().1, Vibration::default());
}
