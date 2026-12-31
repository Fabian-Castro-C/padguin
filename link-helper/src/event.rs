//! Tells from the adapter's events whether the link has opened.

use std::fmt;

const EVENT_PACKET: u8 = 0x04;
const COMMAND_STATUS: u8 = 0x0F;
const LE_META: u8 = 0x3E;

const LE_CONNECTED: u8 = 0x01;
const LE_CONNECTED_ENHANCED: u8 = 0x0A;
const LE_CONNECTED_ENHANCED_V2: u8 = 0x29;

const SUCCESS: u8 = 0x00;
const UNKNOWN_COMMAND: u8 = 0x01;

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    CommandStatus { status: u8, opcode: u16 },
    Connected { status: u8, peer: [u8; 6] },
}

impl Event {
    /// Parses a packet from an HCI socket. Returns `None` for other events.
    pub fn parse(packet: &[u8]) -> Option<Self> {
        let [EVENT_PACKET, code, _, data @ ..] = packet else {
            return None;
        };
        match (*code, data) {
            (COMMAND_STATUS, [status, _, lo, hi, ..]) => Some(Self::CommandStatus {
                status: *status,
                opcode: u16::from_le_bytes([*lo, *hi]),
            }),
            // After the status: connection handle (2), role and address type.
            (LE_META, [kind, status, _, _, _, _, rest @ ..])
                if matches!(
                    *kind,
                    LE_CONNECTED | LE_CONNECTED_ENHANCED | LE_CONNECTED_ENHANCED_V2
                ) =>
            {
                Some(Self::Connected {
                    status: *status,
                    peer: *rest.first_chunk()?,
                })
            }
            _ => None,
        }
    }

    /// What the event means for a request with `opcode` to connect to `peer`.
    pub fn outcome(&self, opcode: u16, peer: [u8; 6]) -> Option<Outcome> {
        match *self {
            Self::CommandStatus { status, opcode: o } if o == opcode => match status {
                SUCCESS => None,
                UNKNOWN_COMMAND => Some(Outcome::UnknownCommand),
                code => Some(Outcome::Refused(code)),
            },
            Self::Connected { status, peer: p } if p == peer => Some(match status {
                SUCCESS => Outcome::Open,
                code => Outcome::Refused(code),
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The link is open, though the peer may still turn out not to answer.
    Open,
    UnknownCommand,
    /// The adapter gave up, with an HCI error code.
    Refused(u8),
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open => write!(f, "the link is open"),
            Self::UnknownCommand => write!(f, "the adapter cannot open Bluetooth LE links"),
            Self::Refused(code) => write!(f, "the adapter could not connect (HCI {code:#04x})"),
        }
    }
}

#[cfg(test)]
#[path = "../tests/event.rs"]
mod tests;
