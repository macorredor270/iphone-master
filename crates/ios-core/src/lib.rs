pub mod backup;
pub mod control;
pub mod files;
pub mod lab;
pub mod recovery;
pub mod report;
pub mod screen;
pub mod syslog;
pub mod video;

use futures::StreamExt;
use idevice::provider::UsbmuxdProvider;
use idevice::services::diagnostics_relay::DiagnosticsRelayClient;
use idevice::services::lockdown::LockdownClient;
use idevice::usbmuxd::{
    Connection, UsbmuxdAddr, UsbmuxdConnection, UsbmuxdDevice, UsbmuxdListenEvent,
};
use idevice::IdeviceService;
use plist::Value;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

const CLIENT_LABEL: &str = "iphone-master";

#[derive(Debug, Error)]
pub enum IosError {
    #[error("No se pudo conectar con usbmuxd (¿está corriendo el servicio usbmuxd?): {0}")]
    Usbmuxd(String),
    #[error("No hay ningún iPhone o iPad conectado por USB")]
    NoDevice,
    #[error("Dispositivo no emparejado: desbloquea tu iPhone y pulsa 'Confiar en este ordenador'")]
    NotPaired,
    #[error("Error de protocolo iOS: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatteryDiagnostics {
    pub level_percent: i32,
    pub is_charging: bool,
    pub fully_charged: bool,
    pub cycle_count: i32,
    pub design_capacity_mah: i32,
    pub max_capacity_mah: i32,
    pub health_percent: i32,
    pub temperature_c: Option<f64>,
    pub voltage_mv: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
}

impl StorageInfo {
    pub fn total_gb(&self) -> f64 {
        self.total_bytes as f64 / 1_000_000_000.0
    }

    pub fn used_gb(&self) -> f64 {
        self.used_bytes as f64 / 1_000_000_000.0
    }

    pub fn free_gb(&self) -> f64 {
        self.available_bytes as f64 / 1_000_000_000.0
    }

    pub fn used_ratio(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.used_bytes as f64 / self.total_bytes as f64).clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub udid: String,
    pub device_id: u32,
    pub connection_type: String,
    pub paired: bool,
    pub device_name: String,
    pub product_type: String,
    pub model_name: String,
    pub ios_version: String,
    pub build_version: String,
    pub serial_number: String,
    pub cpu_arch: String,
    pub hardware_model: String,
    pub screen_width: u32,
    pub screen_height: u32,
    pub battery: BatteryDiagnostics,
    pub storage: StorageInfo,
}

#[derive(Debug, Clone)]
pub enum HotplugEvent {
    Attached { udid: String, connection: String },
    Detached { device_id: u64 },
}

pub async fn list_devices() -> Result<Vec<UsbmuxdDevice>, IosError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;
    mux.get_devices()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))
}

fn connection_label(conn: &Connection) -> String {
    match conn {
        Connection::Usb => "USB".to_string(),
        Connection::Network(ip) => format!("Wi-Fi ({ip})"),
        Connection::Unknown(s) => s.clone(),
    }
}

fn pick_preferred_device(devices: Vec<UsbmuxdDevice>, udid: Option<&str>) -> Option<UsbmuxdDevice> {
    if let Some(target) = udid {
        if let Some(dev) = devices.iter().find(|d| d.udid == target) {
            return Some(dev.clone());
        }
    }
    // Prefer USB over Wi-Fi when both are reported for the same iPhone
    devices
        .iter()
        .find(|d| matches!(d.connection_type, Connection::Usb))
        .cloned()
        .or_else(|| devices.into_iter().next())
}

pub(crate) async fn connect_provider(
    udid: Option<&str>,
) -> Result<(UsbmuxdProvider, UsbmuxdDevice), IosError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;
    let devices = mux
        .get_devices()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let device = pick_preferred_device(devices, udid).ok_or(IosError::NoDevice)?;
    let provider = device.to_provider(UsbmuxdAddr::default(), CLIENT_LABEL);
    Ok((provider, device))
}

