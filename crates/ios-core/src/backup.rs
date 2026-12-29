use std::future::Future;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use idevice::services::mobilebackup2::{
    BackupDelegate, BackupProgress, DirEntryInfo, FsBackupDelegate, MobileBackup2Client,
};
use idevice::{IdeviceError, IdeviceService};
use serde::{Deserialize, Serialize};

use crate::files::format_bytes;
use crate::{connect_provider, friendly_model_name, IosError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalBackupSummary {
    pub udid: String,
    pub path: String,
    pub device_name: String,
    pub model_name: String,
    pub ios_version: String,
    pub last_backup_date: String,
    pub size_bytes: u64,
    pub size_text: String,
    pub is_encrypted: bool,
    pub has_manifest_db: bool,
}

#[derive(Debug, Clone)]
pub struct BackupStatusUpdate {
    pub percent: f64,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub files_count: u32,
}

pub fn default_backup_root() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Backups").join("iPhoneMaster")
}

pub fn list_local_backups(root: &Path) -> Vec<LocalBackupSummary> {
    let mut results = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return results;
    };

    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let udid = entry.file_name().to_string_lossy().to_string();
        let info_path = dir.join("Info.plist");
        let manifest_plist_path = dir.join("Manifest.plist");
        let manifest_db_path = dir.join("Manifest.db");

        let mut device_name = udid.clone();
        let mut model_name = "iPhone".to_string();
        let mut ios_version = "—".to_string();
        let mut last_backup_date = "—".to_string();

        if let Ok(plist::Value::Dictionary(dict)) = plist::Value::from_file(&info_path) {
            if let Some(s) = dict.get("Device Name").and_then(|v| v.as_string()) {
                device_name = s.to_string();
            }
            if let Some(s) = dict.get("Product Type").and_then(|v| v.as_string()) {
                model_name = friendly_model_name(s);
            }
            if let Some(s) = dict.get("Product Version").and_then(|v| v.as_string()) {
                ios_version = s.to_string();
            }
            if let Some(d) = dict.get("Last Backup Date").and_then(|v| v.as_date()) {
                let s = d.to_xml_format();
                last_backup_date = s.replace('T', " ").trim_end_matches('Z').to_string();
            }
        }

        let is_encrypted = plist::Value::from_file(&manifest_plist_path)
            .ok()
            .and_then(|v| {
                v.as_dictionary()
                    .and_then(|d| d.get("IsEncrypted"))
                    .and_then(|b| b.as_boolean())
            })
            .unwrap_or(false);

        let size_bytes = dir_size_bytes(&dir);

        results.push(LocalBackupSummary {
            udid,
            path: dir.display().to_string(),
            device_name,
            model_name,
            ios_version,
            last_backup_date,
            size_bytes,
            size_text: format_bytes(size_bytes),
            is_encrypted,
            has_manifest_db: manifest_db_path.is_file(),
        });
    }

    results.sort_by(|a, b| b.last_backup_date.cmp(&a.last_backup_date));
    results
}

fn dir_size_bytes(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(rd) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            } else if meta.is_dir() {
                total = total.saturating_add(dir_size_bytes(&p));
            }
        }
    }
    total
}

struct ProgressBackupDelegate<F>
where
    F: Fn(BackupStatusUpdate) + Send + Sync,
{
    callback: Arc<F>,
    files_count: AtomicU32,
    last_emit: Mutex<Instant>,
}

impl<F> BackupDelegate for ProgressBackupDelegate<F>
where
    F: Fn(BackupStatusUpdate) + Send + Sync,
{
    fn get_free_disk_space(&self, path: &Path) -> u64 {
        FsBackupDelegate.get_free_disk_space(path)
    }

    fn open_file_read<'a>(
        &'a self,
        path: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn Read + Send>, IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.open_file_read(path)
    }

    fn create_file_write<'a>(
        &'a self,
        path: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn Write + Send>, IdeviceError>> + Send + 'a>>
    {
        FsBackupDelegate.create_file_write(path)
    }

    fn create_dir_all<'a>(
        &'a self,
        path: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.create_dir_all(path)
    }

    fn remove<'a>(
        &'a self,
        path: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.remove(path)
    }

    fn rename<'a>(
        &'a self,
        from: &'a Path,
        to: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.rename(from, to)
    }

    fn copy<'a>(
        &'a self,
        src: &'a Path,
        dst: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.copy(src, dst)
    }

    fn exists<'a>(&'a self, path: &'a Path) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        FsBackupDelegate.exists(path)
    }

    fn is_dir<'a>(&'a self, path: &'a Path) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        FsBackupDelegate.is_dir(path)
    }

    fn list_dir<'a>(
        &'a self,
        path: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DirEntryInfo>, IdeviceError>> + Send + 'a>> {
        FsBackupDelegate.list_dir(path)
    }

    fn on_file_received(&self, _path: &str, file_count: u32) {
        self.files_count.store(file_count, Ordering::Relaxed);
    }

    fn on_progress(&self, progress: BackupProgress) {
        let should_emit = {
            if let Ok(mut last) = self.last_emit.lock() {
                if last.elapsed().as_millis() >= 250 || progress.overall_progress >= 99.9 {
                    *last = Instant::now();
                    true
                } else {
                    false
                }
            } else {
                false
            }
        };

        if should_emit {
            (self.callback)(BackupStatusUpdate {
                percent: progress.overall_progress.clamp(0.0, 100.0),
                bytes_done: progress.session_bytes_done,
                bytes_total: progress.session_bytes_total,
                files_count: self.files_count.load(Ordering::Relaxed),
            });
        }
    }
}

pub async fn run_local_backup<F>(
    udid: Option<&str>,
    backup_root: &Path,
    on_progress: F,
) -> Result<PathBuf, IosError>
where
    F: Fn(BackupStatusUpdate) + Send + Sync + 'static,
{
    tokio::fs::create_dir_all(backup_root)
        .await
        .map_err(|e| IosError::Protocol(format!("Crear {}: {e}", backup_root.display())))?;

    let (provider, dev) = connect_provider(udid).await?;
    let mut client = MobileBackup2Client::connect(&provider)
        .await
        .map_err(|e| IosError::Protocol(format!("MobileBackup2: {e}")))?;

    let delegate = ProgressBackupDelegate {
        callback: Arc::new(on_progress),
        files_count: AtomicU32::new(0),
        last_emit: Mutex::new(Instant::now()),
    };

    client
        .backup_from_path(backup_root, Some(&dev.udid), None, &delegate)
        .await
        .map_err(|e| IosError::Protocol(format!("Backup fallido: {e}")))?;

    Ok(backup_root.join(&dev.udid))
}
