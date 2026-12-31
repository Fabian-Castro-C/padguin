use super::*;

const HALF: Rumble = Rumble {
    strong: 0x8000,
    weak: 0,
};

#[test]
fn packs_waves_like_the_console() {
    // Captured from a console talking to a Pro Controller 2.
    assert_eq!(
        pack([(0x181, 0), (0x1E1, 0)]),
        [0x81, 0x01, 0x10, 0x1E, 0x00]
    );
    assert_eq!(pack([(0, 0x3FF), (0, 0)]), [0x00, 0xFC, 0x0F, 0x00, 0x00]);
    assert_eq!(pack([(0, 0), (0, 0x3FF)]), [0x00, 0x00, 0x00, 0xC0, 0xFF]);
}

#[test]
fn never_exceeds_the_safe_amplitude() {
    let full = sample(Rumble {
        strong: u16::MAX,
        weak: u16::MAX,
    });
    assert_eq!(full, pack([(WEAK_FREQUENCY, 453), (STRONG_FREQUENCY, 453)]));
}

#[test]
fn repeats_while_rumbling_and_stops_once() {
    let start = Instant::now();
    let after = |ms| start + Duration::from_millis(ms);
    let mut vibrator = Vibrator::new(Model::ProController);
    assert_eq!(vibrator.next_packet(start), None);

    vibrator.set(HALF.into());
    assert!(vibrator.next_packet(start).is_some());
    assert_eq!(vibrator.next_packet(after(7)), None);
    assert!(vibrator.next_packet(after(15)).is_some());

    // A change does not wait for its turn.
    vibrator.set(Vibration::NONE);
    assert!(vibrator.next_packet(after(16)).is_some());
    assert_eq!(vibrator.next_packet(after(99)), None);
}

#[test]
fn feeds_every_actuator() {
    let packet = |model| {
        let mut vibrator = Vibrator::new(model);
        vibrator.set(HALF.into());
        vibrator.next_packet(Instant::now());
        vibrator.set(Rumble { strong: 1, weak: 1 }.into());
        vibrator.next_packet(Instant::now()).unwrap()
    };
    let (pro, joycon) = (packet(Model::ProController), packet(Model::JoyConLeft));
    assert_eq!((pro.len(), joycon.len()), (PACKET_SIZE, PACKET_SIZE));
    assert_eq!((pro[0], pro[1], pro[17]), (0, 0x51, 0x51));
    assert_eq!(pro[1..17], pro[17..33]);
    assert_eq!(joycon[1..17], pro[1..17]);
    assert_eq!(joycon[17..], [0; 25]);
}

#[test]
fn each_side_goes_to_its_actuator() {
    let vibration = Vibration {
        left: HALF,
        right: Rumble::NONE,
    };
    let packet = |model| {
        let mut vibrator = Vibrator::new(model);
        vibrator.set(vibration);
        vibrator.next_packet(Instant::now())
    };
    let (left, right) = (sample(HALF), sample(Rumble::NONE));
    let pro = packet(Model::ProController).unwrap();
    assert_eq!((&pro[2..7], &pro[18..23]), (&left[..], &right[..]));
    assert_eq!(packet(Model::JoyConLeft).unwrap()[2..7], left);
    assert_eq!(packet(Model::JoyConRight), None);
}
