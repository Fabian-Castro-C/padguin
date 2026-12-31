//! Measures time with the clock of a controller, which does not suffer when the
//! radio delays a report.

/// After a longer pause, in milliseconds, nobody knows what happened meanwhile.
const LONGEST_LAP: u32 = 100;

#[derive(Debug, Default)]
pub struct Stopwatch {
    last: Option<u32>,
}

impl Stopwatch {
    /// The seconds since the last call. Zero if the clock is from another
    /// controller or the pause was too long.
    pub fn lap(&mut self, clock: u32) -> f32 {
        let last = self.last.replace(clock);
        let elapsed = last.map_or(0, |last| clock.wrapping_sub(last));
        if elapsed > LONGEST_LAP {
            return 0.0;
        }
        elapsed as f32 / 1000.0
    }
}

#[cfg(test)]
#[path = "../../tests/mouse/stopwatch.rs"]
mod tests;
