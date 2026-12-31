//! The gamepads that the helper can pretend to be. Nothing else gets plugged in.

pub mod dualsense;
pub mod switch2;

use crate::control::Descriptors;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// The PS5 one, with its sound card.
    DualSense,
    /// The Switch 2 Pro Controller.
    Switch2,
}

impl Model {
    /// How to ask the helper for it.
    pub fn name(self) -> &'static str {
        match self {
            Self::DualSense => "dualsense",
            Self::Switch2 => "switch2",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        let all = [Self::DualSense, Self::Switch2];
        all.into_iter().find(|model| model.name() == name)
    }

    pub fn descriptors(self) -> Descriptors {
        match self {
            Self::DualSense => dualsense::descriptors(),
            Self::Switch2 => switch2::descriptors(),
        }
    }
}

#[cfg(test)]
#[path = "../tests/model.rs"]
mod tests;
