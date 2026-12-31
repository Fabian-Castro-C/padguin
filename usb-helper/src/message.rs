//! How Padguin and the helper talk: short messages through a socket.

use std::io::{self, Read, Write};

use crate::hid::Report;

const READY: u8 = 1;
const REQUEST: u8 = 2;
const RECEIVED: u8 = 3;
const STREAM_ENDED: u8 = 4;

const ANSWER: u8 = 5;
const REFUSE: u8 = 6;
const UPDATE: u8 = 7;
const PUSH: u8 = 8;

const HEADER_SIZE: usize = 10;
/// More than any transfer has.
const MOST_DATA: usize = 1 << 21;

/// What the helper tells Padguin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The gamepad is plugged in.
    Ready,
    /// The host asks for something about an interface, or sets it. It waits for an
    /// answer with the same number.
    Request {
        id: u32,
        setup: [u8; 8],
        data: Vec<u8>,
    },
    /// The host sent data.
    Received { endpoint: u8, data: Vec<u8> },
    /// The host stopped streaming, at least for now.
    StreamEnded,
}

/// What Padguin tells the helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    /// `None` refuses the request.
    Answer { id: u32, data: Option<Vec<u8>> },
    /// Leaves reports for the host, instead of any that it has not read.
    Update { endpoint: u8, reports: Vec<Report> },
    /// Leaves a message for the host, after those that it has not read.
    Push { endpoint: u8, message: Vec<u8> },
}

impl Event {
    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Ready => send(to, READY, 0, 0, &[]),
            Self::Request { id, setup, data } => send(to, REQUEST, 0, *id, &[setup, data]),
            Self::Received { endpoint, data } => send(to, RECEIVED, *endpoint, 0, &[data]),
            Self::StreamEnded => send(to, STREAM_ENDED, 0, 0, &[]),
        }
    }

    pub fn read(from: &mut impl Read) -> io::Result<Self> {
        let Frame {
            kind,
            endpoint,
            id,
            mut data,
        } = Frame::read(from)?;
        Ok(match kind {
            READY => Self::Ready,
            REQUEST => {
                let setup = *data.first_chunk().ok_or_else(invalid)?;
                data.drain(..setup.len());
                Self::Request { id, setup, data }
            }
            RECEIVED => Self::Received { endpoint, data },
            STREAM_ENDED => Self::StreamEnded,
            _ => return Err(invalid()),
        })
    }
}

impl Order {
    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Answer { id, data: None } => send(to, REFUSE, 0, *id, &[]),
            Self::Answer { id, data: Some(d) } => send(to, ANSWER, 0, *id, &[d]),
            Self::Update { endpoint, reports } => {
                send(to, UPDATE, *endpoint, 0, &[reports.as_flattened()])
            }
            Self::Push { endpoint, message } => send(to, PUSH, *endpoint, 0, &[message]),
        }
    }

    pub fn read(from: &mut impl Read) -> io::Result<Self> {
        let Frame {
            kind,
            endpoint,
            id,
            data,
        } = Frame::read(from)?;
        Ok(match kind {
            ANSWER => Self::Answer {
                id,
                data: Some(data),
            },
            REFUSE => Self::Answer { id, data: None },
            UPDATE => {
                let (reports, []) = data.as_chunks() else {
                    return Err(invalid());
                };
                let reports = reports.to_vec();
                Self::Update { endpoint, reports }
            }
            PUSH => Self::Push {
                endpoint,
                message: data,
            },
            _ => return Err(invalid()),
        })
    }
}

/// Any message: its kind, an endpoint, a number and the size of the data, then the
/// data.
struct Frame {
    kind: u8,
    endpoint: u8,
    id: u32,
    data: Vec<u8>,
}

impl Frame {
    fn read(from: &mut impl Read) -> io::Result<Self> {
        let mut header = [0; HEADER_SIZE];
        from.read_exact(&mut header)?;
        let [kind, endpoint, a, b, c, d, size @ ..] = header;
        let size = u32::from_le_bytes(size) as usize;
        if size > MOST_DATA {
            return Err(invalid());
        }
        let mut data = vec![0; size];
        from.read_exact(&mut data)?;
        Ok(Self {
            kind,
            endpoint,
            id: u32::from_le_bytes([a, b, c, d]),
            data,
        })
    }
}

/// Writes it in one go, so that messages from two threads never mix.
fn send(to: &mut impl Write, kind: u8, endpoint: u8, id: u32, data: &[&[u8]]) -> io::Result<()> {
    let data = data.concat();
    let size = (data.len() as u32).to_le_bytes();
    let message = [&[kind, endpoint][..], &id.to_le_bytes(), &size, &data].concat();
    to.write_all(&message)
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "unknown message")
}

#[cfg(test)]
#[path = "../tests/message.rs"]
mod tests;
