use super::*;

#[test]
fn frames_a_memory_read_like_the_console() {
    assert_eq!(
        Command::read_memory(0x13000, 0x40).encode(),
        [
            0x02, 0x91, 0x01, 0x04, 0, 8, 0, 0, 0x40, 0x7e, 0, 0, 0x00, 0x30, 0x01, 0x00
        ]
    );
}

#[test]
fn frames_pairing_like_the_console() {
    let host = [0x48, 0xf1, 0xeb, 0x3a, 0xeb, 0x81];
    let steps = Command::pairing(host, [7; 16], [9; 16]).map(|c| c.encode());
    assert_eq!(
        steps[0][..10],
        [0x15, 0x91, 0x01, 0x01, 0, 0x0e, 0, 0, 0, 2]
    );
    assert_eq!(steps[0][10..16], [0x81, 0xeb, 0x3a, 0xeb, 0xf1, 0x48]);
    assert_eq!(steps[1][..9], [0x15, 0x91, 0x01, 0x04, 0, 0x11, 0, 0, 0]);
    assert_eq!(steps[2][..9], [0x15, 0x91, 0x01, 0x02, 0, 0x11, 0, 0, 0]);
    assert_eq!(steps[3], [0x15, 0x91, 0x01, 0x03, 0, 1, 0, 0, 0]);
}

#[test]
fn shows_player_numbers() {
    let pattern = |number| Command::show_player(number).data[0];
    assert_eq!([1, 2, 4].map(pattern), [0b0001, 0b0011, 0b1111]);
    assert_eq!(pattern(9), pattern(1));
}

#[test]
fn matches_only_its_own_response() {
    let packet = [0x0c, 0x01, 0x01, 0x02, 0x10, 0x78, 0, 0, 0xAB];
    assert_eq!(
        Command::init_features(3).response(&packet),
        Some(&[0xAB][..])
    );
    assert_eq!(Command::enable_features(3).response(&packet), None);
    assert_eq!(Command::init_features(3).response(&packet[..7]), None);
}

#[test]
fn checks_memory_responses() {
    let response = [2, 0, 0, 0, 0xA8, 0x30, 0x01, 0x00, 0xB3, 0x67];
    assert_eq!(
        memory_contents(&response, 0x130A8, 2),
        Some(&[0xB3, 0x67][..])
    );
    assert_eq!(memory_contents(&response, 0x130E8, 2), None);
    assert_eq!(memory_contents(&response[..9], 0x130A8, 2), None);
}
