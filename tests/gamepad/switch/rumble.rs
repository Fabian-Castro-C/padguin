use super::*;

const SILENT: [u8; 4] = [0x00, 0x01, 0x40, 0x40];

fn both(side: [u8; 4]) -> Rumble {
    decode([side, side].concat().try_into().unwrap())
}

#[test]
fn silence_is_zero() {
    assert_eq!(both(SILENT), Rumble::default());
    assert_eq!(decode([0; 8]), Rumble::default());
}

#[test]
fn each_frequency_has_its_strength() {
    let full = u16::MAX;
    let (strong, weak) = ([0x00, 0x01, 0x40, 0x72], [0x00, 0xC9, 0x40, 0x40]);
    assert_eq!(
        both(strong),
        Rumble {
            strong: full,
            weak: 0
        }
    );
    assert_eq!(
        both(weak),
        Rumble {
            strong: 0,
            weak: full
        }
    );
}

#[test]
fn the_strongest_side_wins() {
    let data = [SILENT, [0x00, 0xC9, 0x40, 0x72]].concat();
    let rumble = decode(data.try_into().unwrap());
    assert_eq!((rumble.strong, rumble.weak), (u16::MAX, u16::MAX));
}

#[test]
fn strength_follows_the_table_of_the_kernel() {
    // Step, and strength out of 1003.
    let table = [
        (1, 10),
        (8, 33),
        (15, 112),
        (16, 117),
        (31, 225),
        (32, 230),
        (68, 501),
        (99, 981),
    ];
    for (step, expected) in table {
        let strength = f32::from(amplitude(step)) / 65535.0 * 1003.0;
        let error = (strength - expected as f32).abs() / expected as f32;
        assert!(
            error < 0.03,
            "step {step}: {strength} instead of {expected}"
        );
    }
}
