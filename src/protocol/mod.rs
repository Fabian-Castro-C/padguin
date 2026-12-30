//! Switch 2 controller protocol: what the bytes mean.
//!
//! Nothing here does I/O, so all of it can be tested without hardware.

pub mod advertisement;
pub mod buttons;
pub mod calibration;
pub mod command;
pub mod report;
pub mod vibration;

/// 128-bit characteristic UUIDs, in the little-endian order ATT uses.
pub const UUID_INPUT: [u8; 16] = uuid(0xab7de9be_89fe_49ad_828f_118f09df7fd2);
pub const UUID_COMMAND: [u8; 16] = uuid(0x649d4ac9_8eb7_4e6c_af44_1ea54fe5f005);
pub const UUID_RESPONSE: [u8; 16] = uuid(0xc765a961_d9d8_4d36_a20a_5315b111836a);

const fn uuid(value: u128) -> [u8; 16] {
    value.to_le_bytes()
}

pub fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// Unpacks two 12-bit values from three bytes.
fn pair_of_u12(b: [u8; 3]) -> (u16, u16) {
    let [b0, b1, b2] = b.map(u16::from);
    (b0 | (b1 & 0x0F) << 8, b1 >> 4 | b2 << 4)
}

/// Reads a packed 12-bit pair at `offset`.
fn u12_pair_at(data: &[u8], offset: usize) -> Option<(u16, u16)> {
    let bytes = data.get(offset..offset + 3)?;
    Some(pair_of_u12([bytes[0], bytes[1], bytes[2]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_are_little_endian() {
        assert_eq!(UUID_INPUT[0], 0xd2);
        assert_eq!(UUID_INPUT[15], 0xab);
    }

    #[test]
    fn unpacks_12_bit_pairs() {
        assert_eq!(pair_of_u12([0x23, 0x61, 0x45]), (0x123, 0x456));
        assert_eq!(u12_pair_at(&[0; 3], 1), None);
    }
}
