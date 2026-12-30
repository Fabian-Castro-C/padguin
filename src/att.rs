//! Small ATT client: just what is needed to talk to the controllers.

use std::collections::VecDeque;
use std::io;
use std::time::{Duration, Instant};

use crate::l2cap::Socket;
use crate::protocol::u16_at;

const ERROR_RSP: u8 = 0x01;
const MTU_REQ: u8 = 0x02;
const MTU_RSP: u8 = 0x03;
const FIND_INFO_REQ: u8 = 0x04;
const FIND_INFO_RSP: u8 = 0x05;
const READ_BY_TYPE_REQ: u8 = 0x08;
const READ_BY_TYPE_RSP: u8 = 0x09;
const WRITE_REQ: u8 = 0x12;
const WRITE_RSP: u8 = 0x13;
const NOTIFICATION: u8 = 0x1B;
const INDICATION: u8 = 0x1D;
const CONFIRMATION: u8 = 0x1E;
const WRITE_CMD: u8 = 0x52;
const COMMAND_FLAG: u8 = 0x40;

const CHARACTERISTIC: u16 = 0x2803;
const CCCD: u16 = 0x2902;
const ATTRIBUTE_NOT_FOUND: u8 = 0x0A;
const REQUEST_NOT_SUPPORTED: u8 = 0x06;

const MTU: u16 = 247;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

pub struct Characteristic {
    declaration: u16,
    pub value: u16,
    uuid: Vec<u8>,
}

pub struct Notification {
    pub handle: u16,
    pub data: Vec<u8>,
    pub at: Instant,
}

pub struct Client {
    socket: Socket,
    /// Notifications that arrived while waiting for a response.
    pending: VecDeque<Notification>,
}

impl Client {
    pub fn new(socket: Socket) -> io::Result<Self> {
        let mut client = Self {
            socket,
            pending: VecDeque::new(),
        };
        let [lo, hi] = MTU.to_le_bytes();
        client.request(&[MTU_REQ, lo, hi], MTU_RSP)?;
        Ok(client)
    }

    pub fn characteristics(&mut self) -> io::Result<Vec<Characteristic>> {
        let mut found = Vec::new();
        let mut start = 1;
        loop {
            let pdu = range_request(READ_BY_TYPE_REQ, start, 0xFFFF, Some(CHARACTERISTIC));
            let Some(rsp) = self.request(&pdu, READ_BY_TYPE_RSP)? else {
                break;
            };
            let page = parse_characteristics(&rsp);
            let Some(last) = page.last().map(|c| c.declaration) else {
                break;
            };
            found.extend(page);
            // A handle that does not advance would loop forever.
            if last < start || last == 0xFFFF {
                break;
            }
            start = last + 1;
        }
        Ok(found)
    }

    /// Turns on notifications for a characteristic.
    pub fn subscribe(&mut self, all: &[Characteristic], value: u16) -> io::Result<()> {
        let end = all
            .iter()
            .map(|c| c.declaration)
            .filter(|&d| d > value)
            .min()
            .map_or(0xFFFF, |next| next - 1);
        let cccd = self
            .find_cccd(value, end)?
            .ok_or_else(|| invalid("characteristic cannot notify"))?;
        let [lo, hi] = cccd.to_le_bytes();
        self.request(&[WRITE_REQ, lo, hi, 1, 0], WRITE_RSP)?;
        Ok(())
    }

    fn find_cccd(&mut self, value: u16, end: u16) -> io::Result<Option<u16>> {
        let mut start = value;
        while start < end {
            let pdu = range_request(FIND_INFO_REQ, start + 1, end, None);
            let Some(rsp) = self.request(&pdu, FIND_INFO_RSP)? else {
                break;
            };
            let entry = if rsp.get(1) == Some(&1) { 4 } else { 18 };
            let mut last = 0;
            for item in rsp.get(2..).unwrap_or_default().chunks_exact(entry) {
                last = u16_at(item, 0).unwrap_or(0);
                if entry == 4 && u16_at(item, 2) == Some(CCCD) {
                    return Ok(Some(last));
                }
            }
            if last <= start {
                break;
            }
            start = last;
        }
        Ok(None)
    }

    pub fn write_command(&self, handle: u16, data: &[u8]) -> io::Result<()> {
        let mut pdu = vec![WRITE_CMD];
        pdu.extend(handle.to_le_bytes());
        pdu.extend(data);
        self.socket.send(&pdu)
    }

