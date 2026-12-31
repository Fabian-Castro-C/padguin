//! Opens a fast Bluetooth LE link to one controller, then exits.
//!
//! This is the only part of Padguin with a privilege (`CAP_NET_RAW`), so it does
//! one thing and has no dependencies beyond `libc`. It exists because the kernel
//! decides two things for the whole adapter that a controller needs its own way:
//!
//! - With address privacy on, Linux connects from a random address. A paired
//!   controller only answers the address it was paired with.
//! - Linux asks for 30 to 50 ms between packets, which is too slow for games.
//!
//! The kernel adopts the new link, and Padguin then uses it without privileges.
//! It exits the moment the link opens, because Padguin must claim it before BlueZ.
#![deny(unsafe_code)]

mod event;
mod request;
mod seat;
mod socket;

use std::io;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use event::{Event, Outcome};
use request::Peer;
use socket::Socket;

const USAGE: &str = "Usage: padguin-link <ADAPTER INDEX> <ADDRESS> <public|random>";
const TIMEOUT: Duration = Duration::from_secs(8);
/// The adapter refuses while it is busy with another connection.
const ATTEMPTS: u32 = 4;
const PAUSE: Duration = Duration::from_millis(50);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let [index, address, kind] = args[..] else {
        return usage();
    };
    let (Ok(index), Some(peer)) = (index.parse(), Peer::parse(address, kind)) else {
        return usage();
    };
    match seat::check().and_then(|()| open_link(index, &peer)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn open_link(index: u16, peer: &Peer) -> io::Result<()> {
    let socket = Socket::open(index)?;
    let deadline = Instant::now() + TIMEOUT;
    let mut extended = true;
    let mut last = io::Error::from(io::ErrorKind::TimedOut);
    for _ in 0..ATTEMPTS {
        match attempt(&socket, peer, extended, deadline)? {
            Outcome::Open => return Ok(()),
            Outcome::UnknownCommand if extended => extended = false,
            outcome => {
                last = io::Error::other(outcome.to_string());
                sleep(PAUSE);
            }
        }
    }
    Err(last)
}

fn attempt(socket: &Socket, peer: &Peer, extended: bool, deadline: Instant) -> io::Result<Outcome> {
    let request = if extended {
        peer.extended_request()
    } else {
        peer.legacy_request()
    };
    socket.send(&request.packet)?;
    let mut buf = [0; 260];
    loop {
        match socket.recv(&mut buf, deadline) {
            Ok(n) => {
                if let Some(outcome) =
                    Event::parse(&buf[..n]).and_then(|e| e.outcome(request.opcode, peer.address))
                {
                    return Ok(outcome);
                }
            }
            Err(e) => {
                // Never leave the adapter trying to connect on its own.
                socket.send(&request::cancel())?;
                return Err(if e.kind() == io::ErrorKind::TimedOut {
                    io::Error::other("the controller did not answer")
                } else {
                    e
                });
            }
        }
    }
}
