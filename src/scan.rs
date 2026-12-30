//! Finds controllers through BlueZ. Only scanning goes over D-Bus.

use std::collections::HashMap;
use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use zbus::{Connection, OwnedVariant, Proxy, Variant, fdo::ObjectManagerProxy};

use crate::l2cap::Address;
use crate::protocol::{Advertisement, COMPANY_ID};

type Properties = HashMap<String, OwnedVariant>;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct Found {
    pub adapter: Address,
    pub address: Address,
    pub advertisement: Advertisement,
}

/// Waits for a controller in pairing mode (Sync held).
pub fn find_pairing(timeout: Duration) -> Result<Option<Found>> {
    zbus::block_on(search(timeout))
}

async fn search(timeout: Duration) -> Result<Option<Found>> {
    let bus = Connection::system().await?;
    let objects = ObjectManagerProxy::builder(&bus)
        .destination("org.bluez")
        .path("/")
        .build()
        .await?;

    let (path, adapter) = interfaces(&objects, "org.bluez.Adapter1")
        .await?
        .into_iter()
        .find(|(_, p)| p.get("Powered").and_then(|v| bool::try_from(v).ok()) == Some(true))
        .ok_or("no powered Bluetooth adapter found")?;
    let adapter_address = address(&adapter).ok_or("the adapter has no valid address")?;

    let proxy = Proxy::new(&bus, "org.bluez", path.as_str(), "org.bluez.Adapter1").await?;
    let filter = HashMap::from([("Transport", Variant::from("le"))]);
    proxy.call_method("SetDiscoveryFilter", &(filter,)).await?;
    proxy.call_method("StartDiscovery", &()).await?;

    let deadline = Instant::now() + timeout;
    let result = loop {
        match interfaces(&objects, "org.bluez.Device1").await {
            Ok(devices) => {
                let prefix = format!("{path}/");
                let found = devices
                    .iter()
                    .filter(|(p, _)| p.starts_with(&prefix))
                    .find_map(|(_, device)| {
                        Some(Found {
                            adapter: adapter_address,
                            address: address(device)?,
                            advertisement: advertisement(device).filter(|ad| ad.pairing)?,
                        })
                    });
                if found.is_some() || Instant::now() >= deadline {
                    break Ok(found);
                }
            }
            Err(e) => break Err(e),
        }
        sleep(Duration::from_millis(100));
    };
    // The scan competes with the connection for the radio, so stop it first.
    proxy.call_method("StopDiscovery", &()).await?;
    result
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