    pub fn next_notification(&mut self, deadline: Instant) -> io::Result<Notification> {
        loop {
            if let Some(notification) = self.pending.pop_front() {
                return Ok(notification);
            }
            self.receive(deadline)?;
        }
    }

    /// Sends a request. Returns `None` if the peer says "attribute not found".
    fn request(&mut self, pdu: &[u8], expected: u8) -> io::Result<Option<Vec<u8>>> {
        self.socket.send(pdu)?;
        let deadline = Instant::now() + REQUEST_TIMEOUT;
        loop {
            let Some(rsp) = self.receive(deadline)? else {
                continue;
            };
            if rsp[0] == expected {
                return Ok(Some(rsp));
            }
            if rsp[0] == ERROR_RSP && rsp.get(1) == Some(&pdu[0]) {
                return match rsp.get(4) {
                    Some(&ATTRIBUTE_NOT_FOUND) => Ok(None),
                    code => Err(invalid(&format!(
                        "ATT request {:#04x} failed: {code:?}",
                        pdu[0]
                    ))),
                };
            }
        }
    }

    /// Handles one packet and returns it if it is a response.
    fn receive(&mut self, deadline: Instant) -> io::Result<Option<Vec<u8>>> {
        let mut buf = [0; 512];
        let n = self.socket.recv(&mut buf, deadline)?;
        let at = Instant::now();
        let pdu = &buf[..n];
        match pdu[0] {
            opcode @ (NOTIFICATION | INDICATION) => {
                if opcode == INDICATION {
                    self.socket.send(&[CONFIRMATION])?;
                }
                if let Some(handle) = u16_at(pdu, 1) {
                    self.pending.push_back(Notification {
                        handle,
                        data: pdu[3..].to_vec(),
                        at,
                    });
                }
                Ok(None)
            }
            MTU_REQ => {
                let [lo, hi] = MTU.to_le_bytes();
                self.socket.send(&[MTU_RSP, lo, hi])?;
                Ok(None)
            }
            // Responses have odd opcodes.
            opcode if opcode & 1 == 1 => Ok(Some(pdu.to_vec())),
            // We serve no attributes, but the peer must still get an answer.
            opcode if opcode & COMMAND_FLAG == 0 && opcode != CONFIRMATION => {
                self.socket
                    .send(&[ERROR_RSP, opcode, 0, 0, REQUEST_NOT_SUPPORTED])?;
                Ok(None)
            }
            _ => Ok(None),
        }
    }
}

pub fn find(all: &[Characteristic], uuid: &[u8; 16]) -> io::Result<u16> {
    all.iter()
        .find(|c| c.uuid == uuid)
        .map(|c| c.value)
        .ok_or_else(|| invalid("the controller lacks an expected characteristic"))
}

fn range_request(opcode: u8, start: u16, end: u16, kind: Option<u16>) -> Vec<u8> {
    let mut pdu = vec![opcode];
    pdu.extend(start.to_le_bytes());
    pdu.extend(end.to_le_bytes());
    pdu.extend(kind.into_iter().flat_map(u16::to_le_bytes));
    pdu
}

fn parse_characteristics(rsp: &[u8]) -> Vec<Characteristic> {
    let entry = rsp.get(1).map_or(0, |&n| usize::from(n));
    if entry < 7 {
        return Vec::new();
    }
    rsp[2..]
        .chunks_exact(entry)
        .filter_map(|item| {
            Some(Characteristic {
                declaration: u16_at(item, 0)?,
                value: u16_at(item, 3)?,
                uuid: item[5..].to_vec(),
            })
        })
        .collect()
}

pub fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_characteristic_page() {
        let mut rsp = vec![READ_BY_TYPE_RSP, 21, 0x09, 0x00, 0x10, 0x0A, 0x00];
        rsp.extend([7; 16]);
        let page = parse_characteristics(&rsp);
        assert_eq!(page.len(), 1);
        assert_eq!((page[0].declaration, page[0].value), (9, 10));
        assert_eq!(find(&page, &[7; 16]).unwrap(), 10);
        assert!(find(&page, &[8; 16]).is_err());
    }

    #[test]
    fn ignores_malformed_pages() {
        assert!(parse_characteristics(&[READ_BY_TYPE_RSP]).is_empty());
        assert!(parse_characteristics(&[READ_BY_TYPE_RSP, 0, 1, 2]).is_empty());
    }
}
