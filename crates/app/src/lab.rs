//! Runs the operations of `ios_core::lab` for the Extra page. Each one reports with `lab_event`.

use core::pin::Pin;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ios_core::{lab, IosError};
use serde_json::{json, Value};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::bridge::{qobject, runtime};

/// Operations by name. `None` means that it was told to stop and has not finished yet.
pub type Running = HashMap<String, Option<UnboundedSender<Value>>>;

const IMAGE_URL: &str = "https://raw.githubusercontent.com/doronz88/DeveloperDiskImage/main/PersonalizedImages/Xcode_iOS_DDI_Personalized";
const COMPANION: &[u8] = include_bytes!("../assets/companion.ipa");

fn error(e: impl std::fmt::Display) -> IosError {
    IosError::Protocol(e.to_string())
}

/// Downloads the developer image once. Apple signs it for the phone before mounting it, so a file
/// that is not Apple's would be refused.
async fn download_image(dir: &Path, emit: lab::Emit<'_>) -> Result<(), IosError> {
    for name in ["BuildManifest.plist", "Image.dmg.trustcache", "Image.dmg"] {
        let path = dir.join(name);
        if path.exists() {
            continue;
        }
        let response = reqwest::get(format!("{IMAGE_URL}/{name}")).await;
        let mut response = response.and_then(|r| r.error_for_status()).map_err(error)?;
        let mut data = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(error)? {
            data.extend_from_slice(&chunk);
            emit(
                json!({ "message": format!("Descargando {name}: {:.1} MB", data.len() as f64 / 1e6) }),
            );
        }
        let partial = path.with_extension("part");
        std::fs::write(&partial, data).map_err(error)?;
        std::fs::rename(&partial, &path).map_err(error)?;
    }
    emit(json!({ "message": "Apple está firmando la imagen para este iPhone" }));
    Ok(())
}

fn companion() -> Result<PathBuf, IosError> {
    let ipa = lab::data_dir("companion")?.join("companion.ipa");
    std::fs::write(&ipa, COMPANION).map_err(error)?;
    Ok(ipa)
}

async fn install_companion(udid: &str, emit: lab::Emit<'_>) -> Result<Value, IosError> {
    let ipa = companion()?;
    ios_sideload::install_ipa_with_xtool(&ipa, Some(udid), |line| emit(json!({ "message": line })))
        .await
        .map_err(error)?;
    Ok(json!({}))
}

async fn run(
    udid: &str,
    op: &str,
    mut args: Value,
    input: UnboundedReceiver<Value>,
    emit: lab::Emit<'_>,
) -> Result<Value, IosError> {
    match op {
        "ai_install" => return install_companion(udid, emit).await,
        "ai_container" => return lab::copy_to_live_container(udid, &companion()?).await,
        "mount" => {
            let dir = lab::data_dir("ddi")?;
            download_image(&dir, emit).await?;
            args = json!({ "dir": dir });
        }
        _ => {}
    }
    lab::run(udid, op, args, input, emit).await
}

impl qobject::DeviceController {
    /// Starts an operation, or gives a new order to the one that is running.
    pub fn lab(mut self: Pin<&mut Self>, op: QString, args: QString) {
        let op = op.to_string();
        let args: Value = serde_json::from_str(&args.to_string()).unwrap_or_default();
        match self.labs.get(&op) {
            Some(Some(running)) => {
                // Fails only when it is ending, and then its own event tells the page.
                let _ = running.send(args);
                return;
            }
            Some(None) => {
                self.report(
                    &op,
                    "error",
                    json!("Todavía se está parando; prueba otra vez"),
                );
                return;
            }
            None => {}
        }
        let udid = self.udid().to_string();
        if !*self.connected() || udid == "—" {
            self.report(&op, "error", json!("Conecta un iPhone por USB"));
            return;
        }
        let (sender, input) = unbounded_channel();
        self.as_mut()
            .rust_mut()
            .labs
            .insert(op.clone(), Some(sender));
        let qt_thread = self.qt_thread();
        // Each one has its own thread because rustc cannot prove that these nested futures are `Send`.
        runtime().spawn_blocking(move || {
            let emit = |value: Value| {
                let op = op.clone();
                let _ = qt_thread.queue(move |qobj| qobj.report(&op, "data", value));
            };
            let result = runtime().block_on(run(&udid, &op, args, input, &emit));
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().rust_mut().labs.remove(&op);
                match result {
                    Ok(value) => qobj.report(&op, "done", value),
                    Err(IosError::Protocol(why)) => qobj.report(&op, "error", json!(why)),
                    Err(e) => qobj.report(&op, "error", json!(e.to_string())),
                }
            });
        });
    }

    /// Tells a long operation to finish; it still reports its end.
    pub fn lab_stop(self: Pin<&mut Self>, op: QString) {
        if let Some(sender) = self.rust_mut().labs.get_mut(&op.to_string()) {
            *sender = None;
        }
    }

    fn report(self: Pin<&mut Self>, op: &str, kind: &str, value: Value) {
        self.lab_event(
            QString::from(op),
            QString::from(kind),
            QString::from(&value.to_string()),
        );
    }
}
