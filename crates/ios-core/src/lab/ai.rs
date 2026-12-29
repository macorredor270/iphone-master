//! Chat with the Apple Intelligence model of the phone, through the companion app in `companion/`.
//!
//! The app listens only inside the phone; the USB cable reaches it. Each line is a JSON object.

use std::path::Path;
use std::time::Duration;

use idevice::core_device::AppServiceClient;
use idevice::provider::{IdeviceProvider, UsbmuxdProvider};
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::{IdeviceService, ReadWrite};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use super::{done, failed, provider, Emit, Input, Result, Tunnel};
use crate::IosError;

/// xtool may put the team in front of it.
const BUNDLE: &str = "com.iphonemaster.companion";
const LIVE_CONTAINER: &str = "com.kdt.livecontainer";
const PORT: u16 = 47_113;

fn cut(e: std::io::Error) -> IosError {
    IosError::Protocol(format!("Compañero del iPhone: {e}"))
}

async fn installed(provider: &UsbmuxdProvider, bundle: &str) -> Result<Option<String>> {
    let failed = failed("Lista de apps");
    let mut client = InstallationProxyClient::connect(provider)
        .await
        .map_err(&failed)?;
    let apps = client.get_apps(Some("User"), None).await.map_err(&failed)?;
    Ok(apps.into_keys().find(|id| id.ends_with(bundle)))
}

/// Leaves the companion among the files of LiveContainer, which runs it without using one of the
/// app identifiers of the account. Only the user can import it there.
pub async fn copy_to_live_container(udid: &str, ipa: &Path) -> Result<Value> {
    let app = installed(&provider(udid).await?, LIVE_CONTAINER)
        .await?
        .ok_or_else(|| IosError::Protocol("LiveContainer no está instalado en el iPhone".into()))?;
    crate::files::upload_file(Some(udid), ipa, "/Documents", Some(&app)).await?;
    Ok(json!({}))
}

async fn connect(provider: &UsbmuxdProvider) -> Result<Box<dyn ReadWrite>> {
    let mut last = None;
    for _ in 0..20 {
        match provider.connect(PORT).await {
            Ok(device) => return device.get_socket().ok_or(IosError::NoDevice),
            Err(e) => last = Some(e),
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Err(IosError::Protocol(format!(
        "La app compañera no responde; ábrela en el iPhone{}",
        last.map(|e| format!(" ({e})")).unwrap_or_default()
    )))
}

/// Opens the companion and passes messages both ways until `input` closes.
pub async fn chat(udid: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let provider = provider(udid).await?;
    let socket = match provider.connect(PORT).await {
        // Already open, perhaps inside LiveContainer.
        Ok(device) => device.get_socket().ok_or(IosError::NoDevice)?,
        Err(_) => {
            let id = installed(&provider, BUNDLE).await?.ok_or_else(|| {
                IosError::Protocol(
                    "Falta la app compañera: instálala, o ábrela dentro de LiveContainer".into(),
                )
            })?;
            let mut service: AppServiceClient<Box<dyn ReadWrite>> =
                Tunnel::open(udid).await?.connect().await?;
            service
                .launch_application(id, &[], false, false, None, None, None)
                .await
                .map_err(failed("No se pudo abrir la app compañera"))?;
            connect(&provider).await?
        }
    };
    let (reader, mut writer) = tokio::io::split(socket);
    let mut lines = BufReader::new(reader).lines();
    loop {
        tokio::select! {
            order = input.recv() => {
                let Some(order) = order else { return Ok(done()) };
                writer.write_all(format!("{order}\n").as_bytes()).await.map_err(cut)?;
                writer.flush().await.map_err(cut)?;
            }
            line = lines.next_line() => match line.map_err(cut)? {
                Some(line) => {
                    let message: Value = serde_json::from_str(&line)
                        .map_err(|e| IosError::Protocol(format!("Respuesta no válida: {e}")))?;
                    emit(message);
                }
                None => return Err(IosError::Protocol(
                    "La app compañera se cerró; tiene que seguir abierta en el iPhone".into(),
                )),
            }
        }
    }
}
