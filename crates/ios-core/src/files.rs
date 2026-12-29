use std::path::{Path, PathBuf};

use idevice::services::afc::opcode::AfcFopenMode;
use idevice::services::afc::AfcClient;
use idevice::services::house_arrest::HouseArrestClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::IdeviceService;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{connect_provider, IosError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub size_text: String,
    pub modified: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingApp {
    pub bundle_id: String,
    pub name: String,
    pub version: String,
}

async fn connect_afc(
    udid: Option<&str>,
    app_bundle_id: Option<&str>,
) -> Result<AfcClient, IosError> {
    let (provider, _dev) = connect_provider(udid).await?;
    match app_bundle_id {
        Some(bundle) if !bundle.is_empty() => {
            let ha = HouseArrestClient::connect(&provider)
                .await
                .map_err(|e| IosError::Protocol(format!("HouseArrest: {e}")))?;
            ha.vend_documents(bundle).await.map_err(|e| {
                IosError::Protocol(format!("HouseArrest vend_documents({bundle}): {e}"))
            })
        }
        _ => AfcClient::connect(&provider)
            .await
            .map_err(|e| IosError::Protocol(format!("AFC: {e}"))),
    }
}

pub fn normalize_afc_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed == "/" {
        return "/".to_string();
    }
    let mut out = String::from("/");
    for part in trimmed.split('/').filter(|p| !p.is_empty() && *p != ".") {
        if out.len() > 1 {
            out.push('/');
        }
        out.push_str(part);
    }
    out
}

pub fn join_afc_path(dir: &str, name: &str) -> String {
    let base = normalize_afc_path(dir);
    if base == "/" {
        format!("/{name}")
    } else {
        format!("{base}/{name}")
    }
}

pub fn parent_afc_path(path: &str) -> String {
    let norm = normalize_afc_path(path);
    if norm == "/" {
        return "/".to_string();
    }
    match norm.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(idx) => norm[..idx].to_string(),
    }
}

pub async fn list_dir(
    udid: Option<&str>,
    path: &str,
    app_bundle_id: Option<&str>,
) -> Result<Vec<FileEntry>, IosError> {
    let norm = normalize_afc_path(path);
    let mut afc = connect_afc(udid, app_bundle_id).await?;
    let names = afc
        .list_dir(&norm)
        .await
        .map_err(|e| IosError::Protocol(format!("No se pudo listar {norm}: {e}")))?;

    let mut entries = Vec::with_capacity(names.len());
    for name in names {
        if name == "." || name == ".." {
            continue;
        }
        let full = join_afc_path(&norm, &name);
        let info = afc.get_file_info(&full).await.ok();
        let (is_dir, size, modified) = match info {
            Some(i) => (
                i.st_ifmt == "S_IFDIR",
                i.size as u64,
                i.modified.format("%Y-%m-%d %H:%M").to_string(),
            ),
            None => (false, 0, "—".to_string()),
        };

        let kind = if is_dir {
            "dir".to_string()
        } else {
            classify_kind(&name).to_string()
        };

        entries.push(FileEntry {
            name,
            path: full,
            is_dir,
            size,
            size_text: if is_dir {
                "Carpeta".to_string()
            } else {
                format_bytes(size)
            },
            modified,
            kind,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(entries)
}

pub async fn list_sharing_apps(udid: Option<&str>) -> Result<Vec<SharingApp>, IosError> {
    let (provider, _dev) = connect_provider(udid).await?;
    let mut client = InstallationProxyClient::connect(&provider)
        .await
        .map_err(|e| IosError::Protocol(format!("InstallationProxy: {e}")))?;

    let apps = client
        .get_apps(Some("User"), None)
        .await
        .map_err(|e| IosError::Protocol(format!("Lookup apps: {e}")))?;

    let mut out = Vec::new();
    for (bundle_id, val) in apps {
        let Some(dict) = val.as_dictionary() else {
            continue;
        };
        let file_sharing = dict
            .get("UIFileSharingEnabled")
            .and_then(|v| v.as_boolean())
            .unwrap_or(false);
        let docs_in_place = dict
            .get("LSSupportsOpeningDocumentsInPlace")
            .and_then(|v| v.as_boolean())
            .unwrap_or(false);

        if !file_sharing && !docs_in_place {
            continue;
        }

        let name = dict
            .get("CFBundleDisplayName")
            .or_else(|| dict.get("CFBundleName"))
            .and_then(|v| v.as_string())
            .unwrap_or(&bundle_id)
            .to_string();
        let version = dict
            .get("CFBundleShortVersionString")
            .and_then(|v| v.as_string())
            .unwrap_or("")
            .to_string();

        out.push(SharingApp {
            bundle_id,
            name,
            version,
        });
    }

    out.sort_by_key(|app| app.name.to_lowercase());
    Ok(out)
}

pub async fn download_file(
    udid: Option<&str>,
    remote_path: &str,
    dest_path: &Path,
    app_bundle_id: Option<&str>,
) -> Result<u64, IosError> {
    let mut afc = connect_afc(udid, app_bundle_id).await?;
    let mut remote = afc
        .open(remote_path, AfcFopenMode::RdOnly)
        .await
        .map_err(|e| IosError::Protocol(format!("Abrir {remote_path}: {e}")))?;

    if let Some(parent) = dest_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| IosError::Protocol(format!("Crear directorio: {e}")))?;
    }

    let mut local = tokio::fs::File::create(dest_path)
        .await
        .map_err(|e| IosError::Protocol(format!("Crear {}: {e}", dest_path.display())))?;

    let mut total: u64 = 0;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = remote
            .read(&mut buf)
            .await
            .map_err(|e| IosError::Protocol(format!("Leyendo {remote_path}: {e}")))?;
        if n == 0 {
            break;
        }
        local
            .write_all(&buf[..n])
            .await
            .map_err(|e| IosError::Protocol(format!("Escribiendo archivo local: {e}")))?;
        total += n as u64;
    }
    let _ = remote.close().await;
    Ok(total)
}

