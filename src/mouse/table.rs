//! A Joy-Con that stands on its rail and slides on a table, like on the console.

use super::Pointing;
use super::settings::Settings;
use crate::controller::State;
use crate::protocol::advertisement::Model;
use crate::protocol::calibration::Stick;
use crate::stopwatch::Stopwatch;

/// How much of the gravity goes through the rail when it starts and stops to count
/// as standing on it. A hand or a grip can cover the sensor too, but then the rail
/// does not point down.
const STANDS: f32 = 0.7;
const FALLS: f32 = 0.3;
/// How fast it believes the accelerometer, in seconds. Knocks are shorter.
const PATIENCE: f32 = 0.08;

/// Steps of a mouse for each step of the sensor.
const STEP: f32 = 0.3;
/// Notches per second with the stick all the way.
const SCROLL: f32 = 15.0;

#[derive(Debug, Default)]
pub struct Table {
    stopwatch: Stopwatch,
    /// Gravity through the rail, without knocks.
    weight: f32,
    is_standing: bool,
    last: Option<(u16, u16)>,
}

impl Table {
    /// Takes what the Joy-Con does as a mouse out of its state. Returns `None` if it
    /// is not on a table.
    pub fn take(&mut self, model: Model, state: &mut State, mouse: &Settings) -> Option<Pointing> {
        let seconds = self.stopwatch.lap(state.motion.clock);
        let position = state.slide.take();
        let last = std::mem::replace(&mut self.last, position);
        let weight = weight_on_rail(model, state)?;
        self.weight += (weight - self.weight) * (seconds / PATIENCE).min(1.0);
        self.is_standing = if self.is_standing {
            self.weight > FALLS
        } else {
            self.weight > STANDS && position.is_some()
        };
        if !(mouse.table && self.is_standing) {
            return None;
        }
        // The position is lost while someone lifts it to reach further.
        let (x, y) = last.zip(position).map_or((0, 0), |(old, new)| {
            let moved = |old: u16, new: u16| new.wrapping_sub(old).cast_signed();
            (moved(old.0, new.0), moved(old.1, new.1))
        });
        let stick = match model {
            Model::JoyConLeft => &mut state.left_stick,
            _ => &mut state.right_stick,
        };
        let Stick { y: push, .. } = std::mem::take(stick);
        let held = state.buttons;
        state.buttons = mouse.buttons.apply(held);
        let step = STEP * mouse.table_speed.get();
        Some(Pointing {
            x: f32::from(x) * step,
            y: f32::from(y) * step,
            scroll: push * push.abs() * SCROLL * seconds,
            clicks: mouse.buttons.clicks(held),
        })
    }
}

/// `None` for controllers without a rail.
fn weight_on_rail(model: Model, state: &State) -> Option<f32> {
    let [up, _, _] = state.motion.accel;
    match model {
        // Its rail is on the right, so the other side goes up.
        Model::JoyConLeft => Some(-up),
        Model::JoyConRight => Some(up),
        Model::ProController => None,
    }
}

#[cfg(test)]
#[path = "../../tests/mouse/table.rs"]
mod tests;
