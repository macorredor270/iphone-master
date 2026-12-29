//! AirDrop through [owly](https://github.com/t4t5/owly), whose system service shares the
//! Wi-Fi card with the current connection. It refuses to start on a card where owly would have
//! to disconnect Wi-Fi, and may first move the PC to another band of its own network ([`wifi`]).

mod wifi;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use tokio::sync::mpsc::UnboundedReceiver;

const OWLY: &str = "owly";
const NOT_INSTALLED: &str =
    "Falta owly, el servicio que hace AirDrop sin cortar el Wi-Fi. Instálalo con `makepkg -si` en packaging/owly";

/// One line of `owly receive --json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "event", rename_all = "lowercase")]
pub enum Event {
    Ready,
    Request {
        id: u64,
        sender: String,
        items: Vec<String>,
    },
    Withdrawn {
        id: u64,
    },
    Received {
        paths: Vec<PathBuf>,
    },
    Urls {
        urls: Vec<String>,
    },
    Failed {
        reason: String,
    },
    #[serde(skip)]
    Log(String),
    #[serde(other)]
    Unknown,
}

/// A nearby device that accepts files, from `owly browse --json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub address: String,
}

/// Answer to the [`Event::Request`] with this id.
#[derive(Debug, Serialize)]
pub struct Answer {
    pub id: u64,
    pub accept: bool,
}

pub fn default_download_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Downloads").join("AirDrop")
}

/// Whether AirDrop can run here with Wi-Fi still connected, and on which channel.
pub async fn check() -> Result<String, String> {
    let report = doctor().await?;
    if wrong_channel(&report) {
        return Ok("Listo · al activarlo, el Wi-Fi pasará a un canal que use AirDrop".into());
    }
    verdict(&report)
}

fn wrong_channel(report: &Value) -> bool {
    report["mode"] == "shared" && report["missing"][0]["id"] == "radio"
}

async fn doctor() -> Result<Value, String> {
    let out = Command::new(OWLY)
        .args(["doctor", "--json"])
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => NOT_INSTALLED.to_string(),
            _ => format!("No se pudo ejecutar owly: {e}"),
        })?;
    serde_json::from_slice(&out.stdout).map_err(|e| format!("Respuesta de owly no válida: {e}"))
}

fn verdict(report: &Value) -> Result<String, String> {
    let mode = report["mode"].as_str().unwrap_or_default();
    if let Some(problem) = report["missing"].get(0) {
        let say = problem["say"].as_str().unwrap_or("motivo desconocido");
        return Err(if mode == "shared" && problem["id"] == "radio" {
            format!(
                "El router debe emitir en el canal 44 (también sirven 149 y 6). owly dice: {say}"
            )
        } else {
            format!("owly dice: {say}")
        });
    }
    if !matches!(mode, "shared" | "concurrent") {
        return Err(format!(
            "Con esta tarjeta AirDrop cortaría el Wi-Fi (modo {mode:?}), así que no se activa"
        ));
    }
    Ok(match report["channel"].as_u64() {
        Some(channel) => format!("Listo sin cortar el Wi-Fi · canal {channel}"),
        None => "Listo sin cortar el Wi-Fi".into(),
    })
}

/// Makes this computer visible as `name` until `answers` is closed, saving files in `dir`.
pub async fn receive(
    name: &str,
    dir: &Path,
    mut answers: UnboundedReceiver<Answer>,
    mut on_event: impl FnMut(Event),
) -> Result<(), String> {
    let mut report = doctor().await?;
    if wrong_channel(&report) {
        let interface = report["station"].as_str().unwrap_or("wlan0");
        wifi::use_airdrop_channel(interface).await?;
        report = doctor().await?;
    }
    verdict(&report)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;

    // owlyd gives the radio back when this process ends, however it ends.
    let mut radio = Process::spawn(owly().args(["radio", "up", "--json"]))?;
    tokio::time::timeout(Duration::from_secs(30), radio.ready())
        .await
        .map_err(|_| "owly no levantó la radio en 30 segundos".to_string())??;

    let mut receiver = Process::spawn(
        owly()
            .args(["receive", "--json", "--name", name, "--dir"])
            .arg(dir)
            .stdin(Stdio::piped()),
    )?;
    let mut stdin = receiver.child.stdin.take().expect("stdin is piped");

    loop {
        tokio::select! {
            answer = answers.recv() => {
                let Some(answer) = answer else { return Ok(()) };
                let line = serde_json::to_string(&answer).expect("answer serializes") + "\n";
                stdin
                    .write_all(line.as_bytes())
                    .await
                    .map_err(|e| format!("owly dejó de escuchar: {e}"))?;
            }
            event = receiver.next() => on_event(event?),
            event = radio.next() => on_event(event?),
        }
    }
}

/// Lists the devices that accept AirDrop right now. [`receive`] must be running.
pub async fn browse(name: &str) -> Result<Vec<Peer>, String> {
    let out = run(owly().args(["browse", "--json", "--seconds", "15", "--name", name])).await?;
    out.lines()
        .map(|line| serde_json::from_str(line).map_err(|e| format!("Respuesta no válida: {e}")))
        .collect()
}

