//! Moves the PC to the access point of its own network that is on an AirDrop channel. Routers
//! with several bands use one name for all of them, and iwd picks whichever it likes.
//! Needs the setup in `packaging/iwd`.

use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::sleep;

/// Channels 44, 149 and 6, in MHz.
const AIRDROP_FREQUENCIES: [&str; 3] = ["5220", "5745", "2437"];
const WEAKEST_SIGNAL: f32 = -75.0;

const IWD: &str = "net.connman.iwd";
const STATION: &str = "net.connman.iwd.Station";
const STATION_DEBUG: &str = "net.connman.iwd.StationDebug";

#[derive(Debug, Default, PartialEq)]
struct Bss {
    id: String,
    ssid: String,
    frequency: String,
    signal: f32,
}

/// Moves the current connection to an AirDrop channel, without disconnecting.
pub async fn use_airdrop_channel(interface: &str) -> Result<(), String> {
    let link = output("iw", &["dev", interface, "link"]).await?;
    let ssid = field(&link, "SSID:").ok_or("El Wi-Fi no está conectado")?;
    let station = station(interface).await?;

    // Fails if a scan is already running, which is as good
    let _ = busctl(&["call", IWD, &station, STATION, "Scan"]).await;
    sleep(Duration::from_secs(5)).await;
    let scan = output("iw", &["dev", interface, "scan", "dump"]).await?;
    let target = best(&parse_scan(&scan), ssid).ok_or(
        "Tu red Wi-Fi no emite en ningún canal que use AirDrop (44, 149 o 6) con buena señal",
    )?;

    let octets: Vec<String> = target.split(':').map(|o| format!("0x{o}")).collect();
    let mut call = vec!["call", IWD, &station, STATION_DEBUG, "Roam", "ay", "6"];
    call.extend(octets.iter().map(String::as_str));
    busctl(&call).await.map_err(|e| {
        format!("No se pudo elegir el canal; falta la configuración de packaging/iwd ({e})")
    })?;

    for _ in 0..30 {
        sleep(Duration::from_millis(500)).await;
        let link = output("iw", &["dev", interface, "link"]).await?;
        let state = output("nmcli", &["-g", "GENERAL.STATE", "dev", "show", interface]).await?;
        if link.contains(&target) && state.starts_with("100") {
            return Ok(());
        }
    }
    Err("El Wi-Fi no llegó a conectarse en el canal de AirDrop".into())
}

/// The D-Bus path of the interface in iwd.
async fn station(interface: &str) -> Result<String, String> {
    let tree = busctl(&["tree", "--list", IWD]).await?;
    for path in tree.lines().filter(|l| l.matches('/').count() == 5) {
        let name = busctl(&["get-property", IWD, path, "net.connman.iwd.Device", "Name"]).await;
        if name.is_ok_and(|n| n.trim() == format!("s \"{interface}\"")) {
            return Ok(path.to_string());
        }
    }
    Err("iwd no gestiona esta tarjeta Wi-Fi".into())
}

fn field<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|l| l.trim().strip_prefix(name))
        .map(str::trim)
}

fn parse_scan(scan: &str) -> Vec<Bss> {
    let mut found: Vec<Bss> = Vec::new();
    for line in scan.lines() {
        if let Some(rest) = line.strip_prefix("BSS ") {
            found.push(Bss {
                id: rest.chars().take(17).collect(),
                ..Bss::default()
            });
        }
        let Some(bss) = found.last_mut() else {
            continue;
        };
        let line = line.trim();
        if let Some(value) = line.strip_prefix("freq: ") {
            bss.frequency = value.split('.').next().unwrap_or_default().to_string();
        } else if let Some(value) = line.strip_prefix("signal: ") {
            let dbm = value.split(' ').next().unwrap_or_default();
            bss.signal = dbm.parse().unwrap_or(f32::MIN);
        } else if let Some(value) = line.strip_prefix("SSID: ") {
            bss.ssid = value.to_string();
        }
    }
    found
}

/// 5 GHz first: there the iPhone gives AirDrop more time.
fn best(found: &[Bss], ssid: &str) -> Option<String> {
    AIRDROP_FREQUENCIES.iter().find_map(|frequency| {
        found
            .iter()
            .filter(|b| b.ssid == ssid && b.frequency == *frequency && b.signal > WEAKEST_SIGNAL)
            .max_by(|a, b| a.signal.total_cmp(&b.signal))
            .map(|b| b.id.clone())
    })
}

async fn busctl(args: &[&str]) -> Result<String, String> {
    output("busctl", args).await
}

async fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| format!("No se pudo ejecutar {program}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "moves the Wi-Fi of this computer to another band"]
    async fn moves_to_an_airdrop_channel() {
        use_airdrop_channel("wlan0").await.unwrap();
        let link = output("iw", &["dev", "wlan0", "link"]).await.unwrap();
        assert!(AIRDROP_FREQUENCIES.iter().any(|f| link.contains(f)));
    }

    const SCAN: &str = "BSS 00:00:00:00:00:01(on wlan0) -- associated
\tfreq: 5500.0
\tsignal: -56.00 dBm
\tSSID: Home
BSS 00:00:00:00:00:02(on wlan0)
\tfreq: 5220.0
\tsignal: -84.00 dBm
\tSSID: Home
BSS 00:00:00:00:00:03(on wlan0)
\tfreq: 5220.0
\tsignal: -59.00 dBm
\tSSID: Home
BSS 00:00:00:00:00:04(on wlan0)
\tfreq: 5220.0
\tsignal: -30.00 dBm
\tSSID: Neighbour
";

    #[test]
    fn picks_the_strongest_access_point_of_the_same_network() {
        let found = parse_scan(SCAN);
        assert_eq!(best(&found, "Home").unwrap(), "00:00:00:00:00:03");
        assert_eq!(best(&found[..2], "Home"), None);
        assert_eq!(best(&found, "Other"), None);
    }
}