pub async fn upload_file(
    udid: Option<&str>,
    local_path: &Path,
    remote_dir: &str,
    app_bundle_id: Option<&str>,
) -> Result<String, IosError> {
    let file_name = local_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| IosError::Protocol("Nombre de archivo inválido".into()))?;
    let remote_path = join_afc_path(remote_dir, file_name);

    let data = tokio::fs::read(local_path)
        .await
        .map_err(|e| IosError::Protocol(format!("Leer {}: {e}", local_path.display())))?;

    let mut afc = connect_afc(udid, app_bundle_id).await?;
    let mut remote = afc
        .open(&remote_path, AfcFopenMode::WrOnly)
        .await
        .map_err(|e| IosError::Protocol(format!("Crear {remote_path}: {e}")))?;

    remote
        .write_entire(&data)
        .await
        .map_err(|e| IosError::Protocol(format!("Subiendo {remote_path}: {e}")))?;
    let _ = remote.close().await;
    Ok(remote_path)
}

pub async fn delete_path(
    udid: Option<&str>,
    remote_path: &str,
    app_bundle_id: Option<&str>,
) -> Result<(), IosError> {
    let mut afc = connect_afc(udid, app_bundle_id).await?;
    afc.remove_all(remote_path)
        .await
        .map_err(|e| IosError::Protocol(format!("Eliminar {remote_path}: {e}")))
}

pub async fn create_dir(
    udid: Option<&str>,
    remote_path: &str,
    app_bundle_id: Option<&str>,
) -> Result<(), IosError> {
    let mut afc = connect_afc(udid, app_bundle_id).await?;
    afc.mk_dir(remote_path)
        .await
        .map_err(|e| IosError::Protocol(format!("Crear carpeta {remote_path}: {e}")))
}

pub async fn download_preview_temp(
    udid: Option<&str>,
    remote_path: &str,
    app_bundle_id: Option<&str>,
) -> Result<PathBuf, IosError> {
    let file_name = remote_path.rsplit('/').next().unwrap_or("preview.jpg");
    let dest = std::env::temp_dir()
        .join("iphone-master-preview")
        .join(file_name);
    download_file(udid, remote_path, &dest, app_bundle_id).await?;
    Ok(dest)
}

fn classify_kind(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "heic" | "heif" | "webp" | "gif" | "dng" => "image",
        "mov" | "mp4" | "m4v" | "mkv" => "video",
        "m4a" | "mp3" | "wav" | "aac" | "m4r" => "audio",
        _ => "file",
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
