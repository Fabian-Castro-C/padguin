use super::*;

/// Plays a wave on each actuator for 80 ms and returns how it ends up shaking.
fn feel(waves: [(f32, f32); 2]) -> Vibration {
    let mut haptics = Haptics::default();
    let mut last = None;
    for i in 0..FRAMES * 10 {
        let sample = |(hz, level): (f32, f32)| {
            let angle = i as f32 * hz * std::f32::consts::TAU / SAMPLE_RATE;
            ((angle.sin() * level * 32767.0) as i16).to_le_bytes()
        };
        // The loudspeaker plays something else.
        let speaker = [0x7F; 4];
        let sound = [&speaker[..], &sample(waves[0]), &sample(waves[1])].concat();
        last = haptics.listen(&sound).or(last);
    }
    last.unwrap()
}

#[test]
fn silence_does_not_shake() {
    assert_eq!(feel([(100.0, 0.0), (100.0, 0.005)]), Vibration::default());
}

#[test]
fn each_channel_shakes_its_side() {
    let vibration = feel([(60.0, 1.0), (60.0, 0.0)]);
    assert!(vibration.left.strong > 55_000, "{vibration:?}");
    assert_eq!(vibration.right, Rumble::default());
}

#[test]
fn slow_waves_are_strong_and_fast_ones_weak() {
    let Vibration { left, right } = feel([(50.0, 0.5), (600.0, 0.5)]);
    assert!(left.strong > 2 * left.weak, "{left:?}");
    assert!(right.weak > 2 * right.strong, "{right:?}");
}

#[test]
fn a_steady_wave_shakes_steadily() {
    let mut haptics = Haptics::default();
    let sound: Vec<u8> = (0..FRAMES * 20)
        .flat_map(|i| {
            let angle = i as f32 * 125.0 * std::f32::consts::TAU / SAMPLE_RATE;
            [0, 0, (angle.sin() * 20_000.0) as i16, 0]
        })
        .flat_map(i16::to_le_bytes)
        .collect();
    let steps = sound.chunks(FRAME_SIZE * FRAMES);
    let felt: Vec<_> = steps.filter_map(|step| haptics.listen(step)).collect();
    assert!(felt[2..].iter().all(|v| *v == felt[2]), "{felt:?}");
}

#[test]
fn a_step_can_come_in_pieces() {
    let mut haptics = Haptics::default();
    let sound = vec![0; FRAME_SIZE * FRAMES / 2];
    assert_eq!(haptics.listen(&sound), None);
    assert_eq!(haptics.listen(&sound), Some(Vibration::default()));
}
