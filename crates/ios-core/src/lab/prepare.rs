//! What a phone needs before it offers its developer services.

use std::path::Path;

use idevice::services::amfi::AmfiClient;
use idevice::services::lockdown::LockdownClient;
use idevice::services::mobile_image_mounter::ImageMounter;
use idevice::IdeviceService;
use serde_json::{json, Value};

use super::{done, failed, provider, Result, Tunnel};
use crate::IosError;

/// Files of the developer image, by their name in the download folder.
pub const IMAGE: &str = "Image.dmg";
pub const TRUST_CACHE: &str = "Image.dmg.trustcache";
pub const MANIFEST: &str = "BuildManifest.plist";

pub async fn status(udid: &str) -> Result<Value> {
    let provider = provider(udid).await?;
    let failed = failed("Estado del iPhone");
    let mut mounter = ImageMounter::connect(&provider).await.map_err(&failed)?;
    let developer = mounter
        .query_developer_mode_status()
        .await
        .map_err(&failed)?;
    let tunnel = Tunnel::open(udid).await?;
    Ok(json!({
        "developer": developer,
        "image": tunnel.rsd.services.contains_key("com.apple.instruments.dtservicehub"),
        "services": tunnel.rsd.services.len(),
    }))
}

/// Shows the switch in Settings → Privacy; only the user can turn it on.
pub async fn reveal_developer_mode(udid: &str) -> Result<Value> {
    let provider = provider(udid).await?;
    let failed = failed("Modo desarrollador");
    let mut client = AmfiClient::connect(&provider).await.map_err(&failed)?;
    client
        .reveal_developer_mode_option_in_ui()
        .await
        .map_err(&failed)?;
    Ok(done())
}

/// Mounts the developer image in `dir`, which Apple signs for this phone first.
pub async fn mount(udid: &str, dir: &Path) -> Result<Value> {
    let read = |name: &str| {
        std::fs::read(dir.join(name)).map_err(|e| IosError::Protocol(format!("{name}: {e}")))
    };
    let (image, trust_cache, manifest) = (read(IMAGE)?, read(TRUST_CACHE)?, read(MANIFEST)?);
    let provider = provider(udid).await?;
    let failed = failed("Imagen de desarrollador");
    let mut lockdown = LockdownClient::connect(&provider).await.map_err(&failed)?;
    let pairing = idevice::provider::IdeviceProvider::get_pairing_file(&provider)
        .await
        .map_err(&failed)?;
    lockdown.start_session(&pairing).await.map_err(&failed)?;
    let chip = lockdown
        .get_value(Some("UniqueChipID"), None)
        .await
        .map_err(&failed)?
        .as_unsigned_integer()
        .ok_or_else(|| IosError::Protocol("El iPhone no dio su número de chip".into()))?;
    let mut mounter = ImageMounter::connect(&provider).await.map_err(&failed)?;
    mounter
        .mount_personalized(&provider, image, trust_cache, &manifest, None, chip)
        .await
        .map_err(&failed)?;
    status(udid).await
}
