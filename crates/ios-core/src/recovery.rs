//! Recovery and DFU: detection through sysfs, entering, leaving and restoring.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use idevice::services::lockdown::LockdownClient;
use idevice::services::mobilebackup2::{FsBackupDelegate, MobileBackup2Client};
use idevice::usbmuxd::UsbmuxdConnection;
use idevice::{IdeviceError, IdeviceService};
use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use crate::{connect_provider, IosError};

const APPLE_VENDOR: &str = "05ac";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecoveryDevice {
    /// `recovery` or `dfu`.
    pub mode: &'static str,
    pub ecid: String,
    pub chip: String,
    pub board: String,
}

fn mode_of(product: &str) -> Option<&'static str> {
    match product {
        "1280" | "1281" | "1282" | "1283" => Some("recovery"),
        "1222" | "1227" => Some("dfu"),
        _ => None,
    }
}

/// Apple's boot stages describe the device as `CPID:8150 BDID:0E ECID:00… IBFL:…`.
fn parse_serial(mode: &'static str, serial: &str) -> RecoveryDevice {
    let field = |name: &str| {
        serial
            .split_whitespace()
            .find_map(|part| part.strip_prefix(name))
            .unwrap_or_default()
            .to_string()
    };
    RecoveryDevice {
        mode,
        ecid: field("ECID:"),
        chip: field("CPID:"),
        board: field("BDID:"),
    }
}

/// First Apple device in recovery or DFU mode on USB. Only reads small sysfs files.
pub fn detect() -> Option<RecoveryDevice> {
    let read = |path: &Path, name: &str| {
        let text = std::fs::read_to_string(path.join(name)).ok()?;
        Some(text.trim().to_string())
    };
    std::fs::read_dir("/sys/bus/usb/devices")
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| read(path, "idVendor").as_deref() == Some(APPLE_VENDOR))
        .find_map(|path| {
            let mode = mode_of(&read(&path, "idProduct")?)?;
            Some(parse_serial(
                mode,
                &read(&path, "serial").unwrap_or_default(),
            ))
        })
}

fn protocol(e: IdeviceError) -> IosError {
    IosError::Protocol(e.to_string())
}

pub async fn enter_recovery(udid: Option<&str>) -> Result<(), IosError> {
    let (provider, device) = connect_provider(udid).await?;
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| IosError::Usbmuxd(e.to_string()))?;
    let pairing = mux
        .get_pair_record(&device.udid)
        .await
        .map_err(|_| IosError::NotPaired)?;
    let mut lockdown = LockdownClient::connect(&provider).await.map_err(protocol)?;
    lockdown.start_session(&pairing).await.map_err(protocol)?;
    lockdown.enter_recovery().await.map_err(protocol)
}

/// Restarts a device in recovery mode into iOS.
pub async fn leave_recovery() -> Result<(), IosError> {
    let output = Command::new("irecovery")
        .arg("-n")
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(Duration::from_secs(20), output)
        .await
        .map_err(|_| IosError::Protocol("irecovery no respondió".into()))?
        .map_err(|e| IosError::Protocol(format!("irecovery: {e}")))?;
    if output.status.success() {
        return Ok(());
    }
    let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(IosError::Protocol(format!("irecovery: {error}")))
}

/// Erases all content and settings, like the option in Settings. Returns once the phone took the
/// order; it then restarts by itself.
pub async fn erase(udid: &str) -> Result<(), IosError> {
    let (provider, device) = connect_provider(Some(udid)).await?;
    if device.udid != udid {
        return Err(IosError::NoDevice);
    }
    let mut client = MobileBackup2Client::connect(&provider)
        .await
        .map_err(protocol)?;
    let workdir = std::env::temp_dir().join(format!("iphone-master-{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&workdir)
        .await
        .map_err(|e| IosError::Protocol(e.to_string()))?;
    let sent = client
        .erase_device_from_path(&workdir, &FsBackupDelegate)
        .await;
    let _ = tokio::fs::remove_dir(&workdir).await;
    match sent {
        // The phone may restart before it answers.
        Ok(()) | Err(IdeviceError::Socket(_)) => Ok(()),
        Err(e) => Err(protocol(e)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Udid(String),
    Ecid(String),
}

/// Downloads the newest signed iOS and installs it. `erase` wipes the phone; without it the data
/// stays. Each output line goes to `on_line`.
pub async fn restore<F>(
    target: &Target,
    erase: bool,
    cache: &Path,
    on_line: F,
) -> Result<(), IosError>
where
    F: Fn(String),
{
    let failed = |e: std::io::Error| IosError::Protocol(format!("idevicerestore: {e}"));
    tokio::fs::create_dir_all(cache).await.map_err(failed)?;
    let mut child = Command::new("idevicerestore")
        .args(restore_args(target, erase))
        .arg("--cache-path")
        .arg(cache)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;

    let (lines, mut output) = mpsc::unbounded_channel();
    if let Some(stdout) = child.stdout.take() {
        forward_lines(stdout, lines.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        forward_lines(stderr, lines);
    }
    let mut last_error = String::new();
    while let Some(line) = output.recv().await {
        if line.contains("ERROR") {
            last_error.clone_from(&line);
        }
        on_line(line);
    }
    let status = child.wait().await.map_err(failed)?;
    if status.success() {
        return Ok(());
    }
    Err(IosError::Protocol(format!(
        "La restauración falló ({status}). {last_error}"
    )))
}

fn restore_args(target: &Target, erase: bool) -> Vec<String> {
    let mut args = vec![
        "--latest".to_string(),
        "--no-input".into(),
        "--plain-progress".into(),
    ];
    if erase {
        args.push("--erase".into());
    }
    match target {
        Target::Udid(udid) => args.extend(["--udid".into(), udid.clone()]),
        Target::Ecid(ecid) => args.extend(["--ecid".into(), format!("0x{ecid}")]),
    }
    args
}

fn forward_lines(
    source: impl AsyncRead + Unpin + Send + 'static,
    to: mpsc::UnboundedSender<String>,
) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(source).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if to.send(line).is_err() {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_boot_stage_descriptors() {
        let serial = "CPID:8150 CPRV:11 CPFM:03 SCEP:01 BDID:0E ECID:000A1B2C3D4E5F60 IBFL:3C";
        let device = parse_serial(mode_of("1281").unwrap(), serial);
        assert_eq!(device.mode, "recovery");
        assert_eq!(device.ecid, "000A1B2C3D4E5F60");
        assert_eq!(
            (device.chip.as_str(), device.board.as_str()),
            ("8150", "0E")
        );
        assert_eq!(mode_of("1227"), Some("dfu"));
        assert_eq!(mode_of("12a8"), None); // A phone running iOS
    }

    #[test]
    fn data_is_only_erased_when_asked() {
        let target = Target::Ecid("1F".into());
        assert!(!restore_args(&target, false).contains(&"--erase".to_string()));
        let args = restore_args(&target, true);
        assert!(args.contains(&"--erase".to_string()));
        assert!(args.ends_with(&["--ecid".to_string(), "0x1F".to_string()]));
    }
}
