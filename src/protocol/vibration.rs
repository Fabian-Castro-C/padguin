//! Turns the rumble of a game into packets for the controller's actuators.

use std::time::{Duration, Instant};

use super::advertisement::Model;
use super::uuid;
use crate::percent::Percent;

/// How hard a gamepad with two motors should shake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rumble {
    /// The heavy, slow motor.
    pub strong: u16,
    /// The light, fast motor.
    pub weak: u16,
}

impl Rumble {
    const NONE: Self = Self { strong: 0, weak: 0 };

    pub fn scaled(self, level: Percent) -> Self {
        Self {
            strong: level.of(self.strong),
            weak: level.of(self.weak),
        }
    }

    fn max(self, other: Self) -> Self {
        Self {
            strong: self.strong.max(other.strong),
            weak: self.weak.max(other.weak),
        }
    }
}

/// How each side of a controller should shake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vibration {
    pub left: Rumble,
    pub right: Rumble,
}

impl From<Rumble> for Vibration {
    fn from(rumble: Rumble) -> Self {
        Self {
            left: rumble,
            right: rumble,
        }
    }
}

impl Vibration {
    const NONE: Self = Self {
        left: Rumble::NONE,
        right: Rumble::NONE,
    };

    pub fn scaled(self, level: Percent) -> Self {
        Self {
            left: self.left.scaled(level),
            right: self.right.scaled(level),
        }
    }

    /// The strongest of both, for each side.
    pub fn max(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            right: self.right.max(other.right),
        }
    }

    /// Both sides at once, for a controller that stands for both.
    pub fn merged(self) -> Self {
        self.left.max(self.right).into()
    }
}

/// Full strength could harm the controller. SDL uses the same limit.
const MAX_AMPLITUDE: u32 = 29000;
const STRONG_FREQUENCY: u16 = 0x112;
const WEAK_FREQUENCY: u16 = 0x187;

/// The controller falls silent when packets stop, so keep them coming.
const REPEAT_EVERY: Duration = Duration::from_millis(11);
const HEADER: u8 = 0x50;
const SAMPLES: usize = 3;
/// A header and its samples.
const SIDE_SIZE: usize = 16;
const PACKET_SIZE: usize = 42;

/// The characteristic that takes vibration packets.
pub fn characteristic(model: Model) -> [u8; 16] {
    uuid(match model {
        Model::JoyConLeft => 0x289326cb_a471_485d_a8f4_240c14f18241,
        Model::JoyConRight => 0xfa19b0fb_cd1f_46a7_84a1_bbb09e00c149,
        Model::ProController => 0xcc483f51_9258_427d_a939_630c31f72b05,
    })
}

/// Decides which packets to send, and when.
pub struct Vibrator {
    model: Model,
    vibration: Vibration,
    /// What the last packet said, and when it was sent.
    sent: (Vibration, Option<Instant>),
    sequence: u8,
}

impl Vibrator {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            vibration: Vibration::NONE,
            sent: (Vibration::NONE, None),
            sequence: 0,
        }
    }

    pub fn set(&mut self, vibration: Vibration) {
        // A Joy-Con has nothing to do when only the other side shakes.
        self.vibration = match self.model {
            Model::ProController => vibration,
            Model::JoyConLeft => vibration.left.into(),
            Model::JoyConRight => vibration.right.into(),
        };
    }

    /// The packet to send now, if any. Call it often.
    pub fn next_packet(&mut self, now: Instant) -> Option<Vec<u8>> {
        let (last, at) = self.sent;
        let expired = at.is_none_or(|at| now.duration_since(at) >= REPEAT_EVERY);
        if self.vibration == last && (last == Vibration::NONE || !expired) {
            return None;
        }
        self.sent = (self.vibration, Some(now));

        let mut packet = vec![0];
        let Vibration { left, right } = self.vibration;
        let actuators: &[Rumble] = if self.model.is_joycon() {
            &[left]
        } else {
            &[left, right]
        };
        for &rumble in actuators {
            packet.push(HEADER | self.sequence);
            packet.extend([sample(rumble); SAMPLES].as_flattened());
        }
        packet.resize(PACKET_SIZE, 0);
        self.sequence = (self.sequence + 1) & 0x0F;
        Some(packet)
    }
}

fn sample(rumble: Rumble) -> [u8; 5] {
    let amplitude = |level: u16| {
        let limited = u32::from(level) * MAX_AMPLITUDE / u32::from(u16::MAX);
        (limited >> 6) as u16
    };
    pack([
        (WEAK_FREQUENCY, amplitude(rumble.weak)),
        (STRONG_FREQUENCY, amplitude(rumble.strong)),
    ])
}

/// Understands a packet for a Pro Controller, without the byte that says what kind
/// of packet it is. Returns `None` if it is too short.
pub fn decode(packet: &[u8]) -> Option<Vibration> {
    let side = |offset: usize| {
        let (samples, _) = packet.get(offset + 1..offset + SIDE_SIZE)?.as_chunks();
        let rumbles = samples.iter().map(|&sample| {
            let [weak, strong] = amplitudes(sample).map(|amplitude| {
                let limited = u32::from(amplitude).min(MAX_AMPLITUDE >> 6);
                (limited * u32::from(u16::MAX) / (MAX_AMPLITUDE >> 6)) as u16
            });
            Rumble { strong, weak }
        });
        rumbles.reduce(Rumble::max)
    };
    Some(Vibration {
        left: side(0)?,
        right: side(SIDE_SIZE)?,
    })
}

/// The amplitude of each of the two waves.
fn amplitudes([a, b, c, d, e]: [u8; 5]) -> [u16; 2] {
    let bits = u64::from_le_bytes([a, b, c, d, e, 0, 0, 0]);
    [10, 30].map(|shift| (bits >> shift) as u16 & 0x3FF)
}

/// Packs two waves, each with a 10-bit frequency and a 10-bit amplitude.
fn pack(waves: [(u16, u16); 2]) -> [u8; 5] {
    let bits = waves
        .iter()
        .rev()
        .fold(0u64, |bits, &(frequency, amplitude)| {
            bits << 20 | u64::from(amplitude & 0x3FF) << 10 | u64::from(frequency & 0x3FF)
        });
    let [a, b, c, d, e, ..] = bits.to_le_bytes();
    [a, b, c, d, e]
}

#[cfg(test)]
#[path = "../../tests/protocol/vibration.rs"]
mod tests;
