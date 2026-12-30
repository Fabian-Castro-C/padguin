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
mod tests {
    use evdev::{FFReplay, FFTrigger};

    use super::*;

    fn effect(strong: u16, weak: u16, length: u16) -> FFEffectData {
        FFEffectData {
            direction: 0,
            trigger: FFTrigger::default(),
            replay: FFReplay { length, delay: 0 },
            kind: FFEffectKind::Rumble {
                strong_magnitude: strong,
                weak_magnitude: weak,
            },
        }
    }

    fn levels(effects: &Effects, at: Instant) -> (u16, u16) {
        let Rumble { strong, weak } = effects.rumble(at);
        (strong, weak)
    }

    #[test]
    fn plays_for_as_long_as_asked() {
        let now = Instant::now();
        let after = |ms| now + Duration::from_millis(ms);
        let mut effects = Effects::new();
        effects.upload(0, &effect(100, 50, 200), now);
        assert_eq!(levels(&effects, now), (0, 0));

        effects.play(0, 2, now);
        assert_eq!(levels(&effects, after(399)), (100, 50));
        assert_eq!(effects.next_change(now), Some(after(400)));
        assert_eq!(levels(&effects, after(400)), (0, 0));
        assert_eq!(effects.next_change(after(400)), None);
    }

    #[test]
    fn endless_effects_need_a_stop() {
        let now = Instant::now();
        let mut effects = Effects::new();
        effects.upload(3, &effect(100, 0, 0), now);
        effects.play(3, 1, now);
        assert_eq!(levels(&effects, now + Duration::from_secs(60)), (100, 0));
        assert_eq!(effects.next_change(now), None);
        effects.play(3, 0, now);
        assert_eq!(levels(&effects, now), (0, 0));
    }

    #[test]
    fn effects_add_up_without_overflowing() {
        let now = Instant::now();
        let mut effects = Effects::new();
        for id in 0..2 {
            effects.upload(id, &effect(0x9000, 0x1000, 0), now);
            effects.play(id, 1, now);
        }
        assert_eq!(levels(&effects, now), (0xFFFF, 0x2000));
        effects.erase(0);
        assert_eq!(levels(&effects, now), (0x9000, 0x1000));
        effects.set_gain(0x7FFF);
        assert_eq!(levels(&effects, now), (0x47FF, 0x07FF));
    }

    #[test]
    fn a_new_version_of_a_playing_effect_keeps_playing() {
        let now = Instant::now();
        let later = now + Duration::from_millis(150);
        let mut effects = Effects::new();
        effects.upload(0, &effect(1, 1, 200), now);
        effects.play(0, 1, now);
        effects.upload(0, &effect(9, 9, 200), later);
        assert_eq!(levels(&effects, later + Duration::from_millis(199)), (9, 9));

        // Once over, a new version waits to be played.
        let much_later = later + Duration::from_secs(1);
        effects.upload(0, &effect(5, 5, 200), much_later);
        assert_eq!(levels(&effects, much_later), (0, 0));
    }
}