pub async fn read_device_snapshot(udid: Option<&str>) -> Result<(DeviceSnapshot, usize), IosError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;

    let devices = mux
        .get_devices()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    let count = devices.len();
    let device = pick_preferred_device(devices, udid).ok_or(IosError::NoDevice)?;

    let mut snap = DeviceSnapshot {
        udid: device.udid.clone(),
        device_id: device.device_id,
        connection_type: connection_label(&device.connection_type),
        ..Default::default()
    };

    let provider = device.to_provider(UsbmuxdAddr::default(), CLIENT_LABEL);
    let mut lockdown = LockdownClient::connect(&provider)
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    // Basic info available even before pairing session
    if let Ok(val) = lockdown.get_value(None, None).await {
        populate_lockdown_basic(&mut snap, &val);
    }

    // Try starting an encrypted session with existing pair record
    if let Ok(pair_record) = mux.get_pair_record(&device.udid).await {
        if lockdown.start_session(&pair_record).await.is_ok() {
            snap.paired = true;

            if let Ok(val) = lockdown.get_value(None, None).await {
                populate_lockdown_basic(&mut snap, &val);
            }

            if let Ok(disk_val) = lockdown.get_value(None, Some("com.apple.disk_usage")).await {
                populate_storage(&mut snap.storage, &disk_val);
            }

            if let Ok(batt_val) = lockdown
                .get_value(None, Some("com.apple.mobile.battery"))
                .await
            {
                populate_basic_battery(&mut snap.battery, &batt_val);
            }

            // Deep battery diagnostics (cycles, design capacity, real health, temp, voltage)
            if let Ok(mut diag) = DiagnosticsRelayClient::connect(&provider).await {
                if let Ok(Some(gauge)) = diag.gasguage().await {
                    populate_gas_gauge(&mut snap.battery, &gauge);
                }
                if let Ok(Some(ioreg)) =
                    diag.ioregistry(None, Some("AppleSmartBattery"), None).await
                {
                    populate_smart_battery(&mut snap.battery, &ioreg);
                }
                let _ = diag.goodbye().await;
            }
        }
    }

    if snap.model_name.is_empty() && !snap.product_type.is_empty() {
        snap.model_name = friendly_model_name(&snap.product_type);
    }

    Ok((snap, count))
}

pub async fn pair_device(udid: Option<&str>) -> Result<String, IosError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;

    let devices = mux
        .get_devices()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let device = pick_preferred_device(devices, udid).ok_or(IosError::NoDevice)?;

    let provider = device.to_provider(UsbmuxdAddr::default(), CLIENT_LABEL);
    let mut lockdown = LockdownClient::connect(&provider)
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    let buid = mux
        .get_buid()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let host_id = Uuid::new_v4().to_string().to_uppercase();

    let mut pair_record = lockdown
        .pair(host_id, buid, Some("iPhone Master (Linux)"))
        .await
        .map_err(|e| {
            IosError::Protocol(format!(
                "Emparejamiento fallido ({e}). Desbloquea el iPhone y pulsa Confiar."
            ))
        })?;

    pair_record.udid = Some(device.udid.clone());
    let serialized = pair_record
        .serialize()
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    mux.save_pair_record(&device.udid, serialized)
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    Ok(device.udid)
}

pub async fn restart_device(udid: Option<&str>) -> Result<(), IosError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;
    let devices = mux
        .get_devices()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let device = pick_preferred_device(devices, udid).ok_or(IosError::NoDevice)?;

    let provider = device.to_provider(UsbmuxdAddr::default(), CLIENT_LABEL);
    let mut diag = DiagnosticsRelayClient::connect(&provider)
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    diag.restart()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let _ = diag.goodbye().await;
    Ok(())
}

pub async fn watch_hotplug<F>(mut on_event: F) -> Result<(), IosError>
where
    F: FnMut(HotplugEvent) + Send,
{
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;

    let mut stream = mux
        .listen()
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;

    while let Some(item) = stream.next().await {
        match item {
            Ok(UsbmuxdListenEvent::Connected(dev)) => {
                on_event(HotplugEvent::Attached {
                    udid: dev.udid,
                    connection: connection_label(&dev.connection_type),
                });
            }
            Ok(UsbmuxdListenEvent::Disconnected(id)) => {
                on_event(HotplugEvent::Detached { device_id: id });
            }
            Err(e) => return Err(IosError::Protocol(e.to_string())),
        }
    }

    Ok(())
}

fn dict_str(dict: &plist::Dictionary, key: &str) -> Option<String> {
    dict.get(key)
        .and_then(|v| v.as_string())
        .map(ToString::to_string)
}

fn dict_u64(dict: &plist::Dictionary, key: &str) -> Option<u64> {
    dict.get(key).and_then(|v| {
        v.as_unsigned_integer()
            .or_else(|| v.as_signed_integer().and_then(|n| u64::try_from(n).ok()))
    })
}

