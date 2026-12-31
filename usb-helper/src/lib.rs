//! What Padguin and its USB helper have in common: the gamepads that the helper
//! can pretend to be, and how the two talk. See `main.rs` for the helper itself.
#![forbid(unsafe_code)]

pub mod control;
pub mod hid;
pub mod message;
pub mod model;

/// Set in the number of endpoints that send to the host.
pub const IN: u8 = 0x80;
