//! Plugs in one virtual USB gamepad, and stays until Padguin does not need it.
//!
//! Whoever plugs in a virtual USB device decides what it is: a keyboard, a disk or
//! anything else that Linux has a driver for. That is too much to give to every
//! program, so only this one may do it. It introduces the device itself, always as
//! one of the gamepads in `model`, and lets Padguin fill in the rest: what is
//! pressed, how it moves and what a driver asks about it.
//!
//! Its privilege is the group `padguin`, which owns nothing but the file that
//! plugs in devices. It gives it up before it listens to anyone.
#![forbid(unsafe_code)]

mod bridge;
mod host;
mod pacer;
mod port;
mod privilege;
#[path = "../../link-helper/src/seat.rs"]
mod seat;
mod wire;

use std::io::{self, stdin};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

use padguin_usb::message::Event;
use padguin_usb::model::Model;

const USAGE: &str = "Usage: padguin-usb <check|dualsense|switch2>
Padguin runs it, with a socket as its input.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check"] => seat::check().and_then(|()| port::open().map(drop)),
        [name] if let Some(model) = Model::parse(name) => run(model),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(model: Model) -> io::Result<()> {
    seat::check()?;
    let padguin = UnixStream::from(stdin().as_fd().try_clone_to_owned()?);
    let (ours, kernels) = UnixStream::pair()?;
    let attached = port::attach(&kernels);
    privilege::give_up()?;
    attached?;
    drop(kernels);
    Event::Ready.write(&mut &padguin)?;
    bridge::serve(ours, padguin, &model.descriptors())
}
