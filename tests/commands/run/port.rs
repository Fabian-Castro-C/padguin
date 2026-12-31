use std::net::UdpSocket;

use super::*;

#[test]
fn opens_as_soon_as_the_other_program_ends() {
    let other = UdpSocket::bind("127.0.0.1:0").unwrap();
    let number = other.local_addr().unwrap().port();
    let settings = Settings {
        enabled: true,
        port: i64::from(number).try_into().unwrap(),
    };
    let mut port = Port::new(Cemuhook::default());
    let start = Instant::now();
    assert!(port.configure(settings, start).unwrap().contains("cannot"));
    assert_eq!(port.state(), Emulators::Blocked(number));
    // Says it only once, however often it tries.
    assert_eq!(port.retry(start + RETRY_EVERY), None);
    drop(other);
    assert_eq!(port.retry(start + RETRY_EVERY), None);
    assert_eq!(port.state(), Emulators::Blocked(number));
    let news = port.retry(start + 2 * RETRY_EVERY).unwrap();
    assert!(news.contains("can read"));
    assert_eq!(port.state(), Emulators::Ready(number));
    assert_eq!(port.retry(start + 9 * RETRY_EVERY), None);
}

#[test]
fn does_not_try_while_it_is_off() {
    let other = UdpSocket::bind("127.0.0.1:0").unwrap();
    let on = Settings {
        enabled: true,
        port: i64::from(other.local_addr().unwrap().port())
            .try_into()
            .unwrap(),
    };
    let off = Settings {
        enabled: false,
        ..on
    };
    let mut port = Port::new(Cemuhook::default());
    let now = Instant::now();
    port.configure(on, now);
    assert_eq!(port.configure(off, now), None);
    assert_eq!(port.retry(now + RETRY_EVERY), None);
    assert_eq!(port.state(), Emulators::Off);
}
