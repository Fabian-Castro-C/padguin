//! Stands between the kernel and Padguin.
//!
//! What the kernel says goes to Padguin only once understood, and the other way
//! around, so nothing that Padguin writes reaches the kernel as it is.

use std::collections::HashMap;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use padguin_usb::IN;
use padguin_usb::control::{Descriptors, Setup};
use padguin_usb::message::{Event, Order};

use crate::host::Host;
use crate::pacer::Pacer;
use crate::wire::{self, Message, Transfer};

/// Ends well when Padguin leaves, and with an error if the kernel does.
pub fn serve(kernel: UnixStream, padguin: UnixStream, descriptors: &Descriptors) -> io::Result<()> {
    let mut bridge = Bridge {
        host: Host::new(kernel.try_clone()?),
        kernel,
        padguin,
        descriptors,
        pacer: Pacer::default(),
        asked: HashMap::new(),
    };
    while bridge.step()? {}
    Ok(())
}

struct Bridge<'a> {
    host: Host,
    kernel: UnixStream,
    padguin: UnixStream,
    descriptors: &'a Descriptors,
    pacer: Pacer,
    /// Requests that Padguin has not answered yet.
    asked: HashMap<u32, Transfer>,
}

impl Bridge<'_> {
    /// Returns whether to go on.
    fn step(&mut self) -> io::Result<bool> {
        let [kernel, padguin] = self.wait()?;
        if padguin {
            match Order::read(&mut self.padguin) {
                Ok(order) => self.obey(order)?,
                Err(e) if has_left(&e) => return Ok(false),
                Err(e) => return Err(e),
            }
        }
        if kernel {
            match wire::read(&mut self.kernel)? {
                Message::Transfer(transfer) => self.take(transfer)?,
                Message::Cancel { id, target } => {
                    let was_waiting = self.asked.remove(&target).is_some()
                        || self.host.cancel(target)
                        || self.pacer.cancel(target);
                    self.host.send(&wire::cancelled(id, was_waiting))?;
                }
            }
        }
        self.play()?;
        Ok(true)
    }

    /// Waits until someone says something, or a part of a stream ends.
    fn wait(&self) -> io::Result<[bool; 2]> {
        let timeout = self.pacer.next().map_or(PollTimeout::NONE, |at| {
            // Rounds up, so that it has ended when this returns.
            let left = at.saturating_duration_since(Instant::now()) + Duration::from_millis(1);
            PollTimeout::try_from(left).unwrap_or(PollTimeout::MAX)
        });
        let mut fds = [&self.kernel, &self.padguin]
            .map(|socket| PollFd::new(socket.as_fd(), PollFlags::POLLIN));
        poll(&mut fds, timeout)?;
        Ok(fds.map(|fd| fd.any().unwrap_or(true)))
    }

    fn obey(&mut self, order: Order) -> io::Result<()> {
        match order {
            Order::Answer { id, data } => match self.asked.remove(&id) {
                Some(transfer) => self.answer(&transfer, data),
                // The host changed its mind.
                None => Ok(()),
            },
            Order::Update { endpoint, reports } => self.host.update(endpoint, &reports),
            Order::Push { endpoint, message } => self.host.push(endpoint, message),
        }
    }

    fn take(&mut self, transfer: Transfer) -> io::Result<()> {
        let endpoint = transfer.endpoint;
        if transfer.is_stream() {
            let data = transfer.data.clone();
            self.pacer.play(transfer, Instant::now());
            return self.tell(&Event::Received { endpoint, data });
        }
        if endpoint & !IN == 0 {
            return self.control(transfer);
        }
        if endpoint & IN != 0 {
            return self.host.ask(transfer);
        }
        self.host.send(&transfer.answer(&[]))?;
        let data = transfer.data;
        self.tell(&Event::Received { endpoint, data })
    }

    /// What the device is gets its answer here, and never from Padguin.
    fn control(&mut self, transfer: Transfer) -> io::Result<()> {
        let setup = Setup::parse(transfer.setup);
        if setup.is_standard() {
            return self.answer(&transfer, self.descriptors.answer(&setup));
        }
        let request = Event::Request {
            id: transfer.id,
            setup: transfer.setup,
            data: transfer.data.clone(),
        };
        self.asked.insert(transfer.id, transfer);
        self.tell(&request)
    }

    fn play(&mut self) -> io::Result<()> {
        let was_playing = self.pacer.next().is_some();
        for transfer in self.pacer.finished(Instant::now()) {
            self.host.send(&transfer.answer(&[]))?;
        }
        if was_playing && self.pacer.next().is_none() {
            self.tell(&Event::StreamEnded)?;
        }
        Ok(())
    }

    fn answer(&mut self, transfer: &Transfer, data: Option<Vec<u8>>) -> io::Result<()> {
        self.host.send(&match data {
            Some(data) => transfer.answer(&data),
            None => transfer.refuse(),
        })
    }

    fn tell(&mut self, event: &Event) -> io::Result<()> {
        event.write(&mut self.padguin)
    }
}

/// Whether Padguin closed its end, maybe with something left to read.
fn has_left(e: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionReset, UnexpectedEof};
    matches!(e.kind(), ConnectionReset | UnexpectedEof)
}

#[cfg(test)]
#[path = "../tests/bridge.rs"]
mod tests;
