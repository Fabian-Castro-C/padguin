//! What programs get, byte by byte.

use super::packet;
use crate::controller::State;
use crate::protocol::buttons::Buttons;

/// Buttons go by position, as in the protocol: Y is the one on the left. Each list
/// is a byte, from its highest bit to its lowest.
const FIRST: [Buttons; 8] = [
    Buttons::LEFT,
    Buttons::DOWN,
    Buttons::RIGHT,
    Buttons::UP,
    Buttons::PLUS,
    Buttons::RIGHT_STICK,
    Buttons::LEFT_STICK,
    Buttons::MINUS,
];
const SECOND: [Buttons; 8] = [
    Buttons::Y,
    Buttons::B,
    Buttons::A,
    Buttons::X,
    Buttons::R,
    Buttons::L,
    Buttons::ZR,
    Buttons::ZL,
];

const CONNECTED: u8 = 2;
const FULL_GYROSCOPE: u8 = 2;
const BLUETOOTH: u8 = 2;

/// Says who a player is between runs, so it depends only on the slot.
pub fn address(slot: usize) -> [u8; 6] {
    // The 2 marks it as made up rather than assigned.
    [0x02, 0x53, 0x57, 0x32, 0xFF, slot as u8 + 1]
}

/// Cemu wants the two zeros.
pub fn version() -> [u8; 4] {
    let [low, high] = packet::VERSION.to_le_bytes();
    [low, high, 0, 0]
}

pub fn slot(slot: usize, is_taken: bool) -> [u8; 12] {
    let mut contents = [0; 12];
    // Programs need the number of an empty one too, to know which one it is.
    contents[0] = slot as u8;
    if is_taken {
        contents[1..4].copy_from_slice(&[CONNECTED, FULL_GYROSCOPE, BLUETOOTH]);
        contents[4..10].copy_from_slice(&address(slot));
    }
    contents
}

/// What a player is doing.
pub struct Moment<'a> {
    /// `None` once the player is gone.
    pub state: Option<&'a State>,
    /// Time by the clock of the sensors.
    pub micros: u64,
}

/// `number` counts the messages to this program.
pub fn data(slot: usize, number: u32, moment: &Moment) -> [u8; 80] {
    let nothing = State::default();
    let state = moment.state.unwrap_or(&nothing);
    let is_held = |button: Buttons| state.buttons.contains(button);
    let bits = |list: [Buttons; 8]| {
        let next = |bits, button| bits << 1 | u8::from(is_held(button));
        list.into_iter().fold(0, next)
    };

    let mut contents = [0; 80];
    contents[..12].copy_from_slice(&self::slot(slot, moment.state.is_some()));
    contents[11] = u8::from(moment.state.is_some());
    contents[12..16].copy_from_slice(&number.to_le_bytes());
    contents[16] = bits(FIRST);
    contents[17] = bits(SECOND);
    contents[18] = u8::from(is_held(Buttons::HOME));
    // Pressing the touchpad, as on a PS5 gamepad.
    contents[19] = u8::from(is_held(Buttons::CAPTURE));
    let (left, right) = (state.left_stick, state.right_stick);
    contents[20..24].copy_from_slice(&[left.x, left.y, right.x, right.y].map(stick));
    // The same again, by how hard they are pressed.
    let pressed = FIRST[..4].iter().chain(&SECOND);
    for (byte, &button) in contents[24..36].iter_mut().zip(pressed) {
        *byte = u8::from(is_held(button)) * 0xFF;
    }
    // Nobody touches the touchpad.
    contents[48..56].copy_from_slice(&moment.micros.to_le_bytes());
    let (floats, _) = contents[56..].as_chunks_mut();
    for (float, value) in floats.iter_mut().zip(motion(state)) {
        *float = value.to_le_bytes();
    }
    contents
}

/// Right and up are positive.
fn stick(position: f32) -> u8 {
    (128.0 + position * 127.5).clamp(0.0, 255.0) as u8
}

/// The accelerometer in units of gravity, then pitch, yaw and roll in degrees per
/// second.
///
/// The protocol does not say which way is positive, so this follows what Cemu and
/// Dolphin do: compared with SDL, which has the same axes as [`State`], they expect
/// the opposite of everything but the pitch.
fn motion(state: &State) -> [f32; 6] {
    let [x, y, z] = state.motion.accel;
    let [pitch, yaw, roll] = state.motion.gyro;
    [-x, -y, -z, pitch, -yaw, -roll]
}

#[cfg(test)]
#[path = "../../tests/cemuhook/answer.rs"]
pub(super) mod tests;
