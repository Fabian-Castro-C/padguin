//! Finds controllers through BlueZ. Only scanning goes over D-Bus.

use std::collections::HashMap;
use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use zbus::{Connection, OwnedVariant, Proxy, Variant, fdo::ObjectManagerProxy};

use super::l2cap::Address;
use crate::protocol::advertisement::{Advertisement, COMPANY_ID};

/// BlueZ pauses a long scan for several seconds, and a controller that wakes up
/// meanwhile goes unnoticed. Restarting the scan before that avoids the pause.
const RESTART_EVERY: Duration = Duration::from_millis(4800);
const POLL_EVERY: Duration = Duration::from_millis(100);

type Properties = HashMap<String, OwnedVariant>;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Copy)]
pub struct Adapter {
    /// The number in `hci0`.
    pub index: u16,
    pub address: Address,
}

#[derive(Debug, Clone, Copy)]
pub struct Found {
    pub adapter: Adapter,
    pub address: Address,
    pub advertisement: Advertisement,
}

impl Found {
    /// True if it is in pairing mode or calling this computer.
    pub fn wants_us(&self) -> bool {
        self.advertisement.is_pairing() || self.is_calling_us()
    }

    /// True if the controller is paired with this computer and is calling it.
    fn is_calling_us(&self) -> bool {
        self.advertisement.host == Some(self.adapter.address.bytes)
    }
}

/// Waits for a controller that `accept` likes, or until `timeout` if given.
pub fn find(timeout: Option<Duration>, accept: impl Fn(&Found) -> bool) -> Result<Option<Found>> {
    zbus::block_on(async {
        let bus = Connection::system().await?;
        let scanner = Scanner::new(&bus).await?;
        scanner.start().await?;
        let found = scanner.search(timeout, accept).await;
        // The scan competes with the connection for the radio, so stop it first.
        scanner.stop().await?;
        found
    })
}

struct Scanner<'a> {
    objects: ObjectManagerProxy<'a>,
    proxy: Proxy<'a>,
    adapter: Adapter,
    /// Every device of this adapter lives under this path.
    prefix: String,
}

impl<'a> Scanner<'a> {
    async fn new(bus: &'a Connection) -> Result<Self> {
        let objects = ObjectManagerProxy::builder(bus)
            .destination("org.bluez")
            .path("/")
            .build()
            .await?;
        let (path, properties) = interfaces(&objects, "org.bluez.Adapter1")
            .await?
            .into_iter()
            .find(|(_, p)| p.get("Powered").and_then(|v| bool::try_from(v).ok()) == Some(true))
            .ok_or("no powered Bluetooth adapter found")?;
        let adapter = Adapter {
            index: adapter_index(&path).ok_or("the adapter has an unexpected name")?,
            address: address(&properties).ok_or("the adapter has no valid address")?,
        };
        let prefix = format!("{path}/");
        let proxy = Proxy::new(bus, "org.bluez", path, "org.bluez.Adapter1").await?;

        let filter = HashMap::from([
            ("Transport", Variant::from("le")),
            ("DuplicateData", true.into()),
        ]);
        proxy.call_method("SetDiscoveryFilter", &(filter,)).await?;
        Ok(Self {
            objects,
            proxy,
            adapter,
            prefix,
        })
    }

    async fn start(&self) -> Result<()> {
        self.proxy.call_method("StartDiscovery", &()).await?;
        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        self.proxy.call_method("StopDiscovery", &()).await?;
        Ok(())
    }

    async fn search(
        &self,
        timeout: Option<Duration>,
        accept: impl Fn(&Found) -> bool,
    ) -> Result<Option<Found>> {
        let started = Instant::now();
        let mut restarted = started;
        loop {
            let found = self.visible().await?.into_iter().find(&accept);
            if found.is_some() || timeout.is_some_and(|t| started.elapsed() >= t) {
                return Ok(found);
            }
            if restarted.elapsed() >= RESTART_EVERY {
                self.stop().await?;
                self.start().await?;
                restarted = Instant::now();
            }
            sleep(POLL_EVERY);
        }
    }

    async fn visible(&self) -> Result<Vec<Found>> {
        let devices = interfaces(&self.objects, "org.bluez.Device1").await?;
        Ok(devices
            .iter()
            .filter(|(path, _)| path.starts_with(&self.prefix))
            .filter_map(|(_, device)| {
                Some(Found {
                    adapter: self.adapter,
                    address: address(device)?,
                    advertisement: advertisement(device)?,
                })
            })
            .collect())
    }
}

async fn interfaces(
    objects: &ObjectManagerProxy<'_>,
    name: &str,
) -> Result<Vec<(String, Properties)>> {
    Ok(objects
        .get_managed_objects()
        .await?
        .into_iter()
        .filter_map(|(path, interfaces)| {
            let (_, properties) = interfaces.into_iter().find(|(i, _)| i.as_str() == name)?;
            Some((path.to_string(), properties))
        })
        .collect())
}

/// Turns `/org/bluez/hci0` into 0.
fn adapter_index(path: &str) -> Option<u16> {
    path.rsplit_once("/hci")?.1.parse().ok()
}

fn address(properties: &Properties) -> Option<Address> {
    let text = <&str>::try_from(properties.get("Address")?).ok()?;
    let kind = properties
        .get("AddressType")
        .and_then(|v| <&str>::try_from(v).ok());
    Address::parse(text, kind == Some("random"))
}

fn advertisement(device: &Properties) -> Option<Advertisement> {
    // BlueZ drops RSSI for devices it only remembers, so this skips stale ones.
    device.get("RSSI")?;
    let data = device.get("ManufacturerData")?.try_clone().ok()?;
    let mut data = HashMap::<u16, OwnedVariant>::try_from(data).ok()?;
    let bytes = Vec::<u8>::try_from(data.remove(&COMPANY_ID)?).ok()?;
    Advertisement::parse(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_adapter_index() {
        assert_eq!(adapter_index("/org/bluez/hci0"), Some(0));
        assert_eq!(adapter_index("/org/bluez/hci12"), Some(12));
        assert_eq!(adapter_index("/org/bluez"), None);
    }
}
