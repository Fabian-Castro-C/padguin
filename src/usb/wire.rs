//! The messages that carry USB transfers, as `usbip_protocol.rst` in the kernel's
//! documentation describes them.

use std::io::{self, Read};
use std::time::Duration;

use super::IN;

const SUBMIT: u32 = 1;
const UNLINK: u32 = 2;
const SUBMIT_REPLY: u32 = 3;
const UNLINK_REPLY: u32 = 4;

const HEADER_SIZE: usize = 48;
const PACKET_SIZE: usize = 16;
/// The kernel never goes over these.
const MOST_PACKETS: usize = 1024;
const MOST_DATA: usize = 1 << 20;

const MICROFRAME: Duration = Duration::from_micros(125);

const BROKEN_PIPE: i32 = -32;
const CONNECTION_RESET: i32 = -104;

pub enum Message {
    Transfer(Transfer),
    /// Asks to forget the transfer `target`.
    Cancel {
        id: u32,
        target: u32,
    },
}

/// Something that the host wants to send or receive.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Transfer {
    pub id: u32,
    /// With the bit that tells its direction.
    pub endpoint: u8,
    /// Only means something on endpoint 0.
    pub setup: [u8; 8],
    /// What the host sent.
    pub data: Vec<u8>,
    /// The most that the host can receive.
    pub room: usize,
    /// Streams split their data in packets, each with an offset and a size.
    packets: Vec<(u32, u32)>,
    /// The time between packets.
    interval: Duration,
}

impl Transfer {
    pub fn is_stream(&self) -> bool {
        !self.packets.is_empty()
    }

    /// How long the data of a stream lasts.
    pub fn duration(&self) -> Duration {
        self.interval * self.packets.len() as u32
    }

    /// Says that it went well. `data` is what the host asked for, if anything.
    pub fn answer(&self, data: &[u8]) -> Vec<u8> {
        if self.endpoint & IN == 0 {
            return self.reply(0, self.data.len(), &[]);
        }
        let data = &data[..data.len().min(self.room)];
        self.reply(0, data.len(), data)
    }

    pub fn refuse(&self) -> Vec<u8> {
        self.reply(BROKEN_PIPE, 0, &[])
    }

    fn reply(&self, status: i32, size: usize, data: &[u8]) -> Vec<u8> {
        let count = self.packets.len() as u32;
        let fields = [status as u32, size as u32, 0, count, 0];
        let mut message = header(SUBMIT_REPLY, self.id, &fields);
        message.extend(data);
        for &(offset, size) in &self.packets {
            message.extend([offset, size, size, 0].map(u32::to_be_bytes).as_flattened());
        }
        message
    }
}

pub fn cancelled(id: u32, was_waiting: bool) -> Vec<u8> {
    let status = if was_waiting { CONNECTION_RESET } else { 0 };
    header(UNLINK_REPLY, id, &[status as u32])
}

fn header(kind: u32, id: u32, fields: &[u32]) -> Vec<u8> {
    // The device, direction and endpoint only matter in the other direction.
    let start = [kind, id, 0, 0, 0];
    let words = start.iter().chain(fields);
    let mut message: Vec<u8> = words.flat_map(|word| word.to_be_bytes()).collect();
    message.resize(HEADER_SIZE, 0);
    message
}

pub fn read(source: &mut impl Read) -> io::Result<Message> {
    let mut header = [0; HEADER_SIZE];
    source.read_exact(&mut header)?;
    let (words, _) = header.as_chunks();
    let word = |i: usize| u32::from_be_bytes(words[i]);
    let id = word(1);
    match word(0) {
        SUBMIT => {}
        UNLINK => {
            let target = word(5);
            return Ok(Message::Cancel { id, target });
        }
        _ => return Err(invalid("unknown message")),
    }

    let is_in = word(3) != 0;
    let size = word(6) as usize;
    // Transfers that are not a stream may say -1.
    let count = usize::try_from(word(8) as i32).unwrap_or(0);
    if size > MOST_DATA || count > MOST_PACKETS {
        return Err(invalid("transfer too long"));
    }
    let mut data = vec![0; if is_in { 0 } else { size }];
    source.read_exact(&mut data)?;
    let mut packets = vec![0; count * PACKET_SIZE];
    source.read_exact(&mut packets)?;
    let (packets, _) = packets.as_chunks::<PACKET_SIZE>();
    let packet = |p: &[u8; PACKET_SIZE]| {
        let (words, _) = p.as_chunks();
        (u32::from_be_bytes(words[0]), u32::from_be_bytes(words[1]))
    };

    let [.., a, b, c, d, e, f, g, h] = header;
    Ok(Message::Transfer(Transfer {
        id,
        endpoint: word(4) as u8 & !IN | if is_in { IN } else { 0 },
        setup: [a, b, c, d, e, f, g, h],
        data,
        room: size,
        packets: packets.iter().map(packet).collect(),
        interval: MICROFRAME * word(9),
    }))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
#[path = "../../tests/usb/wire.rs"]
mod tests;
