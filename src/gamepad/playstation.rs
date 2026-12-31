//! PS4 and PS5 gamepads connected over USB, as the kernel's `hid-playstation`
//! driver and games expect them.

mod dualsense;
mod dualshock4;
mod haptics;
mod wired;

use std::io;
use std::marker::PhantomData;

use super::uhid::{self, Firmware, Identity, VirtualHid};
use super::{Gamepad, Mode};
use crate::controller::State;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;
use crate::protocol::vibration::Rumble;

pub use dualsense::DualSense;
pub use dualshock4::DualShock4;
pub use wired::WiredDualSense;

const SONY: u32 = 0x054C;
const REPORT_SIZE: usize = 64;
type Report = [u8; REPORT_SIZE];

/// What sets one of these gamepads apart from the others.
pub trait Kind: 'static {
    const MODE: Mode;
    const IDENTITY: Identity<'static>;

    /// `micros` is the clock of the motion sensors, in microseconds.
    fn input(state: &State, sequence: u8, micros: u32) -> Report;
    fn feature(id: u8, address: [u8; 6]) -> Option<Vec<u8>>;
    /// Reads the vibration from an output report. `None` if it does not change it.
    fn rumble(report: &[u8]) -> Option<Rumble>;
}

pub struct PlayStation<K> {
    device: VirtualHid,
    reports: Reports<K>,
}

/// Makes the reports of a gamepad, one after the other.
struct Reports<K> {
    sequence: u8,
    micros: u32,
    last: Option<State>,
    kind: PhantomData<K>,
}

impl<K> Default for Reports<K> {
    fn default() -> Self {
        Self {
            sequence: 0,
            micros: 0,
            last: None,
            kind: PhantomData,
        }
    }
}

/// Games multiply speed by time, so a long gap would make them turn too far. It
/// also happens when the other half of a Joy-Con pair takes over.
const LONGEST_GAP_MS: u32 = 100;

impl<K: Kind> PlayStation<K> {
    /// Calls `on_rumble` whenever a game changes the vibration.
    pub fn new(player: usize, on_rumble: impl Fn(Rumble) + Send + 'static) -> io::Result<Self> {
        let address = uhid::address(K::MODE, player);
        let mut last = Rumble::default();
        let firmware = PlayStationFirmware {
            feature: move |id| K::feature(id, address),
            output: move |report: &[u8]| {
                if let Some(rumble) = K::rumble(report).filter(|&r| r != last) {
                    last = rumble;
                    on_rumble(rumble);
                }
            },
        };
        Ok(Self {
            device: VirtualHid::new(&K::IDENTITY, firmware)?,
            reports: Reports::default(),
        })
    }
}

impl<K: Kind> Gamepad for PlayStation<K> {
    fn update(&mut self, state: &State) -> io::Result<()> {
        match self.reports.next(state) {
            Some(report) => self.device.send(&report),
            None => Ok(()),
        }
    }
}

impl<K: Kind> Reports<K> {
    /// Returns `None` if nothing changed.
    fn next(&mut self, state: &State) -> Option<Report> {
        if self.last.as_ref() == Some(state) {
            return None;
        }
        let clock = state.motion.clock;
        let gap = self.last.map_or(0, |l| clock.wrapping_sub(l.motion.clock));
        self.micros = self.micros.wrapping_add(gap.min(LONGEST_GAP_MS) * 1000);
        let report = K::input(state, self.sequence, self.micros);
        self.sequence = self.sequence.wrapping_add(1);
        self.last = Some(*state);
        Some(report)
    }
}

struct PlayStationFirmware<F, O> {
    feature: F,
    output: O,
}

impl<F, O> Firmware for PlayStationFirmware<F, O>
where
    F: Fn(u8) -> Option<Vec<u8>> + Send + 'static,
    O: FnMut(&[u8]) + Send + 'static,
{
    fn feature(&self, id: u8) -> Option<Vec<u8>> {
        (self.feature)(id)
    }

    fn output(&mut self, report: &[u8]) -> Option<Vec<u8>> {
        (self.output)(report);
        None
    }
}

