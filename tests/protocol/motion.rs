use super::*;

const NO_BIAS: [u8; 12] = [0; 12];

fn raw(gyro: [i16; 3], accel: [i16; 3]) -> RawMotion {
    RawMotion { gyro, accel }
}

#[test]
fn converts_units_and_axes() {
    let gyroscope = Gyroscope::new(Model::JoyConLeft, &NO_BIAS);
    let motion = raw([0, 0, 16384], [0, 0, 4096]).calibrated(&gyroscope, 7);
    assert!((motion.gyro[1] - 1000.0).abs() < 0.1);
    assert!((motion.accel[1] - 1.0).abs() < 0.001);
    assert_eq!(
        (motion.gyro[0], motion.accel[0], motion.clock),
        (0.0, 0.0, 7)
    );
}

#[test]
fn the_pro_controller_has_its_own_scale() {
    let gyroscope = Gyroscope::new(Model::ProController, &NO_BIAS);
    let motion = raw([1000, 0, 0], [0; 3]).calibrated(&gyroscope, 0);
    assert!((motion.gyro[0] - 70.0).abs() < 0.001);
}

#[test]
fn removes_the_factory_bias() {
    let bias: Vec<u8> = [0.01f32, -0.02, 0.0]
        .iter()
        .flat_map(|b| b.to_le_bytes())
        .collect();
    let gyroscope = Gyroscope::new(Model::JoyConRight, &bias);
    let motion = RawMotion::default().calibrated(&gyroscope, 0);
    assert!((motion.gyro[0] + 0.573).abs() < 0.001);
    assert!((motion.gyro[2] + 1.146).abs() < 0.001);
}

#[test]
fn ignores_erased_bias() {
    let none = Gyroscope::new(Model::JoyConLeft, &NO_BIAS);
    for erased in [&[0xFF; 12][..], &[0x42; 12], &[0; 11]] {
        assert_eq!(Gyroscope::new(Model::JoyConLeft, erased), none);
    }
}
