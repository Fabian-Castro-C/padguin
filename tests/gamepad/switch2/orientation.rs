use super::*;

/// Moves for a while and returns every measurement.
fn follow(orientation: &mut Orientation, gyro: [f32; 3], clocks: &[u32]) -> Vec<Option<Packed>> {
    let motion = |&clock| Motion {
        gyro,
        accel: [0.25, 1.0, -0.5],
        clock,
    };
    let clocks = clocks.iter().map(motion);
    clocks.map(|m| orientation.follow(&m)).collect()
}

fn bits(packed: &Packed, from: u32, count: u32) -> u32 {
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&packed[..16]);
    (u128::from_le_bytes(bytes) >> from) as u32 & ((1u64 << count) - 1) as u32
}

/// The time, and which way it points.
fn unpack(packed: &Packed) -> (u32, Quaternion) {
    let largest = bits(packed, 32, 2) as usize + 1;
    let mut rotation = [1.0; 4];
    for i in 1..4 {
        // Programs only use this many bits of each number.
        let share = bits(packed, 32 + 9 + 31 * (i - 1), 25);
        rotation[(largest + i as usize) % 4] = f64::from(share) / f64::from(0x1FF_FFFF) * 2.0 - 1.0;
    }
    let identity = Quaternion([1.0, 0.0, 0.0, 0.0]);
    (bits(packed, 12, 12), Quaternion(rotation).then(identity))
}

/// Degrees per second between two measurements, the way that SDL finds them.
fn speed(before: &Packed, after: &Packed) -> [f64; 3] {
    let (_, Quaternion([w, x, y, z])) = unpack(before);
    let (steps, now) = unpack(after);
    let Quaternion([a, b, c, d]) = now.then(Quaternion([w, -x, -y, -z]));
    let per_second = 800.0 / f64::from(steps) * 2.0 * a.signum();
    [d, -b, c].map(|v| (v * per_second).to_degrees())
}

#[test]
fn games_can_tell_how_fast_it_turns() {
    for gyro in [
        [30.0, 0.0, 0.0],
        [0.0, -200.0, 0.0],
        [0.0, 0.0, 90.0],
        [30.0, 60.0, -90.0],
    ] {
        // Long enough to pass through every position.
        let clocks: Vec<u32> = (0..2000).map(|i| i * 15 / 2).collect();
        let packed = follow(&mut Orientation::default(), gyro, &clocks);
        let packed: Vec<Packed> = packed.into_iter().flatten().collect();
        assert_eq!(packed.len(), clocks.len() - 1);
        for pair in packed.windows(2) {
            let found = speed(&pair[0], &pair[1]);
            for (found, wanted) in found.iter().zip(gyro) {
                assert!((found - f64::from(wanted)).abs() < 0.1, "{found} {gyro:?}");
            }
        }
    }
}

#[test]
fn never_says_that_no_time_passed() {
    let mut orientation = Orientation::default();
    let seen = follow(&mut orientation, [0.0; 3], &[5, 5, 6, 7, 8, 9, 10]);
    let steps = seen.iter().flatten().map(|p| unpack(p).0);
    assert_eq!(steps.collect::<Vec<_>>(), [1, 1, 1, 1]);
    assert_eq!(seen[1], None);
}

#[test]
fn does_not_turn_while_nobody_knows() {
    let mut orientation = Orientation::default();
    let seen = follow(&mut orientation, [90.0, 0.0, 0.0], &[0, 10, 5000, 3]);
    let turns = [1, 2, 3].map(|i| unpack(&seen[i].unwrap()).1);
    assert_eq!(turns[0], turns[1]);
    assert_eq!(turns[0], turns[2]);
}

#[test]
fn says_where_down_is() {
    let seen = follow(&mut Orientation::default(), [0.0; 3], &[0, 10]);
    let packed = seen[1].unwrap();
    let (axes, _) = packed[16..28].as_chunks::<4>();
    let axes: Vec<f64> = axes
        .iter()
        .map(|a| f64::from(i32::from_le_bytes(*a)) * 8.0 / f64::from(i32::MAX))
        .collect();
    for (found, wanted) in axes.iter().zip([0.25, 0.5, 1.0]) {
        assert!((found - wanted).abs() < 1e-6, "{axes:?}");
    }
}