fn dict_i64(dict: &plist::Dictionary, key: &str) -> Option<i64> {
    dict.get(key).and_then(|v| {
        v.as_signed_integer()
            .or_else(|| v.as_unsigned_integer().and_then(|n| i64::try_from(n).ok()))
    })
}

fn dict_bool(dict: &plist::Dictionary, key: &str) -> Option<bool> {
    dict.get(key).and_then(|v| v.as_boolean())
}

fn populate_lockdown_basic(snap: &mut DeviceSnapshot, val: &Value) {
    let Some(dict) = val.as_dictionary() else {
        return;
    };
    if let Some(v) = dict_str(dict, "DeviceName") {
        snap.device_name = v;
    }
    if let Some(v) = dict_str(dict, "ProductType") {
        snap.model_name = friendly_model_name(&v);
        snap.product_type = v;
    }
    if let Some(v) = dict_str(dict, "ProductVersion") {
        snap.ios_version = v;
    }
    if let Some(v) = dict_str(dict, "BuildVersion") {
        snap.build_version = v;
    }
    if let Some(v) = dict_str(dict, "SerialNumber") {
        snap.serial_number = v;
    }
    if let Some(v) = dict_str(dict, "CPUArchitecture") {
        snap.cpu_arch = v;
    }
    if let Some(v) = dict_str(dict, "HardwareModel") {
        snap.hardware_model = v;
    }
    if let (Some(w), Some(h)) = (
        dict_u64(dict, "ScreenWidth"),
        dict_u64(dict, "ScreenHeight"),
    ) {
        snap.screen_width = w as u32;
        snap.screen_height = h as u32;
    }
}

fn populate_storage(storage: &mut StorageInfo, val: &Value) {
    let Some(dict) = val.as_dictionary() else {
        return;
    };
    let total = dict_u64(dict, "TotalDataCapacity")
        .or_else(|| dict_u64(dict, "TotalDiskCapacity"))
        .unwrap_or(0);
    let avail = dict_u64(dict, "TotalDataAvailable")
        .or_else(|| dict_u64(dict, "AmountDataAvailable"))
        .unwrap_or(0);
    storage.total_bytes = total;
    storage.available_bytes = avail;
    storage.used_bytes = total.saturating_sub(avail);
}

fn populate_basic_battery(batt: &mut BatteryDiagnostics, val: &Value) {
    let Some(dict) = val.as_dictionary() else {
        return;
    };
    if let Some(v) = dict_i64(dict, "BatteryCurrentCapacity") {
        batt.level_percent = v as i32;
    }
    if let Some(v) = dict_bool(dict, "BatteryIsCharging") {
        batt.is_charging = v;
    }
    if let Some(v) = dict_bool(dict, "FullyCharged") {
        batt.fully_charged = v;
    }
}

fn populate_gas_gauge(batt: &mut BatteryDiagnostics, dict: &plist::Dictionary) {
    if let Some(v) = dict_i64(dict, "CycleCount") {
        batt.cycle_count = v as i32;
    }
    if let Some(v) = dict_i64(dict, "DesignCapacity") {
        batt.design_capacity_mah = v as i32;
    }
    if let Some(v) = dict_i64(dict, "FullChargeCapacity") {
        if v > 100 && batt.max_capacity_mah == 0 {
            batt.max_capacity_mah = v as i32;
        }
    }
    recompute_battery_health(batt);
}

fn populate_smart_battery(batt: &mut BatteryDiagnostics, dict: &plist::Dictionary) {
    let sub = dict.get("BatteryData").and_then(|v| v.as_dictionary());
    let lookup_i64 = |key: &str| dict_i64(dict, key).or_else(|| sub.and_then(|s| dict_i64(s, key)));

    if let Some(v) = lookup_i64("CycleCount") {
        batt.cycle_count = v as i32;
    }
    if let Some(v) = lookup_i64("DesignCapacity") {
        if v > 100 {
            batt.design_capacity_mah = v as i32;
        }
    }
    if let Some(v) = lookup_i64("NominalChargeCapacity")
        .or_else(|| lookup_i64("AppleRawMaxCapacity"))
        .or_else(|| lookup_i64("FullChargeCapacity"))
    {
        if v > 100 {
            batt.max_capacity_mah = v as i32;
        }
    }
    if let Some(v) = dict_i64(dict, "CurrentCapacity") {
        if batt.level_percent == 0 && (0..=100).contains(&v) {
            batt.level_percent = v as i32;
        }
    }
    if let Some(v) = dict_bool(dict, "IsCharging") {
        batt.is_charging = v;
    }
    if let Some(v) = dict_i64(dict, "Temperature") {
        // AppleSmartBattery reports Temperature in centi-degrees Celsius (e.g. 2950 = 29.50°C)
        batt.temperature_c = Some(v as f64 / 100.0);
    }
    if let Some(v) = dict_i64(dict, "Voltage").or_else(|| dict_i64(dict, "AppleRawBatteryVoltage"))
    {
        batt.voltage_mv = Some(v);
    }
    recompute_battery_health(batt);
}

