use super::*;

/// Factory data from a real Pro Controller 2.
const FACTORY: [u8; 9] = [0xB3, 0x67, 0x83, 0x2E, 0x66, 0x5E, 0x3A, 0x06, 0x5F];

fn factory() -> StickCalibration {
    StickCalibration::parse(&FACTORY).unwrap()
}

fn assert_close(stick: Stick, x: f32, y: f32) {
    let close = (stick.x - x).abs() < 0.001 && (stick.y - y).abs() < 0.001;
    assert!(close, "{stick:?} is not ({x}, {y})");
}

#[test]
fn parses_factory_data() {
    let expected = StickCalibration {
        center: (1971, 2102),
        above: (1582, 1510),
        below: (1594, 1520),
    };
    assert_eq!(factory(), expected);
}

#[test]
fn rejects_erased_empty_and_short_data() {
    assert_eq!(StickCalibration::parse(&[0xFF; 9]), None);
    assert_eq!(StickCalibration::parse(&[0; 9]), None);
    assert_eq!(StickCalibration::parse(&FACTORY[..8]), None);
}

#[test]
fn reaches_every_extreme() {
    let c = factory();
    assert_close(c.apply((1971, 2102)), 0.0, 0.0);
    assert_close(c.apply((1971 + 1582, 2102)), 1.0, 0.0);
    assert_close(c.apply((1971 - 1594, 2102)), -1.0, 0.0);
    assert_close(c.apply((1971, 2102 + 1510)), 0.0, 1.0);
    assert_close(c.apply((1971, 2102 - 1520)), 0.0, -1.0);
    assert_close(c.apply((4095, 4095)), 1.0, 1.0);
    assert_close(c.apply((0, 0)), -1.0, -1.0);
}

#[test]
fn ignores_small_drift_and_starts_from_zero() {
    let c = StickCalibration::default();
    assert_eq!(c.apply((2048 + 90, 2048 - 60)), Stick::default());
    let just_outside = c.apply((2048 + 125, 2048));
    assert!(just_outside.x > 0.0 && just_outside.x < 0.01);
}
