//! Reports the phone writes when something crashes.

use idevice::crashreportcopymobile::{flush_reports, CrashReportCopyMobileClient};
use idevice::IdeviceService;
use serde_json::{json, Value};

use super::{data_dir, disk, failed, provider, Result};
use crate::IosError;

pub async fn list(udid: &str) -> Result<Value> {
    let provider = provider(udid).await?;
    let failed = failed("Informes de fallos");
    // Only asks for the newest ones: the phone may hang up first, and the list is still good.
    let _ = flush_reports(&provider).await;
    let mut client = CrashReportCopyMobileClient::connect(&provider)
        .await
        .map_err(&failed)?;
    let mut reports: Vec<Value> = client
        .ls(None)
        .await
        .map_err(&failed)?
        .iter()
        .filter_map(|file| describe(file))
        .collect();
    reports.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
    Ok(json!({ "reports": reports }))
}

/// Report names are `Process-2026-12-29-101112.ips`; anything else is a folder or a counter.
fn describe(file: &str) -> Option<Value> {
    let stem = file
        .strip_suffix(".ips")
        .or(file.strip_suffix(".ips.ca.synced"))?;
    let at = stem.len().checked_sub(17)?;
    let (process, date) = (stem.get(..at)?, stem.get(at..)?);
    let date = chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%d-%H%M%S").ok()?;
    let process = process.trim_end_matches(['-', '_', '.']);
    Some(json!({
        "file": file,
        "process": process,
        "date": date.format("%Y-%m-%d %H:%M").to_string(),
        "memory": process == "JetsamEvent",
    }))
}

/// Copies a report to this computer and returns its path.
pub async fn save(udid: &str, name: &str) -> Result<Value> {
    if name.contains('/') || name.starts_with('.') {
        return Err(IosError::Protocol("Nombre de informe no válido".into()));
    }
    let provider = provider(udid).await?;
    let failed = failed("Informes de fallos");
    let mut client = CrashReportCopyMobileClient::connect(&provider)
        .await
        .map_err(&failed)?;
    let report = client.pull(name).await.map_err(&failed)?;
    let path = data_dir("crashes")?.join(name).with_extension("txt");
    std::fs::write(&path, report).map_err(disk)?;
    Ok(json!({ "path": path }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_report_names() {
        let report = describe("My-App-2026-12-29-101112.ips").unwrap();
        assert_eq!(report["process"], "My-App");
        assert_eq!(report["date"], "2026-12-29 10:11");
        assert!(describe("Retired").is_none());
        assert!(describe("ñ.ips").is_none());
    }
}