/// Sends `files` to the [`Peer`] with this id. [`receive`] must be running. `progress` gets the
/// bytes sent and the total, both 0 when the other side accepts. Dropping the future cancels it.
pub async fn send(
    name: &str,
    peer_id: &str,
    files: &[PathBuf],
    mut progress: impl FnMut(u64, u64),
) -> Result<(), String> {
    let mut child = owly()
        .args(["send", "--name", name, "--to", peer_id, "--"])
        .args(files)
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar owly: {e}"))?;
    let mut stderr = child.stderr.take().expect("stderr is piped");
    let (mut pending, mut chunk) = (Vec::new(), [0; 4096]);
    let mut reason = String::new();
    loop {
        let read = stderr.read(&mut chunk).await.map_err(|e| e.to_string())?;
        pending.extend_from_slice(&chunk[..read]);
        if read == 0 {
            pending.push(b'\n');
        }
        // owly redraws its progress line with carriage returns.
        while let Some(end) = pending.iter().position(|b| matches!(b, b'\r' | b'\n')) {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line).trim().to_string();
            if line == "accepted" {
                progress(0, 0);
            } else if let Some((sent, total)) = progress_line(&line) {
                progress(sent, total);
            } else if !line.is_empty() {
                reason = line;
            }
        }
        if read == 0 {
            break;
        }
    }
    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() {
        return Ok(());
    }
    Err(if reason.is_empty() {
        "owly terminó con un error".into()
    } else {
        reason
    })
}

fn progress_line(line: &str) -> Option<(u64, u64)> {
    let (sent, total) = line.strip_suffix(" bytes")?.split_once(" / ")?;
    Some((sent.parse().ok()?, total.parse().ok()?))
}

/// owly, told to stop if this app dies without stopping it.
fn owly() -> Command {
    let mut cmd = Command::new("setpriv");
    cmd.args(["--pdeathsig", "TERM", OWLY])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    cmd
}

async fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd
        .output()
        .await
        .map_err(|e| format!("No se pudo ejecutar owly: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let reason = stderr.lines().chain(stdout.lines()).last();
    Err(reason.unwrap_or("owly terminó con un error").to_string())
}

struct Process {
    child: Child,
    stdout: Lines<BufReader<ChildStdout>>,
    stderr: Lines<BufReader<ChildStderr>>,
    last_error: String,
}

impl Process {
    fn spawn(cmd: &mut Command) -> Result<Self, String> {
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("No se pudo ejecutar owly: {e}"))?;
        let stdout = child.stdout.take().expect("stdout is piped");
        let stderr = child.stderr.take().expect("stderr is piped");
        Ok(Self {
            child,
            stdout: BufReader::new(stdout).lines(),
            stderr: BufReader::new(stderr).lines(),
            last_error: "owly se detuvo".into(),
        })
    }

    async fn ready(&mut self) -> Result<(), String> {
        while self.next().await? != Event::Ready {}
        Ok(())
    }

    /// The next event or log line; an error once the process ends.
    async fn next(&mut self) -> Result<Event, String> {
        tokio::select! {
            biased;
            Ok(Some(line)) = self.stderr.next_line() => {
                self.last_error.clone_from(&line);
                Ok(Event::Log(line))
            }
            line = self.stdout.next_line() => match line {
                Ok(Some(line)) => serde_json::from_str(&line)
                    .map_err(|e| format!("Respuesta de owly no válida: {e}")),
                _ => {
                    while let Ok(Some(line)) = self.stderr.next_line().await {
                        self.last_error = line;
                    }
                    Err(self.last_error.clone())
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_runs_when_wifi_stays_connected() {
        let ready = |mode: &str| verdict(&json!({"mode": mode, "channel": 44, "missing": []}));
        assert!(ready("shared").unwrap().contains("canal 44"));
        assert!(ready("concurrent").is_ok());
        assert!(ready("exclusive").is_err());
        assert!(ready("active-monitor").is_err());
        assert!(verdict(&json!({})).is_err());
    }

    #[test]
    fn a_wrong_router_channel_says_what_to_change() {
        let report = json!({
            "mode": "shared",
            "channel": null,
            "missing": [{"id": "radio", "say": "Wi-Fi is on channel 100"}],
        });
        assert!(verdict(&report).unwrap_err().contains("canal 44"));
    }

    #[test]
    fn reads_the_receiver_events() {
        let event = |line: &str| serde_json::from_str::<Event>(line).unwrap();
        assert_eq!(event(r#"{"event":"ready"}"#), Event::Ready);
        assert_eq!(
            event(r#"{"event":"request","id":7,"sender":"iPhone","items":["a.jpg"],"timeout":15}"#),
            Event::Request {
                id: 7,
                sender: "iPhone".into(),
                items: vec!["a.jpg".into()]
            }
        );
        assert_eq!(
            event(r#"{"event":"received","id":7,"paths":["/tmp/a.jpg"]}"#),
            Event::Received {
                paths: vec!["/tmp/a.jpg".into()]
            }
        );
        assert_eq!(
            event(r#"{"event":"new-in-a-later-version","x":1}"#),
            Event::Unknown
        );
    }

    #[test]
    fn reads_send_progress() {
        assert_eq!(
            progress_line("65536 / 1048576 bytes"),
            Some((65_536, 1_048_576))
        );
        assert_eq!(progress_line("the receiver declined"), None);
    }
}
