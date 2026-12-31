//! Turns the sound that games play on a PS5 gamepad into vibration.
//!
//! Its actuators are two loudspeakers: channels 3 and 4 of a sound card with four.
//! The first two are a real loudspeaker, which our controllers do not have.

use crate::protocol::vibration::{Rumble, Vibration};

const SAMPLE_RATE: f32 = 48_000.0;
const FRAME_SIZE: usize = 4 * size_of::<i16>();
/// How much sound makes up one step of vibration: 8 ms.
const FRAMES: usize = 384;
/// Slower waves go to the strong vibration, and faster ones to the weak one.
const CROSSOVER_HZ: f32 = 160.0;
/// How many levels there are. More would only keep the radio busy with changes that
/// nobody feels.
const LEVELS: f32 = 64.0;

#[derive(Default)]
pub struct Haptics {
    sides: [Side; 2],
    frames: usize,
}

/// One actuator. Levels go from 0 to 1.
#[derive(Default)]
struct Side {
    /// The sound without its fast waves.
    slow: f32,
    strong: f32,
    weak: f32,
}

impl Haptics {
    /// Returns the latest vibration, if this completes a step.
    pub fn listen(&mut self, sound: &[u8]) -> Option<Vibration> {
        let mut latest = None;
        let (frames, _) = sound.as_chunks::<FRAME_SIZE>();
        for &[_, _, _, _, a, b, c, d] in frames {
            let samples = [[a, b], [c, d]].map(i16::from_le_bytes);
            for (side, sample) in self.sides.iter_mut().zip(samples) {
                side.listen(f32::from(sample) / 32768.0);
            }
            self.frames += 1;
            if self.frames == FRAMES {
                self.frames = 0;
                let [left, right] = self.sides.each_mut().map(Side::step);
                latest = Some(Vibration { left, right });
            }
        }
        latest
    }
}

impl Side {
    fn listen(&mut self, sample: f32) {
        let share = 1.0 - (-std::f32::consts::TAU * CROSSOVER_HZ / SAMPLE_RATE).exp();
        self.slow += (sample - self.slow) * share;
        self.strong = self.strong.max(self.slow.abs());
        self.weak = self.weak.max((sample - self.slow).abs());
    }

    fn step(&mut self) -> Rumble {
        let level = |peak: &mut f32| {
            let peak = std::mem::take(peak).min(1.0);
            ((peak * LEVELS).round() / LEVELS * f32::from(u16::MAX)) as u16
        };
        Rumble {
            strong: level(&mut self.strong),
            weak: level(&mut self.weak),
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/playstation/haptics.rs"]
mod tests;
