//! What the threads of `sw2pad run` tell each other.

use std::sync::mpsc::Sender;

use crate::control::Request;
use crate::controller::State;
use crate::protocol::advertisement::Model;
use crate::protocol::vibration::Rumble;

/// Identifies a connection. Never reused, not even by the same controller.
pub type Id = u32;

/// Identifies a virtual gamepad. Never reused either.
pub type PadId = u32;

/// Sent to the main loop.
pub enum Event {
    Connected {
        id: Id,
        model: Model,
        orders: Sender<Order>,
    },
    Moved {
        id: Id,
        state: State,
    },
    Slow {
        id: Id,
        hz: f64,
    },
    Disconnected {
        id: Id,
        reason: String,
    },
    CouldNotConnect {
        model: Model,
        reason: String,
    },
    /// A game changed the vibration of a gamepad.
    Rumbled {
        pad: PadId,
        rumble: Rumble,
    },
    /// The adapter stopped working, so no controller can connect anymore.
    RadioFailed(String),
    Requested {
        request: Request,
        reply: Sender<Result<String, String>>,
    },
}

/// Sent to the thread that serves a controller. Hanging up disconnects it.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    ShowPlayer(usize),
    Rumble(Rumble),
}
