//! Everything the phone tells a paired computer about itself, as readable rows.

use idevice::provider::UsbmuxdProvider;
use idevice::services::companion_proxy::CompanionProxy;
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::diagnostics_relay::DiagnosticsRelayClient;
use idevice::services::lockdown::LockdownClient;
use idevice::services::mobileactivationd::MobileActivationdClient;
use idevice::services::rsd::RsdHandshake;
use idevice::usbmuxd::UsbmuxdConnection;
use idevice::IdeviceService;
use plist::{Dictionary, Value};
use serde::Serialize;

use crate::{connect_provider, IosError};

/// Lockdown domains that hold data on current iOS versions.
const DOMAINS: &[&str] = &[
    "com.apple.disk_usage",
    "com.apple.disk_usage.factory",
    "com.apple.mobile.battery",
    "com.apple.PurpleBuddy",
    "com.apple.international",
    "com.apple.mobile.data_sync",
    "com.apple.mobile.backup",
    "com.apple.mobile.restriction",
    "com.apple.mobile.sync_data_class",
    "com.apple.mobile.software_behavior",
    "com.apple.mobile.internal",
    "com.apple.mobile.wireless_lockdown",
    "com.apple.mobile.iTunes",
    "com.apple.Accessibility",
    "com.apple.fmip",
    "com.apple.mobile.chaperone",
    "com.apple.mobile.user_preferences",
    "com.apple.xcode.developerdomain",
];

const REGISTRY_CLASSES: &[&str] = &[
    "IOPlatformExpertDevice",
    "IONVMeController",
    "IOMobileFramebuffer",
    "AppleH16CamIn",
    "AppleSPUHIDDevice",
    "AGXAccelerator",
    "AppleSEPManager",
    "ApplePearlSEPDriver",
    "AppleStockholmControl",
    "AppleBasebandPCI",
    "AppleBaseband",
    "AppleUSBHostPort",
    "AppleARMIODevice",
    "IOBlockStorageDevice",
    "IOMedia",
    "AppleHPMInterface",
    "AppleEmbeddedNVMeTemperatureSensor",
    "AppleARMBacklight",
    "AppleMultitouchDevice",
    "IOPMrootDomain",
];

const WATCH_KEYS: &[&str] = &[
    "DeviceName",
    "ProductType",
    "ProductVersion",
    "BuildVersion",
    "SerialNumber",
    "HardwareModel",
    "ModelNumber",
    "BatteryCurrentCapacity",
    "BatteryIsCharging",
    "WiFiAddress",
    "BluetoothAddress",
    "TotalDiskCapacity",
    "TimeZone",
];

/// The rows people look for first, with a readable name.
const IDENTITY: &[(&str, &str)] = &[
    ("PhoneNumber", "Número de teléfono"),
    ("InternationalMobileEquipmentIdentity", "IMEI"),
    ("InternationalMobileEquipmentIdentity2", "IMEI 2"),
    ("IntegratedCircuitCardIdentity", "ICCID (SIM)"),
    ("IntegratedCircuitCardIdentity2", "ICCID (SIM 2)"),
    ("InternationalMobileSubscriberIdentity", "IMSI"),
    ("SIMStatus", "Estado de la SIM"),
    ("SIMTrayStatus", "Bandeja SIM"),
    ("BasebandVersion", "Firmware del módem"),
    ("BasebandSerialNumber", "Número de serie del módem"),
    ("WiFiAddress", "MAC Wi-Fi"),
    ("BluetoothAddress", "MAC Bluetooth"),
    ("EthernetAddress", "MAC Ethernet"),
    ("ModelNumber", "Referencia comercial"),
    ("RegionInfo", "Región de venta"),
    ("DeviceColor", "Color"),
    ("UniqueChipID", "ECID"),
    ("ChipID", "Chip (CPID)"),
    ("BoardId", "Placa (BDID)"),
    ("DieID", "Die ID"),
    ("MLBSerialNumber", "Número de serie de la placa base"),
    ("FirmwareVersion", "iBoot"),
    ("ActivationState", "Activación"),
    ("PasswordProtected", "Bloqueado con código"),
    ("TimeZone", "Zona horaria"),
];

#[derive(Debug, Clone, Serialize)]
pub struct Section {
    pub title: String,
    pub rows: Vec<(String, String)>,
}

