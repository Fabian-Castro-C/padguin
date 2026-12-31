//! The kernel, seen from the device. It asks for data before there is any.

use std::collections::{HashMap, VecDeque};
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;

use super::hid::Report;
use super::wire::Transfer;

pub struct Host {
    socket: UnixStream,
    /// By endpoint.
    pipes: HashMap<u8, Pipe>,
}

/// One of the ways to the host.
#[derive(Default)]
struct Pipe {
    /// Transfers without an answer yet.
    waiting: VecDeque<Transfer>,
    /// Messages that the host has not asked for yet.
    unread: VecDeque<Vec<u8>>,
}

impl Host {
    pub fn new(socket: UnixStream) -> Self {
        Self {
            socket,
            pipes: HashMap::new(),
        }
    }

    pub fn unplug(&self) {
        // Fails only if it is not connected anymore.
        let _ = self.socket.shutdown(Shutdown::Both);
    }

    /// Sends a message of the USB/IP protocol.
    pub fn send(&mut self, message: &[u8]) -> io::Result<()> {
        self.socket.write_all(message)
    }

    /// Leaves reports for the host, instead of any that it has not read.
    pub fn update(&mut self, endpoint: u8, reports: &[Report]) -> io::Result<()> {
        self.pipes.entry(endpoint).or_default().unread.clear();
        let mut reports = reports.iter();
        reports.try_for_each(|report| self.push(endpoint, report.to_vec()))
    }

    /// Leaves a message for the host, after those that it has not read.
    pub fn push(&mut self, endpoint: u8, message: Vec<u8>) -> io::Result<()> {
        let pipe = self.pipes.entry(endpoint).or_default();
        pipe.unread.push_back(message);
        self.deliver(endpoint)
    }

    /// The host wants to receive something.
    pub fn ask(&mut self, transfer: Transfer) -> io::Result<()> {
        let endpoint = transfer.endpoint;
        let pipe = self.pipes.entry(endpoint).or_default();
        pipe.waiting.push_back(transfer);
        self.deliver(endpoint)
    }

    /// Returns whether the transfer had no answer yet.
    pub fn cancel(&mut self, id: u32) -> bool {
        self.pipes.values_mut().any(|pipe| {
            let found = pipe.waiting.iter().position(|t| t.id == id);
            found.and_then(|i| pipe.waiting.remove(i)).is_some()
        })
    }

    fn deliver(&mut self, endpoint: u8) -> io::Result<()> {
        let pipe = self.pipes.entry(endpoint).or_default();
        while let Some(answer) = pipe.next_answer() {
            self.socket.write_all(&answer)?;
        }
        Ok(())
    }
}

impl Pipe {
    fn next_answer(&mut self) -> Option<Vec<u8>> {
        if self.unread.is_empty() {
            return None;
        }
        let transfer = self.waiting.pop_front()?;
        let mut message = self.unread.pop_front()?;
        if message.len() > transfer.room {
            // The host reads the rest with its next transfer.
            self.unread.push_front(message.split_off(transfer.room));
        }
        Some(transfer.answer(&message))
    }
}

#[cfg(test)]
#[path = "../../tests/usb/host.rs"]
mod tests;
