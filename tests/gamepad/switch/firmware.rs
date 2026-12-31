use std::sync::mpsc::{Receiver, channel};

use super::*;
use crate::controller::State;
use crate::protocol::buttons::Buttons;

const ADDRESS: [u8; 6] = [1, 2, 3, 4, 5, 6];
const SILENT: [u8; 8] = [0, 1, 0x40, 0x40, 0, 1, 0x40, 0x40];

fn firmware() -> (impl Firmware, Receiver<Rumble>) {
    let state = State {
        buttons: Buttons::A,
        ..State::default()
    };
    let (sender, rumbles) = channel();
    let on_rumble = move |rumble| sender.send(rumble).unwrap_or_default();
    let controls = Arc::new(Mutex::new(Controls::new(&state)));
    (SwitchFirmware::new(ADDRESS, controls, on_rumble), rumbles)
}

fn ask(subcommand: &[u8]) -> Vec<u8> {
    let report = [&[RUMBLE_AND_SUBCOMMAND, 5][..], &SILENT, subcommand].concat();
    firmware().0.output(&report).unwrap()
}

#[test]
fn says_who_it_is_over_usb() {
    let reply = firmware().0.output(&[0x80, 0x01]).unwrap();
    assert_eq!(reply[..10], [0x81, 0x01, 0, 3, 6, 5, 4, 3, 2, 1]);
    assert_eq!(reply.len(), SIZE);
}

#[test]
fn some_usb_commands_have_no_answer() {
    let (mut firmware, _rumbles) = firmware();
    assert!(firmware.output(&[0x80, 0x02]).is_some());
    assert!(firmware.output(&[0x80, 0x04]).is_none());
}

#[test]
fn answers_include_what_the_player_holds() {
    let reply = ask(&[0x03, 0x30]);
    assert_eq!(reply[..4], [0x21, 5, 0x81, 0x08]);
    assert_eq!(reply[13..16], [0x80, 0x03, 0]);
}

#[test]
fn says_who_it_is() {
    let reply = ask(&[0x02]);
    assert_eq!(reply[13..19], [0x82, 0x02, 4, 0x33, 3, 2]);
    assert_eq!(reply[19..25], ADDRESS);
}

#[test]
fn reads_the_flash_memory() {
    let reply = ask(&[0x10, 0x10, 0x80, 0, 0, 2]);
    assert_eq!(
        reply[13..23],
        [0x90, 0x10, 0x10, 0x80, 0, 0, 2, 0xFF, 0xFF, 0]
    );
    // Asking for too much must not break anything.
    assert_eq!(ask(&[0x10, 0x10, 0x80, 0, 0, 0xFF])[19], LONGEST_READ);
}

#[test]
fn tells_changes_in_vibration_once() {
    let (mut firmware, rumbles) = firmware();
    let full = [0, 0xC9, 0x40, 0x72, 0, 0xC9, 0x40, 0x72];
    for data in [SILENT, full, full, SILENT] {
        let report = [&[RUMBLE, 0][..], &data].concat();
        assert_eq!(firmware.output(&report), None);
    }
    let seen: Vec<u16> = rumbles.try_iter().map(|rumble| rumble.strong).collect();
    assert_eq!(seen, [u16::MAX, 0]);
}

#[test]
fn ignores_reports_cut_short() {
    let (mut firmware, _rumbles) = firmware();
    for report in [&[][..], &[0x80], &[0x01, 0], &[0x10, 0, 1, 2], &[0x99; 64]] {
        assert_eq!(firmware.output(report), None);
    }
}
