use super::*;
use crate::protocol::calibration::{Stick, StickCalibration, StickMemory};

const GAMEPAD: [u8; 6] = [2, 0x53, 0x57, 0x32, 6, 1];

#[test]
fn has_a_serial_number() {
    assert_eq!(read(GAMEPAD, SERIAL, 16), *b"025357320601\0\0\0\0");
}

#[test]
fn we_would_understand_its_sticks_too() {
    for memory in [StickMemory::PRIMARY, StickMemory::SECONDARY] {
        let factory = read(GAMEPAD, memory.factory, StickCalibration::SIZE);
        let calibration = StickCalibration::parse(&factory).unwrap();
        assert_eq!(calibration.apply((CENTER, CENTER)), Stick::default());
        let corner = calibration.apply((CENTER + RANGE, CENTER));
        assert_eq!(corner, Stick { x: 1.0, y: 0.0 });
        let user = read(GAMEPAD, memory.user, StickCalibration::SIZE);
        assert_eq!(StickCalibration::parse(&user), None);
    }
}

#[test]
fn sensors_need_no_correction() {
    for address in [GYRO_BIAS, ACCEL_BIAS] {
        assert_eq!(read(GAMEPAD, address, 12), [0; 12]);
    }
}
