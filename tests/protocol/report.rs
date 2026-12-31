use super::*;

#[test]
fn parses_every_field() {
    let mut data = [0u8; 63];
    data[1] = 0x01;
    data[4] = 0x08;
    data[10..13].copy_from_slice(&[0x23, 0x61, 0x45]);
    data[13..16].copy_from_slice(&[0xFF, 0x0F, 0x00]);
    data[0x30..0x32].copy_from_slice(&[0xFF, 0xFF]);
    data[0x3A..0x3C].copy_from_slice(&[0x02, 0x01]);
    let expected = InputReport {
        clock: 0x100,
        buttons: Buttons::A,
        left_stick: (0x123, 0x456),
        right_stick: (0xFFF, 0),
        motion: RawMotion {
            accel: [-1, 0, 0],
            gyro: [0, 0, 0x102],
        },
    };
    assert_eq!(InputReport::parse(&data), Some(expected));
}

#[test]
fn rejects_short_reports() {
    assert_eq!(InputReport::parse(&[0; 59]), None);
}
