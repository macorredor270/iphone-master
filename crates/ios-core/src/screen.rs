use std::path::PathBuf;

use chrono::Local;
use idevice::provider::UsbmuxdProvider;
use idevice::services::core_device::{ImageFormat, ScreenCaptureServiceClient};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::rsd::RsdHandshake;
use idevice::services::screenshotr::ScreenshotService;
use idevice::tcp::handle::AdapterHandle;
use idevice::{IdeviceService, ReadWrite};

use crate::{connect_provider, IosError};

pub enum ScreenBackend {
    CoreDevice {
        client: Box<ScreenCaptureServiceClient<Box<dyn ReadWrite>>>,
        _handle: AdapterHandle,
    },
    Screenshotr(ScreenshotService),
}

pub struct ScreenSession {
    backend: ScreenBackend,
    engine_label: String,
}

impl ScreenSession {
    pub async fn connect(udid: Option<String>) -> Result<Self, IosError> {
        let (provider, _dev) = connect_provider(udid.as_deref()).await?;
        Self::connect_with_provider(&provider).await
    }

    async fn connect_with_provider(provider: &UsbmuxdProvider) -> Result<Self, IosError> {
        // 1. Modern iOS 17/18/19+: CoreDevice userspace tunnel + RSD ScreenCaptureService
        match connect_core_device_capture(provider).await {
            Ok((client, handle)) => Ok(Self {
                backend: ScreenBackend::CoreDevice {
                    client: Box::new(client),
                    _handle: handle,
                },
                engine_label: "CoreDevice RSD (iOS 17+)".to_string(),
            }),
            Err(core_err) => {
                // 2. Fallback for older iOS / mounted DDI: com.apple.mobile.screenshotr
                if let Ok(legacy) = ScreenshotService::connect(provider).await {
                    return Ok(Self {
                        backend: ScreenBackend::Screenshotr(legacy),
                        engine_label: "Screenshotr USB".to_string(),
                    });
                }
                Err(IosError::Protocol(format!(
                    "No se pudo iniciar la captura de pantalla ({core_err}). Verifica que el iPhone esté desbloqueado y con Modo Desarrollador activo."
                )))
            }
        }
    }

    pub fn engine_name(&self) -> &str {
        &self.engine_label
    }

    /// Captures a live frame. On iOS 17–27+, `ScreenCaptureServiceClient` accepts `Png`
    /// (iOS 27+ rejects `"jpeg"` with NSCocoaErrorDomain 4864).
    pub async fn capture_frame(&mut self) -> Result<Vec<u8>, IosError> {
        match &mut self.backend {
            ScreenBackend::CoreDevice { client, .. } => client
                .take_screenshot(None, ImageFormat::Png)
                .await
                .map_err(|e| IosError::Protocol(e.to_string())),
            ScreenBackend::Screenshotr(svc) => svc
                .take_screenshot()
                .await
                .map_err(|e| IosError::Protocol(e.to_string())),
        }
    }

    pub async fn capture_frame_png(&mut self) -> Result<Vec<u8>, IosError> {
        self.capture_frame().await
    }
}

async fn connect_core_device_capture(
    provider: &UsbmuxdProvider,
) -> Result<
    (
        ScreenCaptureServiceClient<Box<dyn ReadWrite>>,
        AdapterHandle,
    ),
    IosError,
> {
    let proxy = CoreDeviceProxy::connect(provider)
        .await
        .map_err(|e| IosError::Protocol(format!("CoreDeviceProxy: {e}")))?;
    let rsd_port = proxy.tunnel_info().server_rsd_port;
    let adapter = proxy
        .create_software_tunnel()
        .map_err(|e| IosError::Protocol(format!("SoftwareTunnel: {e}")))?;
    let mut handle = adapter.to_async_handle();
    let rsd_stream = handle
        .connect(rsd_port)
        .await
        .map_err(|e| IosError::Protocol(format!("RSD port {rsd_port}: {e}")))?;
    let mut handshake = RsdHandshake::new(rsd_stream)
        .await
        .map_err(|e| IosError::Protocol(format!("RsdHandshake: {e}")))?;
    let client: ScreenCaptureServiceClient<Box<dyn ReadWrite>> = handshake
        .connect(&mut handle)
        .await
        .map_err(|e| IosError::Protocol(format!("ScreenCaptureService: {e}")))?;
    Ok((client, handle))
}

