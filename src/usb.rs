//! Virtual USB devices, for gamepads that are more than a HID device.
//!
//! The kernel can plug in devices from another computer over the network (USB/IP).
//! Here that "other computer" is a helper with the privilege to do it, which only
//! knows how to be a gamepad. See `usb-helper/src/main.rs`.

use std::io::{self, Read};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use padguin_usb::control::Setup;
use padguin_usb::hid::Report;
use padguin_usb::message::{Event, Order};
use padguin_usb::model::Model;

use crate::helper;

const HELPER: &str = "padguin-usb";

/// What a device does. Runs in a thread of its own.
pub trait Function: Send + 'static {
    /// Answers a request about one of its interfaces. `None` refuses it.
    fn request(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>>;
    /// Receives data from the host. May answer on another endpoint.
    fn receive(&mut self, endpoint: u8, data: &[u8]) -> Option<(u8, Vec<u8>)>;
    /// The host stopped streaming, at least for now.
    fn stream_ended(&mut self) {}
}

/// Fails if this user may not plug in devices.
pub fn check() -> io::Result<()> {
    let output = Command::new(helper()?)
        .arg("check")
        .stdin(Stdio::null())
        .output()
        .map_err(cannot_run)?;
    if output.status.success() {
        return Ok(());
    }
    Err(reason(&output.stderr))
}

/// A device that stays plugged in until dropped.
pub struct VirtualUsb {
    helper: Arc<Mutex<UnixStream>>,
}

impl VirtualUsb {
    pub fn new(model: Model, function: impl Function) -> io::Result<Self> {
        let (ours, theirs) = UnixStream::pair()?;
        let mut child = Command::new(helper()?)
            .arg(model.name())
            .stdin(OwnedFd::from(theirs))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(cannot_run)?;
        if let Err(e) = wait_until_ready(&ours) {
            return Err(why(child).unwrap_or(e));
        }
        let device = Self {
            helper: Arc::new(Mutex::new(ours.try_clone()?)),
        };
        thread::spawn({
            let helper = device.helper.clone();
            move || {
                // Fails when the device goes away, and then sending does too.
                let _ = serve(ours, &helper, function);
                let _ = child.wait();
            }
        });
        Ok(device)
    }

    /// Sends reports, in order. They replace those that the host has not read yet.
    pub fn update(&self, endpoint: u8, reports: Vec<Report>) -> io::Result<()> {
        Order::Update { endpoint, reports }.write(&mut *lock(&self.helper))
    }
}

impl Drop for VirtualUsb {
    fn drop(&mut self) {
        // The helper then ends, and that unplugs it.
        let _ = lock(&self.helper).shutdown(Shutdown::Both);
    }
}

fn helper() -> io::Result<PathBuf> {
    helper::find(HELPER).ok_or_else(|| io::Error::other(format!("{HELPER} is not installed")))
}

fn cannot_run(e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("cannot run {HELPER}: {e}"))
}

fn wait_until_ready(mut helper: &UnixStream) -> io::Result<()> {
    match Event::read(&mut helper)? {
        Event::Ready => Ok(()),
        _ => Err(io::Error::other(format!("{HELPER} is another version"))),
    }
}

/// What the helper said before it ended, if anything.
fn why(mut child: Child) -> Option<io::Error> {
    let mut message = Vec::new();
    child.stderr.take()?.read_to_end(&mut message).ok()?;
    child.wait().ok()?;
    (!message.is_empty()).then(|| reason(&message))
}

fn reason(message: &[u8]) -> io::Error {
    io::Error::other(String::from_utf8_lossy(message).trim().to_string())
}

fn lock(helper: &Mutex<UnixStream>) -> MutexGuard<'_, UnixStream> {
    helper.lock().unwrap_or_else(PoisonError::into_inner)
}

fn serve(
    mut events: UnixStream,
    helper: &Mutex<UnixStream>,
    mut function: impl Function,
) -> io::Result<()> {
    loop {
        let order = match Event::read(&mut events)? {
            Event::Ready => None,
            Event::Request { id, setup, data } => {
                let data = function.request(&Setup::parse(setup), &data);
                Some(Order::Answer { id, data })
            }
            Event::Received { endpoint, data } => {
                let answer = function.receive(endpoint, &data);
                answer.map(|(endpoint, message)| Order::Push { endpoint, message })
            }
            Event::StreamEnded => {
                function.stream_ended();
                None
            }
        };
        if let Some(order) = order {
            order.write(&mut *lock(helper))?;
        }
    }
}

#[cfg(test)]
#[path = "../tests/usb.rs"]
mod tests;
