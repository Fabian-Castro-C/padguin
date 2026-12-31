use super::*;

#[test]
fn has_the_calibration_of_both_sticks() {
    let (center, range) = ([0x00, 0x08, 0x80], [0x00, 0x07, 0x70]);
    assert_eq!(read(LEFT_STICK, 9), [range, center, range].concat());
    assert_eq!(read(RIGHT_STICK, 9), [center, range, range].concat());
}

#[test]
fn has_the_calibration_of_the_sensors() {
    let data = read(MOTION, 24);
    assert_eq!(data[..8], [0, 0, 0, 0, 0, 0, 0x00, 0x40]);
    assert_eq!(data[18..20], GYRO_COEFFICIENT.to_le_bytes());
}
