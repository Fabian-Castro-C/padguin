//! A Switch 2 Pro Controller on a USB cable. Buttons keep their letters, and this
//! is the only virtual gamepad that has GL, GR and C.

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
use firmware::Firmware;
use orientation::Orientation;
use padguin_usb::model::Model;
use padguin_usb::model::switch2::{COMMON, PRO, REPORTS_IN};
use timeline::Timeline;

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
        let selected = Arc::new(AtomicU8::new(COMMON));
        let address = uhid::address(Mode::Switch2, player);
        let firmware = Firmware::new(address, selected.clone(), on_vibration);
        Ok(Self {
            device: VirtualUsb::new(Model::Switch2, firmware)?,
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
        let reports = if self.selected.load(Ordering::Relaxed) == PRO {
            let motion = self.orientation.follow(&state.motion);
            self.sequence = self.sequence.wrapping_add(1);
            vec![report::pro(self.sequence, state, motion)]
        } else {
            let times = self.timeline.advance(state.motion.clock);
            let reports = times.iter().map(|&time| report::common(state, time));
            reports.collect()
        };
        self.device.update(REPORTS_IN, reports)?;
        self.last = Some(*state);
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/switch2.rs"]
mod tests;
