//! Virtual HID devices, for gamepads that have a kernel driver of their own.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::sync::Arc;
use std::thread;

use super::Mode;
use super::watch::{Owner, Wake, Watch};

const PATH: &str = "/dev/uhid";

const DESTROY: u32 = 1;
const OUTPUT: u32 = 6;
const GET_REPORT: u32 = 9;
const GET_REPORT_REPLY: u32 = 10;
const CREATE2: u32 = 11;
const INPUT2: u32 = 12;
const SET_REPORT: u32 = 13;
const SET_REPORT_REPLY: u32 = 14;

const BUS_USB: u16 = 3;
const DATA_MAX: usize = 4096;
/// The size of `struct uhid_event`. The kernel always sends all of it.
const EVENT_SIZE: usize = 4 + 128 + 64 + 64 + 2 + 2 + 4 * 4 + DATA_MAX;

pub struct Identity<'a> {
    pub name: &'a str,
    pub vendor: u32,
    pub product: u32,
    pub version: u32,
    pub descriptor: &'a [u8],
}

/// What the device answers. Runs in a thread of its own.
pub trait Firmware: Send + 'static {
    /// The feature report with this ID, which must be its first byte.
    fn feature(&self, id: u8) -> Option<Vec<u8>>;
    /// Receives an output report. Its first byte is the ID. May answer with an
    /// input report.
    fn output(&mut self, report: &[u8]) -> Option<Vec<u8>>;
}

/// A device that exists until dropped.
pub struct VirtualHid {
    file: Arc<File>,
    _owner: Owner,
}

/// An address by which the system tells gamepads apart. It stays the same for each
/// player and kind of gamepad, so that Steam remembers their settings.
pub fn address(mode: Mode, player: usize) -> [u8; 6] {
    // The 2 marks it as made up rather than assigned.
    [0x02, 0x53, 0x57, 0x32, mode as u8, player as u8]
}

/// Opens the way to create devices. Fails if this user may not.
pub fn open() -> io::Result<File> {
    let file = OpenOptions::new().read(true).write(true).open(PATH);
    file.map_err(|e| io::Error::new(e.kind(), format!("cannot use {PATH}: {e}")))
}

impl VirtualHid {
    pub fn new(identity: &Identity, firmware: impl Firmware) -> io::Result<Self> {
        let file = Arc::new(open()?);
        let (owner, watch) = Watch::new(file.as_fd().try_clone_to_owned()?)?;
        (&*file).write_all(&create_event(identity))?;
        // The driver asks for reports while it starts, so answer from now on.
        thread::spawn({
            let file = file.clone();
            // Fails only if the device breaks, and then sending reports does too.
            move || drop(serve(&file, &watch, firmware))
        });
        Ok(Self {
            file,
            _owner: owner,
        })
    }

    /// Sends an input report. Its first byte is the ID.
    pub fn send(&self, report: &[u8]) -> io::Result<()> {
        (&*self.file).write_all(&input_event(report))
    }
}

impl Drop for VirtualHid {
    fn drop(&mut self) {
        // Closing the file would do it too, but only once the thread ends, and a
        // replacement with the same identity may come first.
        let _ = (&*self.file).write_all(&DESTROY.to_ne_bytes());
    }
}

fn serve(mut file: &File, watch: &Watch, mut firmware: impl Firmware) -> io::Result<()> {
    let mut event = vec![0; EVENT_SIZE];
    while let Wake::Ready = watch.wait(None)? {
        let size = file.read(&mut event)?;
        for reply in answer(&event[..size], &mut firmware) {
            file.write_all(&reply)?;
        }
    }
    Ok(())
}

/// Handles one event from the kernel and returns the events to reply with.
fn answer(event: &[u8], firmware: &mut impl Firmware) -> Vec<Vec<u8>> {
    try_answer(event, firmware).unwrap_or_default()
}

/// Returns `None` if the event is cut short.
fn try_answer(event: &[u8], firmware: &mut impl Firmware) -> Option<Vec<Vec<u8>>> {
    let (kind, data) = event.split_first_chunk::<4>()?;
    let input = |report: Vec<u8>| input_event(&report);
    match u32::from_ne_bytes(*kind) {
        OUTPUT => {
            let size = data.get(DATA_MAX..DATA_MAX + 2)?;
            let size = usize::from(u16::from_ne_bytes([size[0], size[1]]));
            let report = firmware.output(data.get(..size)?);
            Some(report.map(input).into_iter().collect())
        }
        GET_REPORT => {
            let [id @ .., number, _kind] = *data.first_chunk::<6>()?;
            Some(vec![feature_reply(id, firmware.feature(number))])
        }
        SET_REPORT => {
            let [id @ .., _number, _kind, lo, hi] = *data.first_chunk::<8>()?;
            let size = usize::from(u16::from_ne_bytes([lo, hi]));
            let report = firmware.output(data.get(8..8 + size)?);
            let done = [&SET_REPORT_REPLY.to_ne_bytes()[..], &id, &[0; 2]].concat();
            Some(
                [Some(done), report.map(input)]
                    .into_iter()
                    .flatten()
                    .collect(),
            )
        }
        _ => None,
    }
}

fn input_event(report: &[u8]) -> Vec<u8> {
    let size = (report.len() as u16).to_ne_bytes();
    [&INPUT2.to_ne_bytes()[..], &size, report].concat()
}

fn feature_reply(id: [u8; 4], report: Option<Vec<u8>>) -> Vec<u8> {
    let error = if report.is_some() {
        0
    } else {
        libc::EIO as u16
    };
    let report = report.unwrap_or_default();
    [
        &GET_REPORT_REPLY.to_ne_bytes()[..],
        &id,
        &error.to_ne_bytes(),
        &(report.len() as u16).to_ne_bytes(),
        &report,
    ]
    .concat()
}

fn create_event(identity: &Identity) -> Vec<u8> {
    let mut event = CREATE2.to_ne_bytes().to_vec();
    let mut name = identity.name.as_bytes().to_vec();
    name.resize(128, 0);
    event.extend(name);
    // No physical path or serial number.
    event.extend([0; 64 + 64]);
    event.extend((identity.descriptor.len() as u16).to_ne_bytes());
    event.extend(BUS_USB.to_ne_bytes());
    for field in [identity.vendor, identity.product, identity.version, 0] {
        event.extend(field.to_ne_bytes());
    }
    event.extend(identity.descriptor);
    event
}

#[cfg(test)]
#[path = "../../tests/gamepad/uhid.rs"]
mod tests;
