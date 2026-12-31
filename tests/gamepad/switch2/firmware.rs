use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use super::*;
use crate::protocol::advertisement::Model;
use crate::protocol::command::{Command, FEATURES, memory_contents};
use crate::protocol::vibration::{Rumble, Vibrator};

fn firmware() -> (Firmware<impl Fn(Vibration)>, Receiver<Vibration>) {
    let (sender, vibrations) = channel();
    let tell = move |vibration| sender.send(vibration).unwrap_or_default();
    let selected = Arc::new(AtomicU8::new(report::COMMON));
    (
        Firmware::new([1, 2, 3, 4, 5, 6], selected, tell),
        vibrations,
    )
}

fn ask(command: &[u8]) -> Option<Vec<u8>> {
    let (endpoint, answer) = firmware().0.receive(COMMANDS_OUT, command)?;
    assert_eq!(endpoint, COMMANDS_IN);
    Some(answer)
}

#[test]
fn answers_like_a_real_controller() {
    let command = Command::read_memory(0x01_3002, 12);
    let answer = ask(&command.encode()).unwrap();
    let response = command.response(&answer).unwrap();
    let contents = memory_contents(response, 0x01_3002, 12).unwrap();
    assert_eq!(contents, b"010203040506");

    let command = Command::enable_features(FEATURES);
    let answer = ask(&command.encode()).unwrap();
    assert_eq!(command.response(&answer), Some(&[][..]));
}

#[test]
fn reads_whole_blocks() {
    let answer = ask(&[2, 0x91, 0, 1, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0x30, 1, 0]).unwrap();
    assert_eq!(answer[..8], [2, 1, 0, 1, 0, 0xF8, 0, 0]);
    assert_eq!(answer[8..16], [0x40, 0, 0, 0, 0, 0x30, 1, 0]);
    assert_eq!(answer[18..30], *b"010203040506");
    assert_eq!(answer.len(), 16 + 0x40);
}

#[test]
fn says_which_controller_it_is() {
    let answer = ask(&[0x10, 0x91, 0, 1, 0, 0, 0, 0]).unwrap();
    assert_eq!(answer[8..12], [1, 0, 0, 2]);
    assert_eq!(answer.len(), 20);
}

#[test]
fn ignores_what_is_not_a_command() {
    for bytes in [&[][..], &[2, 0x91, 0, 1], &[2, 0x01, 0, 1, 0, 0, 0, 0]] {
        assert_eq!(ask(bytes), None);
    }
    // Too short to say what to read.
    assert_eq!(ask(&[2, 0x91, 0, 4, 0, 0, 0, 0]).unwrap().len(), 8);
    let too_much = [2, 0x91, 0, 4, 0, 8, 0, 0, 0xFF, 0x7E, 0, 0, 0, 0, 0, 0];
    assert_eq!(ask(&too_much).unwrap().len(), 16 + 0x50);
}

#[test]
fn feels_what_we_would_send_to_a_real_one() {
    let (mut firmware, vibrations) = firmware();
    let vibration = Vibration {
        left: Rumble {
            strong: u16::MAX,
            weak: 0,
        },
        right: Rumble {
            strong: 0,
            weak: u16::MAX,
        },
    };
    let mut vibrator = Vibrator::new(Model::ProController);
    let mut packet = |vibration| {
        vibrator.set(vibration);
        let mut packet = vibrator.next_packet(Instant::now()).unwrap();
        packet[0] = VIBRATE;
        packet
    };
    let (shake, stop) = (packet(vibration), packet(Vibration::default()));
    for packet in [&shake, &shake, &stop, &stop] {
        assert_eq!(firmware.receive(REPORTS_OUT, packet), None);
    }
    firmware.receive(REPORTS_OUT, &[VIBRATE, 0x50, 1]);
    let seen: Vec<_> = vibrations.try_iter().collect();
    assert_eq!(seen, [vibration, Vibration::default()]);
}

#[test]
fn programs_choose_the_report() {
    let (mut firmware, _vibrations) = firmware();
    let mut select = |id| {
        let command = [3, 0x91, 0, 0x0A, 0, 4, 0, 0, id, 0, 0, 0];
        assert!(firmware.receive(COMMANDS_OUT, &command).is_some());
        firmware.selected.load(Ordering::Relaxed)
    };
    // There is no report 7 in this controller.
    assert_eq!([9, 7, 5].map(&mut select), [9, 9, 5]);
}
