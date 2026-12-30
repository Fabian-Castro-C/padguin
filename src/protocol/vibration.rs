//! Turns the rumble of a game into packets for the controller's actuators.

use std::time::{Duration, Instant};

use super::advertisement::Model;
use super::uuid;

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
}

/// Full strength could harm the controller. SDL uses the same limit.
const MAX_AMPLITUDE: u32 = 29000;
const STRONG_FREQUENCY: u16 = 0x112;
const WEAK_FREQUENCY: u16 = 0x187;

/// The controller falls silent when packets stop, so keep them coming.
const REPEAT_EVERY: Duration = Duration::from_millis(11);
const HEADER: u8 = 0x50;
const SAMPLES: usize = 3;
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
    actuators: usize,
    rumble: Rumble,
    /// What the last packet said, and when it was sent.
    sent: (Rumble, Option<Instant>),
    sequence: u8,
}

impl Vibrator {
    pub fn new(model: Model) -> Self {
        Self {
            actuators: if model.is_joycon() { 1 } else { 2 },
            rumble: Rumble::NONE,
            sent: (Rumble::NONE, None),
            sequence: 0,
        }
    }

    pub fn set(&mut self, rumble: Rumble) {
        self.rumble = rumble;
    }

    /// The packet to send now, if any. Call it often.
    pub fn next_packet(&mut self, now: Instant) -> Option<Vec<u8>> {
        let (last, at) = self.sent;
        let expired = at.is_none_or(|at| now.duration_since(at) >= REPEAT_EVERY);
        if self.rumble == last && (last == Rumble::NONE || !expired) {
            return None;
        }
        self.sent = (self.rumble, Some(now));

        let mut packet = vec![0];
        for _ in 0..self.actuators {
            packet.push(HEADER | self.sequence);
            packet.extend([sample(self.rumble); SAMPLES].as_flattened());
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
mod tests {
    use super::*;

    const HALF: Rumble = Rumble {
        strong: 0x8000,
        weak: 0,
    };

    #[test]
    fn packs_waves_like_the_console() {
        // Captured from a console talking to a Pro Controller 2.
        assert_eq!(
            pack([(0x181, 0), (0x1E1, 0)]),
            [0x81, 0x01, 0x10, 0x1E, 0x00]
        );
        assert_eq!(pack([(0, 0x3FF), (0, 0)]), [0x00, 0xFC, 0x0F, 0x00, 0x00]);
        assert_eq!(pack([(0, 0), (0, 0x3FF)]), [0x00, 0x00, 0x00, 0xC0, 0xFF]);
    }

    #[test]
    fn never_exceeds_the_safe_amplitude() {
        let full = sample(Rumble {
            strong: u16::MAX,
            weak: u16::MAX,
        });
        assert_eq!(full, pack([(WEAK_FREQUENCY, 453), (STRONG_FREQUENCY, 453)]));
    }

    #[test]
    fn repeats_while_rumbling_and_stops_once() {
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let mut vibrator = Vibrator::new(Model::ProController);
        assert_eq!(vibrator.next_packet(start), None);

        vibrator.set(HALF);
        assert!(vibrator.next_packet(start).is_some());
        assert_eq!(vibrator.next_packet(after(7)), None);
        assert!(vibrator.next_packet(after(15)).is_some());

        // A change does not wait for its turn.
        vibrator.set(Rumble::NONE);
        assert!(vibrator.next_packet(after(16)).is_some());
        assert_eq!(vibrator.next_packet(after(99)), None);
    }

    #[test]
    fn feeds_every_actuator() {
        let packet = |model| {
            let mut vibrator = Vibrator::new(model);
            vibrator.set(HALF);
            vibrator.next_packet(Instant::now());
            vibrator.set(Rumble { strong: 1, weak: 1 });
            vibrator.next_packet(Instant::now()).unwrap()
        };
        let (pro, joycon) = (packet(Model::ProController), packet(Model::JoyConLeft));
        assert_eq!((pro.len(), joycon.len()), (PACKET_SIZE, PACKET_SIZE));
        assert_eq!((pro[0], pro[1], pro[17]), (0, 0x51, 0x51));
        assert_eq!(pro[1..17], pro[17..33]);
        assert_eq!(joycon[1..17], pro[1..17]);
        assert_eq!(joycon[17..], [0; 25]);
    }
}
