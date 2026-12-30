//! HCI commands to start and cancel a connection.

const COMMAND_PACKET: u8 = 0x01;
const CREATE_CONNECTION: u16 = 0x200D;
const CREATE_CONNECTION_CANCEL: u16 = 0x200E;
const EXTENDED_CREATE_CONNECTION: u16 = 0x2043;

/// The adapter's real address, which paired controllers expect.
const OWN_PUBLIC_ADDRESS: u8 = 0x00;
const NO_ACCEPT_LIST: u8 = 0x00;
const PHY_1M: u8 = 0x01;

/// Listen for the controller all the time, in units of 0.625 ms.
const SCAN: u16 = 0x0060;
/// 7.5 ms, the shortest interval in the standard, in units of 1.25 ms.
const INTERVAL: u16 = 6;
const LATENCY: u16 = 0;
/// 2 s without hearing from the peer ends the link, in units of 10 ms.
/// The console uses the same value.
const SUPERVISION_TIMEOUT: u16 = 200;
const EVENT_LENGTH: u16 = 0;

pub struct Request {
    pub opcode: u16,
    pub packet: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Peer {
    /// Little-endian, as sent over HCI.
    pub address: [u8; 6],
    random: bool,
}

impl Peer {
    pub fn parse(address: &str, kind: &str) -> Option<Self> {
        let random = match kind {
            "public" => false,
            "random" => true,
            _ => return None,
        };
        let mut bytes = [0; 6];
        let mut parts = address.split(':');
        for byte in bytes.iter_mut().rev() {
            let part = parts.next()?;
            if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            *byte = u8::from_str_radix(part, 16).ok()?;
        }
        parts.next().is_none().then_some(Self {
            address: bytes,
            random,
        })
    }

    pub fn extended_request(&self) -> Request {
        let mut data = vec![NO_ACCEPT_LIST, OWN_PUBLIC_ADDRESS, self.random.into()];
        data.extend(self.address);
        data.push(PHY_1M);
        data.extend(words([SCAN, SCAN]));
        data.extend(timing());
        request(EXTENDED_CREATE_CONNECTION, &data)
    }

    /// For adapters older than Bluetooth 5.
    pub fn legacy_request(&self) -> Request {
        let mut data: Vec<u8> = words([SCAN, SCAN]).collect();
        data.extend([NO_ACCEPT_LIST, self.random.into()]);
        data.extend(self.address);
        data.push(OWN_PUBLIC_ADDRESS);
        data.extend(timing());
        request(CREATE_CONNECTION, &data)
    }
}

pub fn cancel() -> Vec<u8> {
    request(CREATE_CONNECTION_CANCEL, &[]).packet
}

fn timing() -> impl Iterator<Item = u8> {
    words([
        INTERVAL,
        INTERVAL,
        LATENCY,
        SUPERVISION_TIMEOUT,
        EVENT_LENGTH,
        EVENT_LENGTH,
    ])
}

fn words<const N: usize>(values: [u16; N]) -> impl Iterator<Item = u8> {
    values.into_iter().flat_map(u16::to_le_bytes)
}

fn request(opcode: u16, data: &[u8]) -> Request {
    let [lo, hi] = opcode.to_le_bytes();
    let mut packet = vec![COMMAND_PACKET, lo, hi, data.len() as u8];
    packet.extend(data);
    Request { opcode, packet }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer() -> Peer {
        Peer::parse("AA:BB:CC:01:02:03", "public").unwrap()
    }

    #[test]
    fn parses_only_exact_addresses() {
        assert_eq!(peer().address, [0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA]);
        assert!(Peer::parse("AA:BB:CC:01:02:03", "random").unwrap().random);
        for bad in [
            "",
            "AA:BB",
            "AA:BB:CC:01:02:03:04",
            "AA:BB:CC:01:02:+3",
            "A:BB:CC:01:02:03",
        ] {
            assert_eq!(Peer::parse(bad, "public"), None, "{bad}");
        }
        assert_eq!(Peer::parse("AA:BB:CC:01:02:03", "other"), None);
    }

    #[test]
    fn frames_the_extended_request() {
        let request = peer().extended_request();
        let expected = [
            0x01, 0x43, 0x20, 26, 0, 0, 0, 0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA, 1, 0x60, 0, 0x60, 0,
            6, 0, 6, 0, 0, 0, 200, 0, 0, 0, 0, 0,
        ];
        assert_eq!(request.packet, expected);
    }

    #[test]
    fn frames_the_legacy_request() {
        let request = peer().legacy_request();
        let expected = [
            0x01, 0x0D, 0x20, 25, 0x60, 0, 0x60, 0, 0, 0, 0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA, 0, 6,
            0, 6, 0, 0, 0, 200, 0, 0, 0, 0, 0,
        ];
        assert_eq!(request.packet, expected);
    }

    #[test]
    fn frames_the_cancel_request() {
        assert_eq!(cancel(), [0x01, 0x0E, 0x20, 0]);
    }
}
