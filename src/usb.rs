//! Virtual USB devices, for gamepads that are more than a HID device.
//!
//! The kernel can plug in devices from another computer over the network
//! (USB/IP). Here that "other computer" is a thread of this program, at the other
//! end of a socket.

pub mod control;
mod pacer;
pub mod port;
mod wire;

use std::collections::{HashMap, VecDeque};
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use crate::watch::{Owner, Wake, Watch};
use control::{Descriptors, Setup};
use pacer::Pacer;
use wire::{Message, Transfer};

/// Set in the number of endpoints that send to the host.
const IN: u8 = 0x80;

/// What a device does. Runs in a thread of its own.
pub trait Function: Send + 'static {
    /// Answers a request about one of its interfaces. `None` refuses it.
    fn request(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>>;
    /// Receives data from the host.
    fn receive(&mut self, endpoint: u8, data: &[u8]);
    /// The host stopped streaming, at least for now.
    fn stream_ended(&mut self);
}

/// A device that stays plugged in until dropped.
pub struct VirtualUsb {
    host: Arc<Mutex<Host>>,
    _owner: Owner,
}

impl VirtualUsb {
    pub fn new(descriptors: Descriptors, function: impl Function) -> io::Result<Self> {
        let (ours, kernels) = UnixStream::pair()?;
        let (owner, watch) = Watch::new(OwnedFd::from(ours.try_clone()?))?;
        let host = Arc::new(Mutex::new(Host::new(ours.try_clone()?)));
        port::attach(&kernels)?;
        thread::spawn({
            let host = host.clone();
            // Fails only if the kernel unplugs it, and then sending does too.
            move || drop(serve(ours, &watch, &host, &descriptors, function))
        });
        Ok(Self {
            host,
            _owner: owner,
        })
    }

    /// Sends a report. If the host has not read the last one, replaces it.
    pub fn update(&self, endpoint: u8, report: &[u8]) -> io::Result<()> {
        lock(&self.host).update(endpoint, report)
    }
}

impl Drop for VirtualUsb {
    fn drop(&mut self) {
        // Unplugs it now rather than when the thread ends.
        let _ = lock(&self.host).socket.shutdown(Shutdown::Both);
    }
}

fn lock(host: &Mutex<Host>) -> MutexGuard<'_, Host> {
    host.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The kernel, seen from the device. It asks for data before there is any.
struct Host {
    socket: UnixStream,
    /// Transfers without an answer yet, by endpoint.
    waiting: HashMap<u8, VecDeque<Transfer>>,
    /// The report that nobody has asked for yet, by endpoint.
    unread: HashMap<u8, Vec<u8>>,
}

impl Host {
    fn new(socket: UnixStream) -> Self {
        Self {
            socket,
            waiting: HashMap::new(),
            unread: HashMap::new(),
        }
    }

    fn send(&mut self, message: &[u8]) -> io::Result<()> {
        self.socket.write_all(message)
    }

    fn update(&mut self, endpoint: u8, report: &[u8]) -> io::Result<()> {
        match self.waiting.entry(endpoint).or_default().pop_front() {
            Some(transfer) => self.send(&transfer.answer(report)),
            None => {
                self.unread.insert(endpoint, report.to_vec());
                Ok(())
            }
        }
    }

    fn ask(&mut self, transfer: Transfer) -> io::Result<()> {
        match self.unread.remove(&transfer.endpoint) {
            Some(report) => self.send(&transfer.answer(&report)),
            None => {
                let waiting = self.waiting.entry(transfer.endpoint).or_default();
                waiting.push_back(transfer);
                Ok(())
            }
        }
    }

    /// Returns whether the transfer had no answer yet.
    fn cancel(&mut self, id: u32) -> bool {
        self.waiting.values_mut().any(|transfers| {
            let found = transfers.iter().position(|t| t.id == id);
            found.and_then(|i| transfers.remove(i)).is_some()
        })
    }
}

fn serve(
    mut socket: UnixStream,
    watch: &Watch,
    host: &Mutex<Host>,
    descriptors: &Descriptors,
    mut function: impl Function,
) -> io::Result<()> {
    let mut pacer = Pacer::default();
    loop {
        match watch.wait(pacer.next())? {
            Wake::OwnerGone => return Ok(()),
            Wake::Deadline => {}
            Wake::Ready => match wire::read(&mut socket)? {
                Message::Cancel { id, target } => {
                    let mut host = lock(host);
                    let was_waiting = host.cancel(target) || pacer.cancel(target);
                    host.send(&wire::cancelled(id, was_waiting))?;
                }
                Message::Transfer(transfer) if transfer.is_stream() => {
                    function.receive(transfer.endpoint, &transfer.data);
                    pacer.play(transfer, Instant::now());
                }
                Message::Transfer(transfer) => match transfer.endpoint & !IN {
                    0 => {
                        let answer = control(&transfer, descriptors, &mut function);
                        let answer = match answer {
                            Some(data) => transfer.answer(&data),
                            None => transfer.refuse(),
                        };
                        lock(host).send(&answer)?;
                    }
                    _ if transfer.endpoint & IN != 0 => lock(host).ask(transfer)?,
                    _ => {
                        function.receive(transfer.endpoint, &transfer.data);
                        lock(host).send(&transfer.answer(&[]))?;
                    }
                },
            },
        }
        let was_playing = pacer.next().is_some();
        for transfer in pacer.finished(Instant::now()) {
            lock(host).send(&transfer.answer(&[]))?;
        }
        if was_playing && pacer.next().is_none() {
            function.stream_ended();
        }
    }
}

fn control(
    transfer: &Transfer,
    descriptors: &Descriptors,
    function: &mut impl Function,
) -> Option<Vec<u8>> {
    let setup = Setup::parse(transfer.setup);
    if setup.is_standard() {
        descriptors.answer(&setup)
    } else {
        function.request(&setup, &transfer.data)
    }
}

#[cfg(test)]
#[path = "../tests/usb.rs"]
mod tests;
