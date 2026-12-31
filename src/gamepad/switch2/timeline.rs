//! When the measurements in the common report happened.
//!
//! Programs count on one report for each measurement and on one measurement every
//! 4 ms. SDL even guesses the scale of the gyroscope from that. The real
//! controllers send less often over Bluetooth, so some reports have to repeat.

/// In milliseconds.
const PERIOD: u32 = 4;
/// After a pause longer than this many measurements, the ones before do not matter.
const LONGEST_PAUSE: u32 = 25;

/// Says that a report brings no new measurement.
const NOTHING_NEW: u32 = 0;

#[derive(Default)]
pub struct Timeline {
    last: Option<u32>,
}

impl Timeline {
    /// Goes on until `clock`, in milliseconds. Returns the time of each report to
    /// send, in microseconds. There is always at least one.
    pub fn advance(&mut self, clock: u32) -> Vec<u32> {
        let now = clock / PERIOD;
        // A clock that goes back belongs to another controller.
        let last = self.last.replace(now).filter(|last| *last <= now);
        let missed = match last.map(|last| now - last) {
            Some(0) => return vec![NOTHING_NEW],
            Some(count) if count <= LONGEST_PAUSE => count,
            _ => 1,
        };
        let times = (0..missed).rev().map(|ago| now - ago);
        times.map(|i| i.wrapping_mul(PERIOD * 1000)).collect()
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/timeline.rs"]
mod tests;
