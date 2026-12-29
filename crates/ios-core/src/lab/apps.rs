//! Every app on the phone, hidden system ones included, and the processes that are running.

use std::time::Duration;

use idevice::core_device::AppServiceClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::services::springboardservices::SpringBoardServicesClient;
use idevice::{IdeviceService, ReadWrite};
use serde_json::{json, Value};

use super::{data_dir, disk, done, failed, provider, to_plist, Emit, Result, Tunnel};
use crate::IosError;

type AppService = AppServiceClient<Box<dyn ReadWrite>>;

const SIGKILL: u32 = 9;

pub async fn list(udid: &str, emit: Emit<'_>) -> Result<Value> {
    let provider = provider(udid).await?;
    let failed = failed("Lista de apps");
    let mut client = InstallationProxyClient::connect(&provider)
        .await
        .map_err(&failed)?;
    let options = to_plist(json!({
        "ApplicationType": "Any",
        "ShowLaunchProhibitedApps": true,
        "ReturnAttributes": [
            "CFBundleIdentifier", "CFBundleDisplayName", "CFBundleName",
            "CFBundleShortVersionString", "ApplicationType", "SBAppTags",
            "LSApplicationLaunchProhibited",
            "Entitlements", "StaticDiskUsage", "DynamicDiskUsage",
        ],
    }));
    let found = client.browse(Some(options)).await.map_err(&failed)?;
    let mut apps: Vec<Value> = found.iter().filter_map(describe).collect();
    apps.sort_by_key(|app| app["name"].as_str().unwrap_or_default().to_lowercase());
    emit(json!({ "apps": apps }));

    let mut springboard = SpringBoardServicesClient::connect(&provider)
        .await
        .map_err(&failed)?;
    for app in &mut apps {
        let id = app["id"].as_str().unwrap_or_default().to_string();
        let path = icon_path(&id)?;
        if !path.exists() {
            match springboard.get_icon_pngdata(id).await {
                Ok(png) => std::fs::write(&path, png).map_err(disk)?,
                Err(idevice::IdeviceError::UnexpectedResponse(_)) => continue,
                Err(e) => return Err(failed(e)),
            }
        }
        app["icon"] = json!(path);
    }
    Ok(json!({ "apps": apps }))
}

/// Where the icon of an app is, or will be, on this computer.
pub fn icon_path(id: &str) -> Result<std::path::PathBuf> {
    Ok(data_dir("icons")?.join(format!("{}.png", id.replace('/', "_"))))
}

fn describe(app: &plist::Value) -> Option<Value> {
    let app = app.as_dictionary()?;
    let text = |key: &str| {
        app.get(key)
            .and_then(plist::Value::as_string)
            .filter(|s| !s.is_empty())
    };
    let size = |key: &str| {
        app.get(key)
            .and_then(plist::Value::as_unsigned_integer)
            .unwrap_or(0)
    };
    let id = text("CFBundleIdentifier")?;
    let kind = text("ApplicationType").unwrap_or_default();
    let hidden = kind == "Hidden"
        || app
            .get("SBAppTags")
            .and_then(plist::Value::as_array)
            .is_some_and(|tags| tags.iter().any(|t| t.as_string() == Some("hidden")));
    // Pieces of other apps, such as the sticker packs of Messages.
    let prohibited = app
        .get("LSApplicationLaunchProhibited")
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false);
    let debuggable = app
        .get("Entitlements")
        .and_then(plist::Value::as_dictionary)
        .and_then(|e| e.get("get-task-allow"))
        .and_then(plist::Value::as_boolean)
        .unwrap_or(false);
    Some(json!({
        "id": id,
        "name": text("CFBundleDisplayName").or(text("CFBundleName")).unwrap_or(id),
        "version": text("CFBundleShortVersionString").unwrap_or_default(),
        "system": kind != "User",
        "hidden": hidden,
        "jit": debuggable,
        "launchable": !prohibited,
        "size": size("StaticDiskUsage") + size("DynamicDiskUsage"),
    }))
}

