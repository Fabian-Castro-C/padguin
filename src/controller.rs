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
use crate::protocol::command::{Command, FEATURES, VIBRATION_CONNECTED, memory_contents};
use crate::protocol::motion::{Gyroscope, Motion};
use crate::protocol::power::{self, Power};
use crate::protocol::report::InputReport;
use crate::protocol::vibration::{self, Rumble, Vibrator};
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
    pub motion: Motion,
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
    vibration: u16,
    power: u16,
    host: [u8; 6],
    vibrator: Vibrator,
    /// `None` for a stick the controller does not have.
    left_stick: Option<StickCalibration>,
    right_stick: Option<StickCalibration>,
    gyroscope: Gyroscope,
}

impl Controller {
    /// Connects without pairing, so the controller keeps its current host.
    pub fn connect(found: &Found) -> io::Result<Self> {
        let socket = link::connect(found.adapter, found.address, CONNECT_TIMEOUT)?;
        let mut client = Client::new(socket)?;
        let model = found.advertisement.model;
        let all = client.characteristics()?;
        let input = find(&all, &UUID_INPUT)?;
        let command = find(&all, &UUID_COMMAND)?;
        let response = find(&all, &UUID_RESPONSE)?;
        let vibration = find(&all, &vibration::characteristic(model))?;
        client.subscribe(&all, response)?;

        let mut controller = Self {
            client,
            input,
            command,
            response,
            vibration,
            power: find(&all, &power::characteristic(model))?,
            host: found.adapter.address.bytes,
            vibrator: Vibrator::new(model),
            left_stick: None,
            right_stick: None,
            gyroscope: Gyroscope::new(model, &[]),
        };
        let (left, right) = sticks(model);
        controller.left_stick = left.map(|m| controller.read_calibration(m)).transpose()?;
        controller.right_stick = right.map(|m| controller.read_calibration(m)).transpose()?;
        let bias = controller.read_memory(Gyroscope::BIAS_ADDRESS, Gyroscope::BIAS_SIZE)?;
        controller.gyroscope = Gyroscope::new(model, &bias);
        controller.execute(&Command::init_features(FEATURES))?;
        controller.execute(&Command::enable_features(FEATURES))?;
        controller.execute(&Command::play_vibration(VIBRATION_CONNECTED))?;
        controller.client.subscribe(&all, input)?;
        Ok(controller)
    }

    /// Makes the controller call this computer from now on when a button wakes it.
    pub fn pair(&mut self) -> io::Result<()> {
        for step in Command::pairing(self.host, random()?, random()?) {
            self.execute(&step)?;
        }
        Ok(())
    }

    /// Lights the LEDs for a player number, without waiting for an answer.
    pub fn show_player(&self, number: usize) -> io::Result<()> {
        self.client
            .write_command(self.command, &Command::show_player(number).encode())
    }

    /// Returns `None` if the controller does not say.
    pub fn power(&mut self) -> io::Result<Option<Power>> {
        let report = self.client.read(self.power)?;
        Ok(report.and_then(|r| Power::parse(&r)))
    }

    pub fn set_rumble(&mut self, rumble: Rumble) {
        self.vibrator.set(rumble);
    }

    /// Keeps the vibration going. Call it after every report.
    pub fn vibrate(&mut self) -> io::Result<()> {
        match self.vibrator.next_packet(Instant::now()) {
            Some(packet) => self.client.write_command(self.vibration, &packet),
            None => Ok(()),
        }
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
                motion: report.motion.calibrated(&self.gyroscope, report.clock),
            };
            return Ok(Sample {
                at: packet.at,
                state,
            });
        }
    }

    fn read_calibration(&mut self, memory: StickMemory) -> io::Result<StickCalibration> {
        for address in [memory.user, memory.factory] {
            let contents = self.read_memory(address, StickCalibration::SIZE)?;
            if let Some(calibration) = StickCalibration::parse(&contents) {
                return Ok(calibration);
            }
        }
        Ok(StickCalibration::default())
    }

    fn read_memory(&mut self, address: u32, size: u8) -> io::Result<Vec<u8>> {
        let response = self.execute(&Command::read_memory(address, size))?;
        memory_contents(&response, address, size)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| invalid("unexpected answer to a memory read"))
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
