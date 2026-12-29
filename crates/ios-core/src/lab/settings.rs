//! Display settings that Xcode can change on a phone.

use idevice::core_device::{ConfigurationServiceClient, UserInterfaceStyle};
use idevice::ReadWrite;
use serde_json::{json, Value};

use super::{failed, Result, Tunnel};
use crate::IosError;

type Configuration = ConfigurationServiceClient<Box<dyn ReadWrite>>;

pub async fn read(udid: &str) -> Result<Value> {
    let mut c: Configuration = Tunnel::open(udid).await?.connect().await?;
    read_from(&mut c).await
}

async fn read_from(c: &mut Configuration) -> Result<Value> {
    let failed = failed("Ajustes");
    let filter = c.get_color_filter().await.map_err(&failed)?;
    Ok(json!({
        "dark": c.get_user_interface_style().await.map_err(&failed)? == UserInterfaceStyle::Dark,
        "text": c.get_device_text_size().await.map_err(&failed)?,
        "filter": if filter.enabled { filter.filter_type.unwrap_or_default() } else { String::new() },
        "motion": c.get_reduce_motion().await.map_err(&failed)?,
        "borders": c.get_show_borders().await.map_err(&failed)?,
        "transparency": c.get_reduce_transparency().await.map_err(&failed)?,
    }))
}

/// Changes one setting and returns what the phone says afterwards.
pub async fn write(udid: &str, key: &str, value: &Value) -> Result<Value> {
    let mut c: Configuration = Tunnel::open(udid).await?.connect().await?;
    let on = value.as_bool().unwrap_or(false);
    let name = value.as_str().unwrap_or_default();
    match key {
        "dark" if on => c.set_user_interface_style(UserInterfaceStyle::Dark).await,
        "dark" => c.set_user_interface_style(UserInterfaceStyle::Light).await,
        "text" => c.set_device_text_size(name).await,
        "filter" if name.is_empty() => c.set_color_filter(false, None, None).await,
        "filter" => c.set_color_filter(true, Some(name), None).await,
        "motion" => c.set_reduce_motion(on).await,
        "contrast" => c.set_increase_contrast(on).await,
        "borders" => c.set_show_borders(on).await,
        "transparency" => c.set_reduce_transparency(on).await,
        "glass" => {
            c.set_liquid_glass_opacity(value.as_f64().unwrap_or(1.0) as f32)
                .await
        }
        _ => return Err(IosError::Protocol(format!("Ajuste desconocido: {key}"))),
    }
    .map_err(failed("El iPhone no aceptó el ajuste"))?;
    read_from(&mut c).await
}
