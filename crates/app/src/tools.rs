//! Controller actions for the full report, recovery mode, factory reset, the system log and the map.

use core::pin::Pin;
use std::collections::VecDeque;
use std::future::Future;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use ios_core::recovery::{self, Target};
use ios_core::{report, syslog};
use tokio::sync::watch;

use crate::bridge::{append_log, qobject, runtime};

type QtThread = CxxQtThread<qobject::DeviceController>;

/// What the user must type before an action that can lose data.
const ERASE_WORD: &str = "BORRAR";
const UPDATE_WORD: &str = "ACTUALIZAR";

const KEPT_LINES: usize = 20_000;
const SHOWN_LINES: usize = 500;

#[derive(Default)]
pub struct Console {
    lines: VecDeque<String>,
    filter: String,
}

impl Console {
    fn push(&mut self, batch: Vec<String>) {
        self.lines.extend(batch);
        let extra = self.lines.len().saturating_sub(KEPT_LINES);
        self.lines.drain(..extra);
    }

    /// The newest lines that match the filter, oldest first.
    fn view(&self) -> Vec<&str> {
        let filter = self.filter.to_lowercase();
        let mut shown: Vec<&str> = self
            .lines
            .iter()
            .rev()
            .filter(|line| filter.is_empty() || line.to_lowercase().contains(&filter))
            .take(SHOWN_LINES)
            .map(String::as_str)
            .collect();
        shown.reverse();
        shown
    }

    fn json(&self) -> String {
        serde_json::to_string(&self.view()).unwrap_or_else(|_| "[]".into())
    }
}

pub fn read_report(mut qobj: Pin<&mut qobject::DeviceController>) {
    if *qobj.as_ref().report_busy() {
        return;
    }
    qobj.as_mut().set_report_busy(true);
    let qt_thread = qobj.qt_thread();
    runtime().spawn(async move {
        let result = report::read_report(None).await;
        let _ = qt_thread.queue(move |mut qobj| {
            qobj.as_mut().set_report_busy(false);
            match result {
                Ok(sections) => {
                    let rows: usize = sections.iter().map(|s| s.rows.len()).sum();
                    let json = serde_json::to_string(&sections).unwrap_or_default();
                    qobj.as_mut().set_report_json(QString::from(&json));
                    append_log(qobj, &format!("[datos] {rows} datos leídos del iPhone"));
                }
                Err(e) => append_log(qobj, &format!("[datos:error] {e}")),
            }
        });
    });
}

