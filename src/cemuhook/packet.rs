//! The envelope of every message: who it is from, how long it is and a checksum.

use std::ops::Range;

/// The only version there is.
pub const VERSION: u16 = 1001;

const FROM_CLIENT: &[u8] = b"DSUC";
const FROM_SERVER: &[u8] = b"DSUS";
const HEADER: usize = 16;
const CHECKSUM: Range<usize> = 8..12;

/// Reads a message from a program: its kind and its contents. Returns `None` if it
/// is damaged or not of this protocol.
pub fn open(bytes: &[u8]) -> Option<(u32, &[u8])> {
    let header = bytes.first_chunk::<HEADER>()?;
    let version = u16::from_le_bytes([header[4], header[5]]);
    let size = u16::from_le_bytes([header[6], header[7]]);
    // Whatever comes after is not part of the message.
    let packet = bytes.get(..HEADER + usize::from(size))?;
    let is_valid = packet.starts_with(FROM_CLIENT)
        && version <= VERSION
        && packet[CHECKSUM] == checksum(packet).to_le_bytes();
    let (kind, contents) = packet[HEADER..].split_first_chunk()?;
    is_valid.then(|| (u32::from_le_bytes(*kind), contents))
}

/// Prepares a message for a program. `sender` tells this server from others.
pub fn seal(sender: u32, kind: u32, contents: &[u8]) -> Vec<u8> {
    let size = (size_of_val(&kind) + contents.len()) as u16;
    let mut packet = [
        FROM_SERVER,
        &VERSION.to_le_bytes(),
        &size.to_le_bytes(),
        &[0; 4],
        &sender.to_le_bytes(),
        &kind.to_le_bytes(),
        contents,
    ]
    .concat();
    let checksum = checksum(&packet);
    packet[CHECKSUM].copy_from_slice(&checksum.to_le_bytes());
    packet
}

/// Counts the place of the checksum itself as zeros.
fn checksum(packet: &[u8]) -> u32 {
    let bytes = packet.iter().enumerate();
    crc32(bytes.map(|(i, &byte)| if CHECKSUM.contains(&i) { 0 } else { byte }))
}

/// The same one as in zip files. Messages are too short to need a faster way.
fn crc32(bytes: impl Iterator<Item = u8>) -> u32 {
    let shift = |crc: u32, _| (crc >> 1) ^ (0xEDB8_8320 * (crc & 1));
    !bytes.fold(!0, |crc, byte| (0..8).fold(crc ^ u32::from(byte), shift))
}

#[cfg(test)]
#[path = "../../tests/cemuhook/packet.rs"]
pub(super) mod tests;
