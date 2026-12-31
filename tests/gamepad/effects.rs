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
