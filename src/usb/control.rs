//! The requests that every USB device answers.

const GET_STATUS: u8 = 0;
const CLEAR_FEATURE: u8 = 1;
const SET_FEATURE: u8 = 3;
const GET_DESCRIPTOR: u8 = 6;
const GET_CONFIGURATION: u8 = 8;
const SET_CONFIGURATION: u8 = 9;
const GET_INTERFACE: u8 = 10;
const SET_INTERFACE: u8 = 11;

const DEVICE: u8 = 1;
const CONFIGURATION: u8 = 2;
const STRING: u8 = 3;
const HID_REPORT: u8 = 0x22;

const ENGLISH: [u8; 2] = [0x09, 0x04];

/// What the host wants, on endpoint 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    /// Direction, type and recipient.
    pub kind: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
}

impl Setup {
    pub fn parse([kind, request, a, b, c, d, _, _]: [u8; 8]) -> Self {
        Self {
            kind,
            request,
            value: u16::from_le_bytes([a, b]),
            index: u16::from_le_bytes([c, d]),
        }
    }

    pub fn is_standard(&self) -> bool {
        self.kind & 0x60 == 0
    }
}

/// How a device introduces itself.
pub struct Descriptors {
    pub device: Vec<u8>,
    pub configuration: Vec<u8>,
    /// The first one has number 1.
    pub strings: Vec<String>,
    /// Describes the reports of its HID interface.
    pub report: &'static [u8],
}

impl Descriptors {
    /// Answers a standard request. `None` refuses it.
    pub fn answer(&self, setup: &Setup) -> Option<Vec<u8>> {
        match setup.request {
            GET_STATUS => Some(vec![0, 0]),
            GET_CONFIGURATION => Some(vec![1]),
            GET_INTERFACE => Some(vec![0]),
            CLEAR_FEATURE | SET_FEATURE | SET_CONFIGURATION | SET_INTERFACE => Some(Vec::new()),
            GET_DESCRIPTOR => {
                let [number, kind] = setup.value.to_le_bytes();
                self.descriptor(kind, number)
            }
            _ => None,
        }
    }

    fn descriptor(&self, kind: u8, number: u8) -> Option<Vec<u8>> {
        match (kind, number) {
            (DEVICE, _) => Some(self.device.clone()),
            (CONFIGURATION, _) => Some(self.configuration.clone()),
            (HID_REPORT, _) => Some(self.report.to_vec()),
            // Number 0 lists the languages.
            (STRING, 0) => Some(string(&ENGLISH)),
            (STRING, _) => {
                let text = self.strings.get(usize::from(number) - 1)?;
                let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
                Some(string(&bytes))
            }
            _ => None,
        }
    }
}

fn string(bytes: &[u8]) -> Vec<u8> {
    [&[bytes.len() as u8 + 2, STRING][..], bytes].concat()
}

/// Describes a device with one configuration.
///
/// `ids` are vendor, product and version. `strings` are the numbers of the maker,
/// the product and the serial number.
pub fn device(class: [u8; 3], ids: [u16; 3], strings: [u8; 3]) -> Vec<u8> {
    let start = [18, DEVICE, 0x00, 0x02, class[0], class[1], class[2], 64];
    let ids = ids.map(u16::to_le_bytes);
    [&start[..], ids.as_flattened(), &strings, &[1]].concat()
}

/// Starts a configuration with the size of everything in it.
pub fn configuration(interfaces: u8, rest: &[&[u8]]) -> Vec<u8> {
    let rest = rest.concat();
    let [low, high] = (rest.len() as u16 + 9).to_le_bytes();
    // Powers itself, and may use 500 mA.
    let start = [9, CONFIGURATION, low, high, interfaces, 1, 0, 0xC0, 0xFA];
    [&start[..], &rest].concat()
}

#[cfg(test)]
#[path = "../../tests/usb/control.rs"]
mod tests;