/// Bit in the button bytes, starting after the d-pad, and what presses it.
/// Buttons go by position: the bottom one is B on a Nintendo controller.
const BUTTONS: [(u32, Buttons); 14] = [
    (4, Buttons::Y),            // Square
    (5, Buttons::B),            // Cross
    (6, Buttons::A),            // Circle
    (7, Buttons::X),            // Triangle
    (8, Buttons::L),            // L1
    (9, Buttons::R),            // R1
    (10, Buttons::ZL),          // L2
    (11, Buttons::ZR),          // R2
    (12, Buttons::MINUS),       // Share or Create
    (13, Buttons::PLUS),        // Options
    (14, Buttons::LEFT_STICK),  // L3
    (15, Buttons::RIGHT_STICK), // R3
    (16, Buttons::HOME),        // PS
    (17, Buttons::CAPTURE),     // Touchpad
];

/// D-pad values, clockwise from up, by vertical and horizontal direction.
const DPAD: [[u32; 3]; 3] = [[7, 0, 1], [6, DPAD_CENTERED, 2], [5, 4, 3]];
const DPAD_CENTERED: u32 = 8;

const TOUCH_NONE: u8 = 0x80;

/// Nominal scales of the real sensors. [`calibration`] states the same ones.
const GYRO_TEST_SPEED: i16 = 540;
const GYRO_AT_TEST_SPEED: i16 = 8847;
const ACCEL_PER_G: i16 = 8192;

fn sticks(state: &State) -> [u8; 4] {
    let (left, right) = (state.left_stick, state.right_stick);
    // Down is positive.
    [left.x, -left.y, right.x, -right.y].map(|v| (128.0 + v * 127.5).clamp(0.0, 255.0) as u8)
}

fn triggers(held: Buttons) -> [u8; 2] {
    [Buttons::ZL, Buttons::ZR].map(|trigger| u8::from(held.contains(trigger)) * 0xFF)
}

fn buttons(held: Buttons) -> u32 {
    // 0, 1 or 2: the first one, neither or both, the second one.
    let direction =
        |first, second| 1 + usize::from(held.contains(second)) - usize::from(held.contains(first));
    let dpad =
        DPAD[direction(Buttons::UP, Buttons::DOWN)][direction(Buttons::LEFT, Buttons::RIGHT)];
    BUTTONS
        .iter()
        .filter(|(_, button)| held.contains(*button))
        .fold(dpad, |bits, (bit, _)| bits | 1 << bit)
}

fn motion(motion: &Motion) -> [u8; 12] {
    let gyro_scale = f32::from(GYRO_AT_TEST_SPEED) / f32::from(GYRO_TEST_SPEED);
    // `as` saturates, which is what a real sensor does too.
    let gyro = motion.gyro.map(|v| (v * gyro_scale).round() as i16);
    let accel = motion
        .accel
        .map(|v| (v * f32::from(ACCEL_PER_G)).round() as i16);

    let mut bytes = [0; 12];
    let (chunks, _) = bytes.as_chunks_mut();
    for (chunk, value) in chunks.iter_mut().zip(gyro.into_iter().chain(accel)) {
        *chunk = value.to_le_bytes();
    }
    bytes
}

/// Says how readings relate to real movement.
fn calibration(id: u8, size: usize) -> Vec<u8> {
    let (speed, gyro, g) = (GYRO_TEST_SPEED, GYRO_AT_TEST_SPEED, ACCEL_PER_G);
    let mut report = vec![id];
    let bias = [0; 3];
    let gyro = [gyro, -gyro, gyro, -gyro, gyro, -gyro, speed, speed];
    let accel = [g, -g, g, -g, g, -g];
    report.extend(
        bias.iter()
            .chain(&gyro)
            .chain(&accel)
            .flat_map(|v: &i16| v.to_le_bytes()),
    );
    report.resize(size, 0);
    report
}

/// Holds the gamepad's address, backwards.
fn pairing(id: u8, mut address: [u8; 6], size: usize) -> Vec<u8> {
    address.reverse();
    let mut report = [&[id][..], &address].concat();
    report.resize(size, 0);
    report
}

fn motors(strong: u8, weak: u8) -> Rumble {
    let level = |byte: u8| u16::from(byte) * 0x101;
    Rumble {
        strong: level(strong),
        weak: level(weak),
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/playstation.rs"]
mod tests;