/// Tells the window when a phone in recovery or DFU mode appears or leaves.
pub fn watch_recovery(qt_thread: QtThread) {
    runtime().spawn(async move {
        let mut known = None;
        loop {
            let found = recovery::detect();
            if found != known {
                known.clone_from(&found);
                let json = found
                    .as_ref()
                    .and_then(|device| serde_json::to_string(device).ok())
                    .unwrap_or_default();
                let line = match &found {
                    Some(d) => {
                        format!("[recuperación] iPhone en modo {} (ECID {})", d.mode, d.ecid)
                    }
                    None => "[recuperación] El iPhone salió de ese modo".into(),
                };
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_recovery_json(QString::from(&json));
                    append_log(qobj, &line);
                });
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

/// `progress: <step> <fraction>`, as printed by `idevicerestore --plain-progress`.
fn restore_fraction(line: &str) -> Option<f64> {
    let mut parts = line.strip_prefix("progress: ")?.split_whitespace();
    parts.next()?;
    let fraction: f64 = parts.next()?.parse().ok()?;
    Some(fraction.clamp(0.0, 1.0))
}

impl qobject::DeviceController {
    fn maintenance_failed(mut self: Pin<&mut Self>, message: &str) {
        self.as_mut().set_maintenance_status(QString::from(message));
        append_log(self, &format!("[sistema:error] {message}"));
    }

    /// Runs a short order for the phone and shows how it went.
    fn maintain<F>(mut self: Pin<&mut Self>, doing: &str, done: &'static str, order: F)
    where
        F: Future<Output = Result<(), ios_core::IosError>> + Send + 'static,
    {
        if *self.as_ref().maintenance_busy() {
            return;
        }
        self.as_mut().set_maintenance_busy(true);
        self.as_mut().set_maintenance_status(QString::from(doing));
        append_log(self.as_mut(), &format!("[sistema] {doing}"));
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            let result = order.await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_maintenance_busy(false);
                match result {
                    Ok(()) => {
                        qobj.as_mut().set_maintenance_status(QString::from(done));
                        append_log(qobj, &format!("[sistema] {done}"));
                    }
                    Err(e) => qobj.maintenance_failed(&e.to_string()),
                }
            });
        });
    }

    pub fn load_report(self: Pin<&mut Self>) {
        read_report(self);
    }

    /// Saves the report as JSON that only this user can read, and shows its folder.
    pub fn export_report(mut self: Pin<&mut Self>) {
        let json = self.as_ref().report_json().to_string();
        let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
        let dir = syslog::log_dir();
        let path = dir.join(format!("datos-{stamp}.json"));
        let saved = std::fs::create_dir_all(&dir)
            .and_then(|()| {
                std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(&path)
            })
            .and_then(|mut file| file.write_all(json.as_bytes()));
        match saved {
            Ok(()) => {
                append_log(
                    self.as_mut(),
                    &format!("[datos] Guardado: {}", path.display()),
                );
                self.open_local_path(QString::from(&path.display().to_string()));
            }
            Err(e) => append_log(self, &format!("[datos:error] {e}")),
        }
    }

    pub fn enter_recovery(self: Pin<&mut Self>) {
        self.maintain(
            "Pidiendo al iPhone que entre en modo recuperación...",
            "El iPhone se reinicia en modo recuperación",
            recovery::enter_recovery(None),
        );
    }

    pub fn leave_recovery(self: Pin<&mut Self>) {
        self.maintain(
            "Sacando al iPhone del modo recuperación...",
            "El iPhone arranca iOS",
            recovery::leave_recovery(),
        );
    }

    pub fn erase_device(self: Pin<&mut Self>, confirmation: QString) {
        if confirmation.to_string() != ERASE_WORD || !*self.as_ref().connected() {
            return;
        }
        let udid = self.as_ref().udid().to_string();
        self.maintain(
            "Enviando la orden de borrar todo el contenido...",
            "Orden aceptada: el iPhone se reinicia y se borra solo",
            async move { recovery::erase(&udid).await },
        );
    }

    /// Installs the newest iOS on the phone, erasing it or keeping its data.
    pub fn restore_ios(mut self: Pin<&mut Self>, erase: bool, confirmation: QString) {
        let word = if erase { ERASE_WORD } else { UPDATE_WORD };
        if confirmation.to_string() != word || *self.as_ref().maintenance_busy() {
            return;
        }
        let in_recovery = recovery::detect().filter(|device| !device.ecid.is_empty());
        let target = match in_recovery {
            Some(device) => Target::Ecid(device.ecid),
            None if *self.as_ref().connected() => Target::Udid(self.as_ref().udid().to_string()),
            None => return self.maintenance_failed("No hay ningún iPhone conectado por USB"),
        };
        self.as_mut().set_maintenance_busy(true);
        self.as_mut().set_restoring(true);
        self.as_mut().set_restore_progress(0.0);
        self.as_mut().set_maintenance_status(QString::from(
            "Descargando iOS y preparando la instalación. No desconectes el cable.",
        ));
        let qt_thread = self.qt_thread();
        let lines_thread = qt_thread.clone();
        runtime().spawn(async move {
            let cache = ios_icloud::cache_dir().join("ipsw");
            let result = recovery::restore(&target, erase, &cache, move |line| {
                let _ = lines_thread.queue(move |mut qobj| match restore_fraction(&line) {
                    Some(fraction) => qobj.set_restore_progress(fraction),
                    None if line.trim().is_empty() => {}
                    None => {
                        qobj.as_mut()
                            .set_maintenance_status(QString::from(line.trim()));
                        append_log(qobj, &format!("[restaurar] {line}"));
                    }
                });
            })
            .await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_maintenance_busy(false);
                qobj.as_mut().set_restoring(false);
                match result {
                    Ok(()) => qobj.set_maintenance_status(QString::from("iOS instalado")),
                    Err(e) => qobj.maintenance_failed(&e.to_string()),
                }
            });
        });
    }

    pub fn start_syslog(mut self: Pin<&mut Self>) {
        if *self.as_ref().syslog_running() {
            return;
        }
        let path = match syslog::create_log("iphone") {
            Ok((_, path)) => path,
            Err(e) => return append_log(self, &format!("[logs:error] {e}")),
        };
        let (stop, stopped) = watch::channel(false);
        self.as_mut().rust_mut().syslog_stop = Some(stop);
        self.as_mut().set_syslog_running(true);
        self.as_mut()
            .set_syslog_path(QString::from(&path.display().to_string()));
        append_log(
            self.as_mut(),
            &format!("[logs] Guardando los logs del iPhone en {}", path.display()),
        );
        let console = Arc::clone(&self.rust().console);
        let qt_thread = self.qt_thread();
        let batches = qt_thread.clone();
        runtime().spawn(async move {
            let result = syslog::follow(None, &path, stopped, move |batch| {
                let json = {
                    let mut console = console.lock().unwrap();
                    console.push(batch);
                    console.json()
                };
                let _ = batches.queue(move |qobj| qobj.set_syslog_json(QString::from(&json)));
            })
            .await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_syslog_running(false);
                qobj.as_mut().rust_mut().syslog_stop = None;
                match result {
                    Ok(()) => append_log(qobj, "[logs] Captura detenida"),
                    Err(e) => append_log(qobj, &format!("[logs:error] {e}")),
                }
            });
        });
    }

    pub fn stop_syslog(self: Pin<&mut Self>) {
        if let Some(stop) = &self.rust().syslog_stop {
            stop.send_replace(true);
        }
    }

    pub fn filter_syslog(self: Pin<&mut Self>, filter: QString) {
        let json = {
            let mut console = self.rust().console.lock().unwrap();
            console.filter = filter.to_string();
            console.json()
        };
        self.set_syslog_json(QString::from(&json));
    }

    /// Address of the tile on disk. If it is not there yet, downloads it and emits `tile_ready`.
    pub fn map_tile(self: Pin<&mut Self>, z: i32, x: i32, y: i32) -> QString {
        let tiles = self.rust().tiles.clone();
        if let Some(path) = tiles.cached((z, x, y)) {
            return QString::from(&format!("file://{}", path.display()));
        }
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match tiles.fetch((z, x, y)).await {
                Ok(true) => {
                    let _ = qt_thread.queue(move |qobj| qobj.tile_ready(z, x, y));
                }
                Ok(false) => {}
                Err(e) => {
                    let _ =
                        qt_thread.queue(move |qobj| append_log(qobj, &format!("[mapa:error] {e}")));
                }
            }
        });
        QString::default()
    }
}

pub type SharedConsole = Arc<Mutex<Console>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_keeps_the_newest_matches_in_order() {
        let mut console = Console::default();
        console.push((0..KEPT_LINES + 5).map(|n| format!("Line {n}")).collect());
        assert_eq!(console.lines.len(), KEPT_LINES);
        assert_eq!(console.view().len(), SHOWN_LINES);
        console.filter = "line 2000".into();
        assert_eq!(
            console.view(),
            [
                "Line 2000",
                "Line 20000",
                "Line 20001",
                "Line 20002",
                "Line 20003",
                "Line 20004"
            ]
        );
    }

    #[test]
    fn reads_restore_progress() {
        assert_eq!(restore_fraction("progress: 3 0.500000"), Some(0.5));
        assert_eq!(restore_fraction("Extracting BuildManifest"), None);
    }
}