fn recompute_battery_health(batt: &mut BatteryDiagnostics) {
    if batt.design_capacity_mah > 0 && batt.max_capacity_mah > 0 {
        let pct = ((batt.max_capacity_mah as f64 / batt.design_capacity_mah as f64) * 100.0).round()
            as i32;
        batt.health_percent = pct.clamp(0, 105);
    }
}

pub fn friendly_model_name(product_type: &str) -> String {
    match product_type {
        "iPhone12,1" => "iPhone 11",
        "iPhone12,3" => "iPhone 11 Pro",
        "iPhone12,5" => "iPhone 11 Pro Max",
        "iPhone12,8" => "iPhone SE (2.ª gen.)",
        "iPhone13,1" => "iPhone 12 mini",
        "iPhone13,2" => "iPhone 12",
        "iPhone13,3" => "iPhone 12 Pro",
        "iPhone13,4" => "iPhone 12 Pro Max",
        "iPhone14,2" => "iPhone 13 Pro",
        "iPhone14,3" => "iPhone 13 Pro Max",
        "iPhone14,4" => "iPhone 13 mini",
        "iPhone14,5" => "iPhone 13",
        "iPhone14,6" => "iPhone SE (3.ª gen.)",
        "iPhone14,7" => "iPhone 14",
        "iPhone14,8" => "iPhone 14 Plus",
        "iPhone15,2" => "iPhone 14 Pro",
        "iPhone15,3" => "iPhone 14 Pro Max",
        "iPhone15,4" => "iPhone 15",
        "iPhone15,5" => "iPhone 15 Plus",
        "iPhone16,1" => "iPhone 15 Pro",
        "iPhone16,2" => "iPhone 15 Pro Max",
        "iPhone17,1" => "iPhone 16 Pro",
        "iPhone17,2" => "iPhone 16 Pro Max",
        "iPhone17,3" => "iPhone 16",
        "iPhone17,4" => "iPhone 16 Plus",
        "iPhone17,5" => "iPhone 16e",
        "iPhone18,1" => "iPhone 17 Pro",
        "iPhone18,2" => "iPhone 17 Pro Max",
        "iPhone18,3" => "iPhone 17",
        "iPhone18,4" => "iPhone 17 Air",
        other => other,
    }
    .to_string()
}

#[cfg(test)]
mod real_iphone_smoke {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn smoke_all_usb_features_on_connected_iphone() {
        let (snap, count) = read_device_snapshot(None).await.expect("snapshot");
        println!(
            "[OK] Snapshot: count={count} name={} model={} iOS={} paired={} batt={}% cycles={} health={}% storage={:.1}/{:.1}GB",
            snap.device_name,
            snap.model_name,
            snap.ios_version,
            snap.paired,
            snap.battery.level_percent,
            snap.battery.cycle_count,
            snap.battery.health_percent,
            snap.storage.used_gb(),
            snap.storage.total_gb()
        );
        assert!(snap.paired);

        let dcim = files::list_dir(None, "/DCIM", None)
            .await
            .expect("AFC /DCIM");
        println!("[OK] AFC /DCIM: {} entries", dcim.len());

        let apps = files::list_sharing_apps(None).await.expect("sharing apps");
        println!("[OK] File-sharing apps: {}", apps.len());

        let mut sess = screen::ScreenSession::connect(None)
            .await
            .expect("screen connect");
        let frame = sess.capture_frame().await.expect("screen frame");
        println!(
            "[OK] Screen ({}) frame: {} bytes (png={})",
            sess.engine_name(),
            frame.len(),
            frame.starts_with(b"\x89PNG")
        );
        assert!(frame.len() > 10_000);
    }
}
