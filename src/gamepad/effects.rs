//! The force feedback effects a game has uploaded and what they add up to.
//!
//! Follows the kernel's `ff-memless`, which serves real Xbox gamepads.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use evdev::{FFEffectData, FFEffectKind};

use crate::protocol::vibration::Rumble;

struct Effect {
    rumble: Rumble,
    delay: Duration,
    /// Zero means until stopped.
    length: Duration,
    playing: Option<Playing>,
}

#[derive(Clone, Copy)]
struct Playing {
    times: u32,
    from: Instant,
    until: Option<Instant>,
}

impl Playing {
    fn is_over(&self, now: Instant) -> bool {
        self.until.is_some_and(|until| until <= now)
    }
}

impl Effect {
    fn start(&mut self, times: u32, now: Instant) {
        let from = now + self.delay;
        let until = (!self.length.is_zero()).then(|| from + self.length * times);
        self.playing = Some(Playing { times, from, until });
    }
}

pub struct Effects {
    effects: BTreeMap<u16, Effect>,
    gain: u16,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            effects: BTreeMap::new(),
            gain: u16::MAX,
        }
    }

    /// Adds or replaces an effect. One that is playing starts over.
    pub fn upload(&mut self, id: u16, data: &FFEffectData, now: Instant) {
        let playing = self.effects.get(&id).and_then(|e| e.playing);
        let mut effect = Effect {
            rumble: rumble(&data.kind),
            delay: Duration::from_millis(data.replay.delay.into()),
            length: Duration::from_millis(data.replay.length.into()),
            playing: None,
        };
        if let Some(playing) = playing.filter(|p| !p.is_over(now)) {
            effect.start(playing.times, now);
        }
        self.effects.insert(id, effect);
    }

    pub fn erase(&mut self, id: u16) {
        self.effects.remove(&id);
    }

    /// Plays an effect a number of times. Zero stops it.
    pub fn play(&mut self, id: u16, times: i32, now: Instant) {
        let Some(effect) = self.effects.get_mut(&id) else {
            return;
        };
        match u32::try_from(times) {
            Ok(times @ 1..) => effect.start(times, now),
            _ => effect.playing = None,
        }
    }

    pub fn set_gain(&mut self, gain: u16) {
        self.gain = gain;
    }

    pub fn rumble(&self, now: Instant) -> Rumble {
        let is_active = |p: &Playing| p.from <= now && !p.is_over(now);
        let scale = |level: u16| (u32::from(level) * u32::from(self.gain) / 0xFFFF) as u16;
        self.effects
            .values()
            .filter(|e| e.playing.as_ref().is_some_and(is_active))
            .fold(Rumble::default(), |all, e| Rumble {
                strong: all.strong.saturating_add(scale(e.rumble.strong)),
                weak: all.weak.saturating_add(scale(e.rumble.weak)),
            })
    }

    /// When the rumble may next change without any request.
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        self.effects
            .values()
            .filter_map(|e| e.playing)
            .flat_map(|p| [Some(p.from), p.until])
            .flatten()
            .filter(|&at| at > now)
            .min()
    }
}

fn rumble(kind: &FFEffectKind) -> Rumble {
    match *kind {
        FFEffectKind::Rumble {
            strong_magnitude,
            weak_magnitude,
        } => Rumble {
            strong: strong_magnitude,
            weak: weak_magnitude,
        },
        FFEffectKind::Periodic { magnitude, .. } => {
            let level = magnitude.unsigned_abs().saturating_mul(2);
            Rumble {
                strong: level,
                weak: level,
            }
        }
        _ => Rumble::default(),
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/effects.rs"]
mod tests;