impl Section {
    fn new(title: impl Into<String>, value: &Value) -> Self {
        let mut rows = Vec::new();
        flatten("", value, &mut rows);
        Self {
            title: title.into(),
            rows,
        }
    }

    fn failed(title: impl Into<String>, error: impl std::fmt::Display) -> Self {
        Self {
            title: title.into(),
            rows: vec![("No disponible".into(), error.to_string())],
        }
    }
}

fn show(value: &Value) -> String {
    match value {
        Value::Boolean(true) => "Sí".into(),
        Value::Boolean(false) => "No".into(),
        Value::Integer(n) => n.to_string(),
        Value::Real(n) => n.to_string(),
        Value::String(s) => s.trim_end_matches('\0').to_string(),
        Value::Date(d) => d.to_xml_format(),
        Value::Uid(u) => u.get().to_string(),
        Value::Data(bytes) => {
            let trimmed = bytes.strip_suffix(&[0]).unwrap_or(bytes);
            match std::str::from_utf8(trimmed) {
                Ok(text)
                    if !text.is_empty() && text.bytes().all(|b| (b' '..=b'~').contains(&b)) =>
                {
                    text.into()
                }
                _ => bytes.iter().map(|b| format!("{b:02x}")).collect(),
            }
        }
        other => format!("{other:?}"),
    }
}

fn flatten(path: &str, value: &Value, rows: &mut Vec<(String, String)>) {
    let join = |key: &str| match path {
        "" => key.to_string(),
        _ => format!("{path} › {key}"),
    };
    match value {
        Value::Dictionary(dict) => {
            for (key, value) in dict {
                flatten(&join(key), value, rows);
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                flatten(&join(&(index + 1).to_string()), value, rows);
            }
        }
        _ => rows.push((path.to_string(), show(value))),
    }
}

fn identity(root: &Dictionary) -> Section {
    Section {
        title: "Identidad".into(),
        rows: IDENTITY
            .iter()
            .filter_map(|(key, label)| Some((label.to_string(), show(root.get(key)?))))
            .collect(),
    }
}

async fn lockdown(provider: &UsbmuxdProvider, udid: &str) -> Result<Vec<Section>, String> {
    let text = |e: idevice::IdeviceError| e.to_string();
    let mut mux = UsbmuxdConnection::default().await.map_err(text)?;
    let pairing = mux.get_pair_record(udid).await.map_err(text)?;
    let mut client = LockdownClient::connect(provider).await.map_err(text)?;
    client.start_session(&pairing).await.map_err(text)?;

    let root = client.get_value(None, None).await.map_err(text)?;
    let mut sections = Vec::new();
    if let Some(dict) = root.as_dictionary() {
        sections.push(identity(dict));
    }
    sections.push(Section::new("Sistema (lockdown)", &root));
    for domain in DOMAINS {
        // Most domains are absent on some iOS versions; that is not an error to report.
        if let Ok(value) = client.get_value(None, Some(domain)).await {
            sections.push(Section::new(*domain, &value));
        }
    }
    Ok(sections)
}

async fn diagnostics(provider: &UsbmuxdProvider) -> Result<Vec<Section>, String> {
    let connect = || async {
        DiagnosticsRelayClient::connect(provider)
            .await
            .map_err(|e| e.to_string())
    };
    let mut client = connect().await?;
    let mut sections = Vec::new();
    let mut add = |title: &str, dict: Option<Dictionary>| {
        if let Some(dict) = dict {
            sections.push(Section::new(title, &Value::Dictionary(dict)));
        }
    };

    if let Ok(dict) = client.all().await {
        add("Diagnóstico completo", dict);
    }
    if let Ok(dict) = client.nand().await {
        add("Memoria NAND", dict);
    }
    if let Ok(dict) = client.wifi().await {
        add("Wi-Fi", dict);
    }
    match client
        .ioregistry(None, Some("AppleSmartBattery"), None)
        .await
    {
        Ok(dict) => add("Hardware · Batería", dict),
        Err(_) => client = connect().await?,
    }
    for class in REGISTRY_CLASSES {
        match client.ioregistry(None, None, Some(class)).await {
            Ok(dict) => add(&format!("Hardware · {class}"), dict),
            // A refused class can leave the connection unusable.
            Err(_) => client = connect().await?,
        }
    }
    Ok(sections)
}