pub async fn take_single_screenshot_to_disk(udid: Option<String>) -> Result<PathBuf, IosError> {
    let mut session = ScreenSession::connect(udid).await?;
    let data = session.capture_frame_png().await?;
    save_screenshot_bytes(data).await
}

pub async fn save_screenshot_bytes(data: Vec<u8>) -> Result<PathBuf, IosError> {
    tokio::task::spawn_blocking(move || {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = PathBuf::from(home).join("Pictures").join("iPhoneMaster");
        std::fs::create_dir_all(&dir)
            .map_err(|e| IosError::Protocol(format!("No se pudo crear {}: {e}", dir.display())))?;

        let ext = if data.starts_with(b"\x89PNG") {
            "png"
        } else if data.starts_with(b"\xFF\xD8\xFF") {
            "jpg"
        } else if data.starts_with(b"II*\0") || data.starts_with(b"MM\0*") {
            "tiff"
        } else {
            "png"
        };

        let filename = format!("Captura-{}.{ext}", Local::now().format("%Y%m%d-%H%M%S"));
        let out_path = dir.join(filename);
        std::fs::write(&out_path, &data)
            .map_err(|e| IosError::Protocol(format!("Error guardando captura: {e}")))?;
        Ok(out_path)
    })
    .await
    .map_err(|e| IosError::Protocol(e.to_string()))?
}

pub fn new_recording_path() -> Result<PathBuf, IosError> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(home).join("Videos").join("iPhoneMaster");
    std::fs::create_dir_all(&dir)
        .map_err(|e| IosError::Protocol(format!("No se pudo crear {}: {e}", dir.display())))?;
    Ok(dir.join(format!(
        "Grabacion-{}.mp4",
        Local::now().format("%Y%m%d-%H%M%S")
    )))
}

#[cfg(test)]
mod hw_probe {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn probe_connected_iphone_screen_services() {
        let (provider, dev) = crate::connect_provider(None)
            .await
            .expect("connect_provider");
        println!("Device: {} ({:?})", dev.udid, dev.connection_type);
        match CoreDeviceProxy::connect(&provider).await {
            Ok(proxy) => {
                println!("CoreDeviceProxy OK: {:?}", proxy.tunnel_info());
                let rsd_port = proxy.tunnel_info().server_rsd_port;
                let adapter = proxy.create_software_tunnel().expect("software_tunnel");
                let mut handle = adapter.to_async_handle();
                let rsd_stream = handle.connect(rsd_port).await.expect("rsd_stream");
                let mut hs = RsdHandshake::new(rsd_stream).await.expect("RsdHandshake");
                let mut names: Vec<_> = hs.services.keys().cloned().collect();
                names.sort();
                println!("RSD services ({}):", names.len());
                for n in &names {
                    if n.contains("screen")
                        || n.contains("display")
                        || n.contains("dvt")
                        || n.contains("remote")
                        || n.contains("instrument")
                        || n.contains("coredevice")
                    {
                        println!("  * {n}");
                    }
                }
                match hs
                    .connect::<ScreenCaptureServiceClient<Box<dyn ReadWrite>>>(&mut handle)
                    .await
                {
                    Ok(mut sc) => {
                        println!("ScreenCaptureServiceClient connected!");
                        let t0 = std::time::Instant::now();
                        match sc.take_screenshot(None, ImageFormat::Png).await {
                            Ok(bytes) => println!(
                                "PNG screenshot OK: {} bytes in {:?}",
                                bytes.len(),
                                t0.elapsed()
                            ),
                            Err(e) => println!("take_screenshot PNG err: {e}"),
                        }
                    }
                    Err(e) => println!("ScreenCaptureServiceClient connect err: {e}"),
                }
            }
            Err(e) => println!("CoreDeviceProxy connect err: {e}"),
        }
    }
}
