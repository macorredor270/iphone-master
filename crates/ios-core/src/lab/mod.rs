//! Everything a phone lets a trusted computer do without a jailbreak, behind one entry point.
//!
//! [`run`] takes the name of an operation and JSON arguments. The long ones report through `emit`,
//! take new orders from `input`, and end when its sender is dropped.

mod ai;
mod apps;
mod clipboard;
mod crashes;
mod home;
mod jit;
mod live;
mod net;
mod prepare;
mod settings;

use idevice::core_device::CoreDeviceError;
use idevice::provider::UsbmuxdProvider;
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::rsd::RsdHandshake;
use idevice::tcp::handle::AdapterHandle;
use idevice::{IdeviceError, IdeviceService, RsdService};
use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::{connect_provider, IosError};

pub use ai::copy_to_live_container;

pub type Input = UnboundedReceiver<Value>;
pub type Emit<'a> = &'a (dyn Fn(Value) + Send + Sync);

type Result<T> = std::result::Result<T, IosError>;

fn failed(what: &str) -> impl Fn(IdeviceError) -> IosError + '_ {
    move |e| {
        match e {
        IdeviceError::ServiceNotFound => IosError::Protocol(
            "El iPhone no ofrece esta función: activa el modo desarrollador en Extra → Preparar iPhone".into(),
        ),
        IdeviceError::CoreDevice(CoreDeviceError::DeviceError(detail)) => {
            IosError::Protocol(format!("{what}: {}", reason(&detail)))
        }
        e => IosError::Protocol(format!("{what}: {e}")),
    }
    }
}

/// The cause inside an error of the phone, which arrives as the debug text of nested dictionaries.
fn reason(detail: &str) -> String {
    let texts = |key: &str| {
        detail
            .split(&format!("\"{key}\": String(\""))
            .skip(1)
            .filter_map(|rest| rest.split("\")").next())
            .map(|text| text.replace("\\\"", "\"").replace('\\', ""))
            .collect::<Vec<_>>()
    };
    let reasons = texts("NSLocalizedFailureReason");
    if reasons.iter().any(|r| r.contains("unknown to FrontBoard")) {
        return "no tiene pantalla propia, es una pieza que usan otras apps".into();
    }
    if reasons.iter().any(|r| r.contains("Locked")) {
        return "desbloquea el iPhone y prueba otra vez".into();
    }
    reasons
        .into_iter()
        .next_back()
        .or_else(|| texts("NSLocalizedDescription").into_iter().next())
        .unwrap_or_else(|| "el iPhone lo rechazó sin decir por qué".into())
}

fn text<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| IosError::Protocol(format!("Falta «{key}»")))
}

/// The phone with exactly this UDID: these operations must never fall back to another one.
async fn provider(udid: &str) -> Result<UsbmuxdProvider> {
    let (provider, device) = connect_provider(Some(udid)).await?;
    if device.udid != udid {
        return Err(IosError::NoDevice);
    }
    Ok(provider)
}

/// The encrypted tunnel to the services iOS 17 and later offer to Xcode.
struct Tunnel {
    handle: AdapterHandle,
    rsd: RsdHandshake,
}

impl Tunnel {
    async fn open(udid: &str) -> Result<Self> {
        let provider = provider(udid).await?;
        let failed = failed("Túnel USB");
        let proxy = CoreDeviceProxy::connect(&provider).await.map_err(&failed)?;
        let port = proxy.tunnel_info().server_rsd_port;
        let mut handle = proxy
            .create_software_tunnel()
            .map_err(&failed)?
            .to_async_handle();
        let stream = handle
            .connect(port)
            .await
            .map_err(|e| IosError::Protocol(format!("Túnel USB: {e}")))?;
        let rsd = RsdHandshake::new(stream).await.map_err(&failed)?;
        Ok(Self { handle, rsd })
    }

    async fn connect<S: RsdService>(&mut self) -> Result<S> {
        self.rsd
            .connect(&mut self.handle)
            .await
            .map_err(failed("Servicio del iPhone"))
    }
}

pub async fn run(
    udid: &str,
    op: &str,
    args: Value,
    mut input: Input,
    emit: Emit<'_>,
) -> Result<Value> {
    match op {
        "status" => prepare::status(udid).await,
        "devmode" => prepare::reveal_developer_mode(udid).await,
        "mount" => prepare::mount(udid, text(&args, "dir")?.as_ref()).await,
        "apps" => apps::list(udid, emit).await,
        "launch" => apps::launch(udid, text(&args, "id")?).await,
        "uninstall" => apps::uninstall(udid, text(&args, "id")?).await,
        "processes" => apps::processes(udid).await,
        "kill" => apps::kill(udid, &args).await,
        "jit" => jit::run(udid, text(&args, "id")?, &mut input, emit).await,
        "clipboard" => clipboard::share(udid, &mut input, emit).await,
        "gps" => live::gps(udid, args, &mut input, emit).await,
        "conditions" => live::conditions(udid, &mut input, emit).await,
        "monitor" => live::monitor(udid, &mut input, emit).await,
        "net" => net::watch(udid, &mut input, emit).await,
        "settings" => settings::read(udid).await,
        "set" => settings::write(udid, text(&args, "key")?, &args["value"]).await,
        "crashes" => crashes::list(udid).await,
        "crash" => crashes::save(udid, text(&args, "name")?).await,
        "home" => home::read(udid).await,
        "home_move" => home::rearrange(udid, &args).await,
        "home_save" => home::save(udid).await,
        "home_restore" => home::restore(udid, text(&args, "file")?).await,
        "ai" => ai::chat(udid, &mut input, emit).await,
        _ => Err(IosError::Protocol(format!("Operación desconocida: {op}"))),
    }
}

/// Where this app keeps its own files: `~/.local/share/iphone-master/<name>`.
pub fn data_dir(name: &str) -> Result<std::path::PathBuf> {
    let home = std::env::var("HOME").map_err(|_| IosError::Protocol("Falta HOME".into()))?;
    let dir = std::path::Path::new(&home)
        .join(".local/share/iphone-master")
        .join(name);
    std::fs::create_dir_all(&dir).map_err(disk)?;
    Ok(dir)
}

fn disk(e: std::io::Error) -> IosError {
    IosError::Protocol(format!("Archivo: {e}"))
}

fn to_plist(value: Value) -> plist::Value {
    plist::to_value(&value).expect("JSON without nulls is a valid plist")
}

fn done() -> Value {
    json!({})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_cause_of_a_refusal() {
        let refusal = r#"Dictionary({"userInfoWithNSSecureCoding": Data([98, 112]), "userInfo": Dictionary({"NSLocalizedDescription": String("The application failed to launch."), "NSUnderlyingError": Dictionary({"NSLocalizedFailureReason": String("Application \"com.example\" is unknown to FrontBoard.")})})})"#;
        assert!(reason(refusal).contains("no tiene pantalla propia"));
        let missing = r#"Dictionary({"NSLocalizedFailureReason": String("\"com.example\" is not installed.")})"#;
        assert_eq!(reason(missing), "\"com.example\" is not installed.");
        assert!(!reason("Dictionary({})").is_empty());
    }
}
