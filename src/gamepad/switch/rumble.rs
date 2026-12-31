//! Understands the vibration that games send to a Switch 1 controller.

use crate::protocol::vibration::Rumble;

/// Each side has a high and a low frequency, with a strength of their own.
pub fn decode(data: [u8; 8]) -> Rumble {
    let [a, b, c, d, e, f, g, h] = data;
    let sides = [[a, b, c, d], [e, f, g, h]];
    let strongest = |level: fn([u8; 4]) -> u8| {
        let steps = sides.map(level);
        amplitude(steps[0].max(steps[1]))
    };
    Rumble {
        strong: strongest(low),
        weak: strongest(high),
    }
}

fn high([_, strength, _, _]: [u8; 4]) -> u8 {
    strength >> 1
}

fn low([_, _, half, strength]: [u8; 4]) -> u8 {
    (strength.saturating_sub(0x40) << 1) | half >> 7
}

/// The steps get wider as they go up. Follows the table of the kernel's
/// `hid-nintendo.c`, where step 100 is full strength.
fn amplitude(step: u8) -> u16 {
    let x = f32::from(step);
    let share = match step {
        0 => 0.0,
        1..16 => (x / 4.0).exp2() / 119.0,
        16..32 => (x / 16.0).exp2() / 17.0,
        32.. => (x / 32.0).exp2() / 8.7,
    };
    (share.min(1.0) * f32::from(u16::MAX)) as u16
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch/rumble.rs"]
mod tests;
