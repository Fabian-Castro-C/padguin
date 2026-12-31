use super::*;

/// What the kernel sends: the header, then whatever follows it.
fn submit(is_in: bool, endpoint: u32, size: u32, count: u32, rest: &[u8]) -> Vec<u8> {
    let words = [SUBMIT, 7, 1, is_in.into(), endpoint, 0, size, 0, count, 8];
    let mut message: Vec<u8> = words.iter().flat_map(|w| w.to_be_bytes()).collect();
    message.extend([0x80, 6, 0, 1, 0, 0, 18, 0]);
    message.extend(rest);
    message
}

fn transfer(message: &[u8]) -> Transfer {
    match read(&mut &message[..]).unwrap() {
        Message::Transfer(transfer) => transfer,
        Message::Cancel { .. } => panic!("not a transfer"),
    }
}

fn words(message: &[u8]) -> Vec<u32> {
    let (words, _) = message.as_chunks();
    words.iter().map(|w| u32::from_be_bytes(*w)).collect()
}

#[test]
fn the_host_asks_for_data() {
    // Transfers that are not a stream have -1 packets.
    let transfer = transfer(&submit(true, 0, 18, u32::MAX, &[]));
    assert_eq!((transfer.id, transfer.endpoint), (7, 0x80));
    assert_eq!(transfer.setup, [0x80, 6, 0, 1, 0, 0, 18, 0]);
    assert!(!transfer.is_stream());

    let answer = transfer.answer(&[9; 30]);
    assert_eq!(words(&answer[..HEADER_SIZE])[..7], [3, 7, 0, 0, 0, 0, 18]);
    assert_eq!(answer[HEADER_SIZE..], [9; 18]);
}

#[test]
fn the_host_sends_data() {
    let transfer = transfer(&submit(false, 3, 2, 0, &[5, 6]));
    assert_eq!((transfer.endpoint, &transfer.data[..]), (3, &[5, 6][..]));
    let answer = transfer.answer(&[]);
    assert_eq!(answer.len(), HEADER_SIZE);
    assert_eq!(words(&answer)[5..7], [0, 2]);
}

#[test]
fn streams_come_in_packets() {
    let packets = [[0, 4, 0, 0], [4, 2, 0, 0]].concat();
    let packets = packets.iter().flat_map(|w: &u32| w.to_be_bytes());
    let rest: Vec<u8> = [1, 2, 3, 4, 5, 6].into_iter().chain(packets).collect();
    let transfer = transfer(&submit(false, 1, 6, 2, &rest));
    assert!(transfer.is_stream());
    assert_eq!(transfer.data, [1, 2, 3, 4, 5, 6]);
    assert_eq!(transfer.duration(), Duration::from_millis(2));

    let answer = words(&transfer.answer(&[]));
    assert_eq!(answer[5..10], [0, 6, 0, 2, 0]);
    assert_eq!(answer[12..], [0, 4, 4, 0, 4, 2, 2, 0]);
}

#[test]
fn the_host_changes_its_mind() {
    let words_sent = [UNLINK, 8, 1, 0, 0, 7, 0, 0, 0, 0, 0, 0];
    let message: Vec<u8> = words_sent.iter().flat_map(|w| w.to_be_bytes()).collect();
    let cancel = read(&mut &message[..]).unwrap();
    assert!(matches!(cancel, Message::Cancel { id: 8, target: 7 }));
    assert_eq!(
        words(&cancelled(8, true))[..6],
        [4, 8, 0, 0, 0, -104i32 as u32]
    );
    assert_eq!(cancelled(8, false).len(), HEADER_SIZE);
}

#[test]
fn refuses_nonsense() {
    assert!(read(&mut &[0; HEADER_SIZE][..]).is_err());
    assert!(read(&mut &[0; 5][..]).is_err());
    assert!(read(&mut &submit(false, 1, u32::MAX, 0, &[])[..]).is_err());
    assert!(read(&mut &submit(false, 1, 0, 5000, &[])[..]).is_err());
}