pub async fn launch(udid: &str, id: &str) -> Result<Value> {
    let mut service: AppService = Tunnel::open(udid).await?.connect().await?;
    let app = service
        .launch_application(id, &[], false, false, None, None, None)
        .await
        .map_err(failed("No se pudo abrir"))?;
    // Many hidden apps wait for a request from another app and quit without one.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let running = service
        .list_processes()
        .await
        .map_err(failed("Lista de procesos"))?;
    if !running.iter().any(|p| p.pid == app.pid) {
        return Err(IosError::Protocol(
            "Se abrió y se cerró sola. Si es oculta del sistema, es normal: espera que la llame otra app".into(),
        ));
    }
    Ok(json!({ "pid": app.pid }))
}

pub async fn uninstall(udid: &str, id: &str) -> Result<Value> {
    let provider = provider(udid).await?;
    let failed = failed("iOS no deja borrarla");
    let mut client = InstallationProxyClient::connect(&provider)
        .await
        .map_err(&failed)?;
    client.uninstall(id, None).await.map_err(&failed)?;
    Ok(json!({ "id": id }))
}

pub async fn processes(udid: &str) -> Result<Value> {
    let mut service: AppService = Tunnel::open(udid).await?.connect().await?;
    let list = service
        .list_processes()
        .await
        .map_err(failed("Lista de procesos"))?;
    let mut list: Vec<Value> = list
        .into_iter()
        .map(|p| {
            let path = p.executable_url.map(|u| u.relative).unwrap_or_default();
            let path = path.strip_prefix("file://").unwrap_or(&path);
            json!({
                "pid": p.pid,
                "name": path.rsplit('/').next().unwrap_or_default(),
                "path": path,
                "app": path.contains(".app/") && !path.contains(".appex/"),
            })
        })
        .collect();
    list.sort_by_key(|p| p["name"].as_str().unwrap_or_default().to_lowercase());
    Ok(json!({ "processes": list }))
}

/// Pids are reused, so the process must still have the name the user saw.
pub async fn kill(udid: &str, args: &Value) -> Result<Value> {
    let name = super::text(args, "name")?;
    let pid = args["pid"]
        .as_u64()
        .ok_or_else(|| IosError::Protocol("Falta «pid»".into()))? as u32;
    let mut service: AppService = Tunnel::open(udid).await?.connect().await?;
    let failed = failed("No se pudo cerrar");
    let running = |list: Vec<idevice::core_device::ProcessToken>| {
        list.into_iter().any(|p| {
            p.pid == pid
                && p.executable_url
                    .is_some_and(|u| u.relative.ends_with(&format!("/{name}")))
        })
    };
    if !running(service.list_processes().await.map_err(&failed)?) {
        return Err(IosError::Protocol(format!("{name} ya no está en marcha")));
    }
    service.send_signal(pid, SIGKILL).await.map_err(&failed)?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    if running(service.list_processes().await.map_err(&failed)?) {
        return Err(IosError::Protocol(format!("iOS no deja cerrar {name}")));
    }
    Ok(done())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_hidden_and_debuggable_apps() {
        let app = describe(&to_plist(json!({
            "CFBundleIdentifier": "com.apple.example",
            "CFBundleName": "Example",
            "ApplicationType": "System",
            "SBAppTags": ["hidden"],
            "LSApplicationLaunchProhibited": true,
            "Entitlements": { "get-task-allow": true },
        })))
        .unwrap();
        assert_eq!(app["name"], "Example");
        assert_eq!(app["launchable"], false);
        for flag in ["system", "hidden", "jit"] {
            assert_eq!(app[flag], true, "{flag}");
        }
        let app = describe(&to_plist(json!({
            "CFBundleIdentifier": "com.example.game",
            "ApplicationType": "User",
        })))
        .unwrap();
        assert_eq!(app["name"], "com.example.game");
        for flag in ["system", "hidden", "jit"] {
            assert_eq!(app[flag], false, "{flag}");
        }
    }
}
