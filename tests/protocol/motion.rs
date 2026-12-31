use super::*;

#[test]
fn converts_units_and_axes() {
    let raw = RawMotion {
        gyro: [0, 0, 16384],
        accel: [0, 0, 4096],
    };
    let motion = raw.calibrated(GyroBias::default(), 7);
    assert!((motion.gyro[1] - 1000.0).abs() < 0.1);
    assert!((motion.accel[1] - 1.0).abs() < 0.001);
    assert_eq!(
        (motion.gyro[0], motion.accel[0], motion.clock),
        (0.0, 0.0, 7)
    );
}

#[test]
fn removes_the_factory_bias() {
    let bias: Vec<u8> = [0.01f32, -0.02, 0.0]
        .iter()
        .flat_map(|b| b.to_le_bytes())
        .collect();
    let bias = GyroBias::parse(&bias).unwrap();
    let motion = RawMotion::default().calibrated(bias, 0);
    assert!((motion.gyro[0] + 0.573).abs() < 0.001);
    assert!((motion.gyro[2] + 1.146).abs() < 0.001);
}

#[test]
fn rejects_erased_bias() {
    assert_eq!(GyroBias::parse(&[0xFF; 12]), None);
    assert_eq!(GyroBias::parse(&[0x42; 12]), None);
    assert_eq!(GyroBias::parse(&[0; 11]), None);
}
