//! The phone's unified system log, live over USB.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use idevice::services::os_trace_relay::{LogLevel, OsTraceLog, OsTraceRelayClient};
use idevice::IdeviceService;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::{connect_provider, IosError};

const BATCH: Duration = Duration::from_millis(250);
/// The phone can write over 1 MB per second. At this size the file becomes `.log.1`, replacing the
/// previous one, so a recording never takes more than twice this.
const MAX_FILE: u64 = 512 * 1024 * 1024;

pub fn log_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/iphone-master/logs")
}

/// New log file that only this user can read: system logs hold personal data.
pub fn create_log(name: &str) -> std::io::Result<(std::fs::File, PathBuf)> {
    let dir = log_dir();
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let path = dir.join(format!("{name}-{stamp}.log"));
    Ok((open_private(&path)?, path))
}

fn open_private(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
}

struct LogWriter {
    out: std::io::BufWriter<std::fs::File>,
    path: PathBuf,
    written: u64,
    max: u64,
}

impl LogWriter {
    fn new(path: &Path, max: u64) -> std::io::Result<Self> {
        Ok(Self {
            out: std::io::BufWriter::new(open_private(path)?),
            path: path.to_path_buf(),
            written: 0,
            max,
        })
    }

    fn line(&mut self, line: &str) -> std::io::Result<()> {
        if self.written >= self.max {
            self.out.flush()?;
            std::fs::rename(&self.path, self.path.with_extension("log.1"))?;
            *self = Self::new(&self.path, self.max)?;
        }
        self.written += line.len() as u64 + 1;
        writeln!(self.out, "{line}")
    }
}

/// idevice 0.1.69 stores the microseconds of the phone as if they were nanoseconds.
fn device_time(raw: chrono::NaiveDateTime) -> chrono::DateTime<chrono::Utc> {
    let raw = raw.and_utc();
    let micros = i64::from(raw.timestamp_subsec_nanos());
    raw + chrono::TimeDelta::nanoseconds(micros * 999)
}

fn format_line(log: &OsTraceLog) -> String {
    let level = match log.level {
        LogLevel::Notice => "aviso",
        LogLevel::Info => "info",
        LogLevel::Debug => "debug",
        LogLevel::Error => "ERROR",
        LogLevel::Fault => "FALLO",
    };
    let base = |path: &str| {
        Path::new(path.trim_end_matches('\0'))
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let label = log
        .label
        .as_ref()
        .map(|l| {
            let clean = |s: &str| s.trim_end_matches('\0').to_string();
            format!(" [{}:{}]", clean(&l.subsystem), clean(&l.category))
        })
        .unwrap_or_default();
    format!(
        "{} {level} {}[{}]{label} {}",
        device_time(log.timestamp)
            .with_timezone(&chrono::Local)
            .format("%H:%M:%S%.3f"),
        base(&log.filename),
        log.pid,
        log.message.trim_end_matches('\0').replace('\n', " ⏎ "),
    )
}

/// Writes every line to the file at `path` and hands them over in batches, until `stop` changes.
pub async fn follow<F>(
    udid: Option<&str>,
    path: &Path,
    mut stop: watch::Receiver<bool>,
    mut on_batch: F,
) -> Result<(), IosError>
where
    F: FnMut(Vec<String>),
{
    let protocol = |e: idevice::IdeviceError| IosError::Protocol(format!("Logs del iPhone: {e}"));
    let disk = |e: std::io::Error| IosError::Protocol(format!("Archivo de log: {e}"));
    let (provider, _) = connect_provider(udid).await?;
    let client = OsTraceRelayClient::connect(&provider)
        .await
        .map_err(protocol)?;
    let mut receiver = client.start_trace(None).await.map_err(protocol)?;
    let mut file = LogWriter::new(path, MAX_FILE).map_err(disk)?;
    let mut batch = Vec::new();
    let mut deadline = Instant::now() + BATCH;

    loop {
        // `next` is not cancel-safe, so only leaving for good may interrupt it.
        let log = tokio::select! {
            _ = stop.changed() => break,
            log = receiver.next() => log,
        };
        match log {
            Ok(log) => {
                let line = format_line(&log);
                file.line(&line).map_err(disk)?;
                batch.push(line);
            }
            Err(e) => {
                file.out.flush().map_err(disk)?;
                on_batch(batch);
                return Err(protocol(e));
            }
        }
        if Instant::now() >= deadline {
            file.out.flush().map_err(disk)?;
            on_batch(std::mem::take(&mut batch));
            deadline = Instant::now() + BATCH;
        }
    }
    file.out.flush().map_err(disk)?;
    on_batch(batch);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fraction_of_a_second_is_read_as_microseconds() {
        let raw = chrono::DateTime::from_timestamp(5, 250_000).unwrap();
        let fixed = device_time(raw.naive_utc());
        assert_eq!(fixed.timestamp_millis(), 5_250);
    }

    #[test]
    fn a_full_log_moves_aside_and_starts_again() {
        let path = std::env::temp_dir().join(format!("{}.log", uuid::Uuid::new_v4()));
        let mut log = LogWriter::new(&path, 8).unwrap();
        for line in ["first", "second", "third"] {
            log.line(line).unwrap();
        }
        log.out.flush().unwrap();
        let old = path.with_extension("log.1");
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "first\nsecond\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "third\n");
        std::fs::remove_file(old).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    #[ignore = "needs a paired iPhone on USB"]
    async fn follows_the_connected_iphone() {
        let path = std::env::temp_dir().join(format!("{}.log", uuid::Uuid::new_v4()));
        let (stop, stopped) = watch::channel(false);
        let mut lines = 0;
        let (result, _) = tokio::join!(
            follow(None, &path, stopped, |batch| lines += batch.len()),
            async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                stop.send(true).unwrap();
            }
        );
        let saved = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        println!("{lines} lines, {} bytes, {result:?}", saved.len());
        assert!(lines > 0 && saved.lines().count() == lines);
    }
}