async fn secure_properties(provider: &UsbmuxdProvider) -> Result<Vec<Section>, String> {
    let text = |e: idevice::IdeviceError| e.to_string();
    let proxy = CoreDeviceProxy::connect(provider).await.map_err(text)?;
    let port = proxy.tunnel_info().server_rsd_port;
    let mut handle = proxy
        .create_software_tunnel()
        .map_err(text)?
        .to_async_handle();
    let stream = handle.connect(port).await.map_err(|e| e.to_string())?;
    let handshake = RsdHandshake::new(stream).await.map_err(text)?;
    let mut services: Vec<_> = handshake.services.into_keys().collect();
    services.sort();
    Ok(vec![
        Section::new(
            "Chip y seguridad (RemoteXPC)",
            &Value::Dictionary(handshake.properties.into_iter().collect()),
        ),
        Section {
            title: "Servicios internos".into(),
            rows: services.into_iter().map(|s| (s, String::new())).collect(),
        },
    ])
}

async fn watches(provider: &UsbmuxdProvider) -> Result<Vec<Section>, String> {
    // The phone closes this service after each answer, so every question needs a connection.
    let connect = || async {
        CompanionProxy::connect(provider)
            .await
            .map_err(|e| e.to_string())
    };
    let mut sections = Vec::new();
    let paired = connect()
        .await?
        .get_device_registry()
        .await
        .map_err(|e| e.to_string())?;
    for udid in paired {
        let mut rows = vec![("UDID".to_string(), udid.clone())];
        for key in WATCH_KEYS {
            if let Ok(value) = connect().await?.get_value(udid.clone(), *key).await {
                rows.push((key.to_string(), show(&value)));
            }
        }
        sections.push(Section {
            title: "Apple Watch vinculado".into(),
            rows,
        });
    }
    Ok(sections)
}

async fn activation(provider: &UsbmuxdProvider) -> Result<Vec<Section>, String> {
    let state = MobileActivationdClient::new(provider)
        .state()
        .await
        .map_err(|e| e.to_string())?;
    Ok(vec![Section {
        title: "Servidor de activación".into(),
        rows: vec![("Estado".into(), state)],
    }])
}

/// Reads every source at once. A source that fails is listed with its error.
pub async fn read_report(udid: Option<&str>) -> Result<Vec<Section>, IosError> {
    let (provider, device) = connect_provider(udid).await?;
    let (a, b, c, d, e) = tokio::join!(
        lockdown(&provider, &device.udid),
        activation(&provider),
        secure_properties(&provider),
        watches(&provider),
        diagnostics(&provider),
    );
    let mut report = Vec::new();
    for (name, part) in [
        ("Sistema", a),
        ("Activación", b),
        ("Chip y seguridad", c),
        ("Apple Watch", d),
        ("Diagnóstico y hardware", e),
    ] {
        match part {
            Ok(sections) => report.extend(sections),
            Err(error) => report.push(Section::failed(name, error)),
        }
    }
    report.retain(|section| !section.rows.is_empty());
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_nested_values_into_rows() {
        let mut inner = Dictionary::new();
        inner.insert("Serial".into(), Value::Data(b"ABC123\0".to_vec()));
        inner.insert("Raw".into(), Value::Data(vec![0xde, 0xad]));
        let mut root = Dictionary::new();
        root.insert("On".into(), Value::Boolean(true));
        root.insert("Cam".into(), Value::Array(vec![Value::Dictionary(inner)]));
        let rows = Section::new("t", &Value::Dictionary(root)).rows;
        let row = |k: &str, v: &str| (k.to_string(), v.to_string());
        assert_eq!(
            rows,
            [
                row("On", "Sí"),
                row("Cam › 1 › Serial", "ABC123"),
                row("Cam › 1 › Raw", "dead"),
            ]
        );
    }

    #[tokio::test]
    #[ignore = "needs a paired iPhone on USB"]
    async fn reads_the_connected_iphone() {
        let start = std::time::Instant::now();
        let report = read_report(None).await.expect("report");
        for section in &report {
            let error = section.rows.iter().find(|r| r.0 == "No disponible");
            println!("{:5} {} {error:?}", section.rows.len(), section.title);
        }
        let rows: usize = report.iter().map(|s| s.rows.len()).sum();
        let bytes = serde_json::to_string(&report).unwrap().len();
        println!("{rows} rows, {bytes} bytes in {:?}", start.elapsed());
        assert!(rows > 500);
    }
}
