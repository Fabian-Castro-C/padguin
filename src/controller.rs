//! A connected controller: handshake first, then a stream of its state.

use std::fs::File;
use std::io::{self, Read};
use std::time::{Duration, Instant};

use crate::bluetooth::att::{Client, find, invalid};
use crate::bluetooth::l2cap::Socket;
use crate::bluetooth::scan::Found;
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
    pub counter: u32,
    pub state: State,
}

pub struct Controller {
    client: Client,
    input: u16,
    command: u16,
    response: u16,
    left_stick: StickCalibration,
    right_stick: StickCalibration,
}

impl Controller {
    /// Connects without pairing, so the controller keeps its current host.
    pub fn connect(found: &Found) -> io::Result<Self> {
        let socket = Socket::connect(found.adapter, found.address, CONNECT_TIMEOUT)?;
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
            left_stick: StickCalibration::default(),
            right_stick: StickCalibration::default(),
        };
        controller.left_stick = controller.read_calibration(StickMemory::LEFT)?;
        controller.right_stick = controller.read_calibration(StickMemory::RIGHT)?;
        controller.execute(&Command::set_player_leds(1))?;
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
                left_stick: self.left_stick.apply(report.left_stick),
                right_stick: self.right_stick.apply(report.right_stick),
            };
            return Ok(Sample {
                at: packet.at,
                counter: report.counter,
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

fn random() -> io::Result<[u8; 16]> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}
