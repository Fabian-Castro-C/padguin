//! A connected controller: handshake first, then a stream of its state.

use std::fs::File;
use std::io::{self, Read};
use std::time::{Duration, Instant};

use crate::bluetooth::att::{Client, find, invalid};
use crate::bluetooth::link;
use crate::bluetooth::scan::Found;
use crate::protocol::advertisement::Model;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::{Stick, StickCalibration, StickMemory};
use crate::protocol::command::{Command, FEATURES_BASIC, VIBRATION_CONNECTED, memory_contents};
use crate::protocol::report::InputReport;
use crate::protocol::{UUID_COMMAND, UUID_INPUT, UUID_RESPONSE};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(2);
/// Reports never stop on a healthy link, so this much silence means it is gone.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(3);

/// What the player is doing, already calibrated.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State {
    pub buttons: Buttons,
    pub left_stick: Stick,
    pub right_stick: Stick,
}

#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub at: Instant,
    pub state: State,
}

pub struct Controller {
    client: Client,
    input: u16,
    command: u16,
    response: u16,
    /// `None` for a stick the controller does not have.
    left_stick: Option<StickCalibration>,
    right_stick: Option<StickCalibration>,
}

impl Controller {
    /// Connects without pairing, so the controller keeps its current host.
    pub fn connect(found: &Found) -> io::Result<Self> {
        let socket = link::connect(found.adapter, found.address, CONNECT_TIMEOUT)?;
        let mut client = Client::new(socket)?;
        let all = client.characteristics()?;
        let input = find(&all, &UUID_INPUT)?;
        let command = find(&all, &UUID_COMMAND)?;
        let response = find(&all, &UUID_RESPONSE)?;
        client.subscribe(&all, response)?;

        let mut controller = Self {
            client,
            input,
            command,
            response,
            left_stick: None,
            right_stick: None,
        };
        let (left, right) = sticks(found.advertisement.model);
        controller.left_stick = left.map(|m| controller.read_calibration(m)).transpose()?;
        controller.right_stick = right.map(|m| controller.read_calibration(m)).transpose()?;
        controller.execute(&Command::init_features(FEATURES_BASIC))?;
        controller.execute(&Command::enable_features(FEATURES_BASIC))?;
        controller.execute(&Command::play_vibration(VIBRATION_CONNECTED))?;
        controller.client.subscribe(&all, input)?;
        Ok(controller)
    }

    /// Makes the controller call `host` from now on when a button wakes it.
    pub fn pair_with(&mut self, host: [u8; 6]) -> io::Result<()> {
        for step in Command::pairing(host, random()?, random()?) {
            self.execute(&step)?;
        }
        Ok(())
    }

    /// Lights the LEDs for a player number, without waiting for an answer.
    pub fn show_player(&self, number: usize) -> io::Result<()> {
        self.client
            .write_command(self.command, &Command::show_player(number).encode())
    }

    /// Waits for the next report. An error means the controller is gone.
    pub fn next_sample(&mut self) -> io::Result<Sample> {
        loop {
            let packet = self
                .client
                .next_notification(Instant::now() + SILENCE_TIMEOUT)?;
            if packet.handle != self.input {
                continue;
            }
            let report = InputReport::parse(&packet.data)
                .ok_or_else(|| invalid("input report too short"))?;
            let state = State {
                buttons: report.buttons,
                left_stick: position(self.left_stick, report.left_stick),
                right_stick: position(self.right_stick, report.right_stick),
            };
            return Ok(Sample {
                at: packet.at,
                state,
            });
        }
    }

    fn read_calibration(&mut self, memory: StickMemory) -> io::Result<StickCalibration> {
        for address in [memory.user, memory.factory] {
            let response = self.execute(&Command::read_memory(address, StickCalibration::SIZE))?;
            let contents = memory_contents(&response, address, StickCalibration::SIZE)
                .ok_or_else(|| invalid("unexpected answer to a memory read"))?;
            if let Some(calibration) = StickCalibration::parse(contents) {
                return Ok(calibration);
            }
        }
        Ok(StickCalibration::default())
    }

    fn execute(&mut self, command: &Command) -> io::Result<Vec<u8>> {
        self.client.write_command(self.command, &command.encode())?;
        let deadline = Instant::now() + COMMAND_TIMEOUT;
        loop {
            let packet = self.client.next_notification(deadline)?;
            if packet.handle != self.response {
                continue;
            }
            if let Some(data) = command.response(&packet.data) {
                return Ok(data.to_vec());
            }
        }
    }
}

/// Where the calibration of the left and right sticks is, if they exist.
fn sticks(model: Model) -> (Option<StickMemory>, Option<StickMemory>) {
    match model {
        Model::ProController => (Some(StickMemory::PRIMARY), Some(StickMemory::SECONDARY)),
        Model::JoyConLeft => (Some(StickMemory::PRIMARY), None),
        Model::JoyConRight => (None, Some(StickMemory::PRIMARY)),
    }
}

fn position(calibration: Option<StickCalibration>, raw: (u16, u16)) -> Stick {
    calibration.map_or(Stick::default(), |c| c.apply(raw))
}

fn random() -> io::Result<[u8; 16]> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}
