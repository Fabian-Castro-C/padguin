use super::*;

fn power(info: u8) -> Option<Power> {
    Power::parse(&[0x55, info, 0])
}

#[test]
fn reads_the_level_and_the_charger() {
    let full = power(0b0010_0100).unwrap();
    assert_eq!((full.percent(), full.charging), (100, false));
    let charging = power(0b0001_0011).unwrap();
    assert_eq!((charging.percent(), charging.charging), (44, true));
}

#[test]
fn rejects_what_is_not_a_level() {
    assert_eq!(power(0b0010_1000), None);
    assert_eq!(Power::parse(&[0x55]), None);
}

#[test]
fn warns_only_when_it_is_about_to_run_out() {
    let is_low = |info| power(info).unwrap().is_low();
    assert!(is_low(1 << 2));
    assert!(!is_low(1 << 2 | 0b11));
    assert!(!is_low(2 << 2));
}

#[test]
fn survives_the_trip() {
    for info in [0, 0b0010_0100, 0b0001_0010] {
        let power = power(info).unwrap();
        assert_eq!(Power::decode(&power.encode()), Some(power));
    }
    for bad in ["", "10", "unknown", "+"] {
        assert_eq!(Power::decode(bad), None);
    }
}

#[test]
fn reads_real_reports() {
    let pro = [0x87, 0x14, 0, 0, 0, 0xa1, 0x07, 0x84];
    let left = [0x86, 0x18, 0, 0, 0x07, 0xe4, 0x67, 0x84];
    let levels = [&pro, &left].map(|report| Power::parse(report).unwrap().level);
    assert_eq!(levels, [5, 6]);
}
