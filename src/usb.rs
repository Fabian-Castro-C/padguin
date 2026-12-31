//! Virtual USB devices, for gamepads that are more than a HID device.
//!
//! The kernel can plug in devices from another computer over the network
//! (USB/IP). Here that "other computer" is a thread of this program, at the other
//! end of a socket.

pub mod control;
pub mod hid;
mod host;
mod pacer;
pub mod port;
mod wire;

use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use crate::watch::{Owner, Wake, Watch};
use control::{Descriptors, Setup};
use hid::Report;
use host::Host;
use pacer::Pacer;
use wire::{Message, Transfer};

/// Set in the number of endpoints that send to the host.
const IN: u8 = 0x80;

/// What a device does. Runs in a thread of its own.
pub trait Function: Send + 'static {
    /// Answers a request about one of its interfaces. `None` refuses it.
    fn request(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>>;
    /// Receives data from the host. May answer on another endpoint.
    fn receive(&mut self, endpoint: u8, data: &[u8]) -> Option<(u8, Vec<u8>)>;
    /// The host stopped streaming, at least for now.
    fn stream_ended(&mut self) {}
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

    /// Sends reports, in order. They replace those that the host has not read yet.
    pub fn update(&self, endpoint: u8, reports: &[Report]) -> io::Result<()> {
        lock(&self.host).update(endpoint, reports)
    }
}

impl Drop for VirtualUsb {
    fn drop(&mut self) {
        // Unplugs it now rather than when the thread ends.
        lock(&self.host).unplug();
    }
}

fn lock(host: &Mutex<Host>) -> MutexGuard<'_, Host> {
    host.lock().unwrap_or_else(PoisonError::into_inner)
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
                        let answer = function.receive(transfer.endpoint, &transfer.data);
                        let mut host = lock(host);
                        host.send(&transfer.answer(&[]))?;
                        if let Some((endpoint, message)) = answer {
                            host.push(endpoint, message)?;
                        }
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
