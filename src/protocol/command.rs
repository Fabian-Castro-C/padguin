//! Requests sent to the controller and how to match their responses.

const REQUEST: u8 = 0x91;
const RESPONSE: u8 = 0x01;
const OVER_BLUETOOTH: u8 = 0x01;
const HEADER: usize = 8;

/// Report buttons and sticks.
pub const FEATURES_BASIC: u8 = 0x03;

/// The soft double click the console plays on connection.
pub const VIBRATION_CONNECTED: u8 = 0x03;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    id: u8,
    subcommand: u8,
    data: Vec<u8>,
}

impl Command {
    fn new(id: u8, subcommand: u8, data: impl Into<Vec<u8>>) -> Self {
        Self {
            id,
            subcommand,
            data: data.into(),
        }
    }

    /// Shows a player number, starting at 1, the way the console does.
    pub fn show_player(number: usize) -> Self {
        // One bit per LED, from left to right.
        const PATTERNS: [u8; 8] = [
            0b0001, 0b0011, 0b0111, 0b1111, 0b1001, 0b0101, 0b1101, 0b0110,
        ];
        let pattern = PATTERNS[number.saturating_sub(1) % PATTERNS.len()];
        Self::new(0x09, 0x07, [pattern, 0, 0, 0])
    }

    pub fn init_features(flags: u8) -> Self {
        Self::new(0x0C, 0x02, [flags, 0, 0, 0])
    }

    pub fn enable_features(flags: u8) -> Self {
        Self::new(0x0C, 0x04, [flags, 0, 0, 0])
    }

    pub fn play_vibration(sample: u8) -> Self {
        Self::new(0x0A, 0x02, [sample, 0, 0, 0])
    }

    pub fn read_memory(address: u32, length: u8) -> Self {
        let mut data = vec![length, 0x7E, 0, 0];
        data.extend(address.to_le_bytes());
        Self::new(0x02, 0x04, data)
    }

    /// The steps that make a controller call `host` from now on.
    ///
    /// This replaces whatever host it was paired with. Both sides derive a link
    /// key from `key`; we never encrypt the link, so nobody has to keep it.
    pub fn pairing(host: [u8; 6], key: [u8; 16], challenge: [u8; 16]) -> [Self; 4] {
        let mut address = host;
        address.reverse();
        let zero_then = |bytes: [u8; 16]| [&[0][..], &bytes].concat();
        [
            Self::new(0x15, 0x01, [&[0, 2][..], &address, &address].concat()),
            Self::new(0x15, 0x04, zero_then(key)),
            Self::new(0x15, 0x02, zero_then(challenge)),
            Self::new(0x15, 0x03, [0]),
        ]
    }

    pub fn encode(&self) -> Vec<u8> {
        let length = self.data.len() as u8;
        let mut packet = vec![
            self.id,
            REQUEST,
            OVER_BLUETOOTH,
            self.subcommand,
            0,
            length,
            0,
            0,
        ];
        packet.extend(&self.data);
        packet
    }

    /// Returns the response data if `packet` answers this command.
    pub fn response<'a>(&self, packet: &'a [u8]) -> Option<&'a [u8]> {
        let answers = packet.len() >= HEADER
            && packet[0] == self.id
            && packet[1] == RESPONSE
            && packet[3] == self.subcommand;
        answers.then(|| &packet[HEADER..])
    }
}

/// Extracts the contents from the response to [`Command::read_memory`].
pub fn memory_contents(response: &[u8], address: u32, length: u8) -> Option<&[u8]> {
    let matches = response.first() == Some(&length) && response.get(4..8)? == address.to_le_bytes();
    let contents = response.get(8..8 + usize::from(length))?;
    matches.then_some(contents)
}

#[cfg(test)]
mod tests {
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
}
