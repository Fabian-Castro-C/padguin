//! A connected controller: handshake first, then a stream of its state.

use std::fs::File;
use std::io::{self, Read};
use std::time::{Duration, Instant};

use crate::bluetooth::att::{Client, Switch, find, invalid};
use crate::bluetooth::link;
use crate::bluetooth::scan::Found;
use crate::protocol::advertisement::Model;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::{Stick, StickCalibration, StickMemory};
use crate::protocol::command::{
    Command, FEATURE_MOUSE, FEATURES, VIBRATION_CONNECTED, memory_contents,
};
use crate::protocol::motion::{Gyroscope, Motion};
use crate::protocol::power::{self, Power};
use crate::protocol::report::InputReport;
use crate::protocol::vibration::{self, Vibration, Vibrator};
use crate::protocol::{UUID_COMMAND, UUID_INPUT, UUID_RESPONSE};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(2);
/// Reports never stop on a healthy link, so this much silence means it is gone.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(3);
const POWER_TIMEOUT: Duration = Duration::from_millis(200);

/// What the player is doing, already calibrated.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State {
    pub buttons: Buttons,
    pub left_stick: Stick,
    pub right_stick: Stick,
    pub motion: Motion,
    /// Where a Joy-Con is on the surface that its rail touches, if any. Only the
    /// difference with another position matters, and it wraps around.
    pub slide: Option<(u16, u16)>,
}

impl State {
    /// True if no button or stick is in use, nor the mouse.
    pub fn is_idle(&self) -> bool {
        let Self {
            buttons,
            left_stick,
            right_stick,
            slide,
            motion: _,
        } = *self;
        let sticks = [left_stick, right_stick];
        buttons == Buttons::default() && sticks == [Stick::default(); 2] && slide.is_none()
    }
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
    own_report: OwnReport,
    host: [u8; 6],
    vibrator: Vibrator,
    /// `None` for a stick the controller does not have.
    left_stick: Option<StickCalibration>,
    right_stick: Option<StickCalibration>,
    gyroscope: Gyroscope,
}

/// The report that only this model has, normally off.
#[derive(Clone, Copy)]
struct OwnReport {
    handle: u16,
    switch: Switch,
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
        let handle = find(&all, &power::characteristic(model))?;
        let switch = client.switch(&all, handle)?;
        let own_report = OwnReport { handle, switch };
        let responses = client.switch(&all, response)?;
        client.turn(responses, true)?;

        let mut controller = Self {
            client,
            input,
            command,
            response,
            vibration,
            own_report,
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
        let features = if model.is_joycon() {
            FEATURES | FEATURE_MOUSE
        } else {
            FEATURES
        };
        controller.execute(&Command::init_features(features))?;
        controller.execute(&Command::enable_features(features))?;
        controller.execute(&Command::play_vibration(VIBRATION_CONNECTED))?;
        let inputs = controller.client.switch(&all, input)?;
        controller.client.turn(inputs, true)?;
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
    ///
    /// Only its own report has the battery level, and it takes the place of the
    /// normal one. This loses a few reports, so call it when nothing is happening.
    pub fn power(&mut self) -> io::Result<Option<Power>> {
        let OwnReport { handle, switch } = self.own_report;
        match self.client.turn(switch, true) {
            // Not worth losing the controller.
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Ok(None),
            result => result?,
        }
        let deadline = Instant::now() + POWER_TIMEOUT;
        let power = loop {
            match self.client.next_notification(deadline) {
                Ok(packet) if packet.handle == handle => break Power::parse(&packet.data),
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::TimedOut => break None,
                Err(e) => return Err(e),
            }
        };
        self.client.turn(switch, false)?;
        Ok(power)
    }

    pub fn set_vibration(&mut self, vibration: Vibration) {
        self.vibrator.set(vibration);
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
                slide: report.optical.slide(),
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
