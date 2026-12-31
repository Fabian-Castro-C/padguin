//! A Switch 2 Pro Controller on a USB cable. Buttons keep their letters, and this
//! is the only virtual gamepad that has GL, GR and C.
//!
//! It leaves out the headset, so that no sound card appears.

mod firmware;
mod flash;
mod orientation;
mod report;
mod timeline;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::{Gamepad, Mode, uhid};
use crate::controller::State;
use crate::protocol::vibration::Vibration;
use crate::usb::VirtualUsb;
use crate::usb::control::{Descriptors, configuration, device};
use crate::usb::hid;
use firmware::{COMMANDS_IN, COMMANDS_OUT, Firmware, REPORTS_IN, REPORTS_OUT};
use orientation::Orientation;
use timeline::Timeline;

const NINTENDO: u16 = 0x057E;
const PRODUCT: u16 = 0x2069;
const VERSION: u16 = 0x0200;
/// Says that interfaces come in groups.
const MISCELLANEOUS: [u8; 3] = [0xEF, 2, 1];

pub struct Switch2Pro {
    device: VirtualUsb,
    /// The number of the report that the host wants.
    selected: Arc<AtomicU8>,
    timeline: Timeline,
    orientation: Orientation,
    sequence: u8,
    last: Option<State>,
}

impl Switch2Pro {
    /// Calls `on_vibration` whenever a game changes the vibration.
    pub fn new(
        player: usize,
        on_vibration: impl Fn(Vibration) + Send + 'static,
    ) -> io::Result<Self> {
        let selected = Arc::new(AtomicU8::new(report::COMMON));
        let address = uhid::address(Mode::Switch2, player);
        let firmware = Firmware::new(address, selected.clone(), on_vibration);
        Ok(Self {
            device: VirtualUsb::new(descriptors(), firmware)?,
            selected,
            timeline: Timeline::default(),
            orientation: Orientation::default(),
            sequence: 0,
            last: None,
        })
    }
}

impl Gamepad for Switch2Pro {
    fn update(&mut self, state: &State) -> io::Result<()> {
        if self.last.as_ref() == Some(state) {
            return Ok(());
        }
        let reports = if self.selected.load(Ordering::Relaxed) == report::PRO {
            let motion = self.orientation.follow(&state.motion);
            self.sequence = self.sequence.wrapping_add(1);
            vec![report::pro(self.sequence, state, motion)]
        } else {
            let times = self.timeline.advance(state.motion.clock);
            let reports = times.iter().map(|&time| report::common(state, time));
            reports.collect()
        };
        self.device.update(REPORTS_IN, &reports)?;
        self.last = Some(*state);
        Ok(())
    }
}

fn descriptors() -> Descriptors {
    let reports = [REPORTS_IN, REPORTS_OUT];
    Descriptors {
        device: device(MISCELLANEOUS, [NINTENDO, PRODUCT, VERSION], [1, 2, 3]),
        configuration: configuration(
            2,
            &[
                &[8, 11, 0, 1, 3, 0, 0, 0],
                &hid::interface(0, report::DESCRIPTOR, reports, 4),
                &[8, 11, 1, 1, 0xFF, 0, 0, 0],
                &COMMANDS,
            ],
        ),
        strings: ["Nintendo", "Switch 2 Pro Controller", "00"]
            .map(Into::into)
            .into(),
        report: report::DESCRIPTOR,
    }
}

/// Interface 1: drivers ask and set things here.
#[rustfmt::skip]
const COMMANDS: [u8; 23] = [
    9, 4, 1, 0, 2, 0xFF, 0, 0, 0,
    7, 5, COMMANDS_OUT, 2, 64, 0, 0,
    7, 5, COMMANDS_IN, 2, 64, 0, 0,
];

#[cfg(test)]
#[path = "../../tests/gamepad/switch2.rs"]
mod tests;
