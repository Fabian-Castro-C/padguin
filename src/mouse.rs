//! Controllers used as a mouse: sliding a Joy-Con on a table or turning any of them.

mod aim;
mod clicks;
mod device;
mod settings;
mod stopwatch;
mod table;

use std::io;

pub use aim::Aim;
pub use clicks::Clicks;
pub use device::VirtualMouse;
pub use settings::{Changes, Gyro, Settings};
pub use table::Table;

/// What a mouse does from one moment to the next.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pointing {
    /// Steps to the right and down, like a real mouse counts them.
    pub x: f32,
    pub y: f32,
    /// Notches of the wheel, away from the user.
    pub scroll: f32,
    /// Those held right now.
    pub clicks: Clicks,
}

impl Pointing {
    /// Both movements at once.
    pub fn and(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            scroll: self.scroll + other.scroll,
            clicks: self.clicks | other.clicks,
        }
    }
}

pub trait Pointer {
    fn update(&mut self, pointing: &Pointing) -> io::Result<()>;
}
