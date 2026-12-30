//! A connected controller: handshake first, then a stream of input reports.

use std::io;
use std::time::{Duration, Instant};

use crate::att::{Client, find, invalid};
use crate::l2cap::Socket;
use crate::protocol::{
    Command, FEATURES_BASIC, InputReport, UUID_COMMAND, UUID_INPUT, UUID_RESPONSE,
};
use crate::scan::Found;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(2);

pub struct Controller {
    client: Client,
    input: u16,
    command: u16,
    response: u16,
}

impl Controller {
    /// Connects without bonding, so the controller keeps its current host.
    pub fn connect(found: &Found) -> io::Result<Self> {
        let socket = Socket::connect(found.adapter, found.address, CONNECT_TIMEOUT)?;
        let mut client = Client::new(socket)?;
        let all = client.characteristics()?;
        let mut controller = Self {
            input: find(&all, &UUID_INPUT)?,
            command: find(&all, &UUID_COMMAND)?,
            response: find(&all, &UUID_RESPONSE)?,
            client,
        };
        controller.client.subscribe(&all, controller.response)?;
        for command in [
            Command::SetPlayerLeds(1),
            Command::InitFeatures(FEATURES_BASIC),
            Command::EnableFeatures(FEATURES_BASIC),
        ] {
            controller.execute(command)?;
        }
        controller.client.subscribe(&all, controller.input)?;
        Ok(controller)
    }

    /// Waits for the next input report and returns when it arrived.
    pub fn next_report(&mut self, deadline: Instant) -> io::Result<(Instant, InputReport)> {
        loop {
            let packet = self.client.next_notification(deadline)?;
            if packet.handle == self.input {
                let report = InputReport::parse(&packet.data)
                    .ok_or_else(|| invalid("input report too short"))?;
                return Ok((packet.at, report));
            }
        }
    }

    fn execute(&mut self, command: Command) -> io::Result<()> {
        self.client.write_command(self.command, &command.encode())?;
        let deadline = Instant::now() + COMMAND_TIMEOUT;
        loop {
            let packet = self.client.next_notification(deadline)?;
            if packet.handle != self.response {
                continue;
            }
            return if command.is_acknowledged_by(&packet.data) {
                Ok(())
            } else {
                Err(invalid(&format!(
                    "{command:?} was rejected: {:02x?}",
                    packet.data
                )))
            };
        }
    }
}
