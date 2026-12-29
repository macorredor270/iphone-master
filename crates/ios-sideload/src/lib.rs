use std::path::{Path, PathBuf};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum SideloadError {
    #[error("xtool no encontrado en PATH ni en ~/.local/bin/xtool")]
    XtoolNotFound,
    #[error("El archivo IPA no existe: {0}")]
    MissingIpa(String),
    #[error("Error ejecutando xtool: {0}")]
    ExecFailed(String),
    #[error("{0}")]
    Limit(&'static str),
}

/// The limits of a free Apple account, which xtool prints as raw server answers.
fn limit(line: &str) -> Option<&'static str> {
    if line.contains("maximum App ID limit") {
        Some("Límite de Apple: una cuenta gratuita solo registra 10 apps nuevas cada 7 días. Espera a que caduque alguna o usa LiveContainer.")
    } else if line.contains("maximum number of installed apps") {
        Some("Límite de Apple: una cuenta gratuita solo tiene 3 apps instaladas a la vez. Borra una o usa LiveContainer.")
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct XtoolInfo {
    pub binary_path: PathBuf,
    pub version: String,
}

pub fn find_xtool_binary() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME") {
        let candidate = PathBuf::from(home).join(".local/bin/xtool");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("xtool");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub async fn detect_xtool() -> Option<XtoolInfo> {
    let binary_path = find_xtool_binary()?;
    let out = Command::new(&binary_path)
        .arg("--version")
        .output()
        .await
        .ok()?;
    let version = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Some(XtoolInfo {
        binary_path,
        version: if version.is_empty() {
            "detectado".into()
        } else {
            version
        },
    })
}

pub async fn install_ipa_with_xtool<F>(
    ipa_path: &Path,
    udid: Option<&str>,
    mut on_log: F,
) -> Result<(), SideloadError>
where
    F: FnMut(String) + Send,
{
    if !ipa_path.is_file() {
        return Err(SideloadError::MissingIpa(ipa_path.display().to_string()));
    }
    let bin = find_xtool_binary().ok_or(SideloadError::XtoolNotFound)?;

    let mut cmd = Command::new(&bin);
    cmd.arg("install");
    if let Some(u) = udid {
        if !u.is_empty() {
            cmd.arg("--udid").arg(u);
        }
    }
    cmd.arg(ipa_path);
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    on_log(format!(
        "[xtool] Instalando {} ...",
        ipa_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("app.ipa")
    ));

    let mut child = cmd
        .spawn()
        .map_err(|e| SideloadError::ExecFailed(e.to_string()))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    if let Some(out) = stdout {
        let mut reader = BufReader::new(out).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            if !line.trim().is_empty() {
                on_log(format!("[xtool] {line}"));
            }
        }
    }

    let mut reached = None;
    if let Some(err) = stderr {
        let mut reader = BufReader::new(err).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            if !line.trim().is_empty() {
                reached = reached.or(limit(&line));
                on_log(format!("[xtool:stderr] {line}"));
            }
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| SideloadError::ExecFailed(e.to_string()))?;

    if status.success() {
        on_log("[xtool] IPA instalada correctamente.".to_string());
        Ok(())
    } else if let Some(limit) = reached {
        Err(SideloadError::Limit(limit))
    } else {
        Err(SideloadError::ExecFailed(format!(
            "xtool terminó con código {:?}",
            status.code()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::limit;

    #[test]
    fn explains_the_limits_of_a_free_account() {
        let answer = r#"detail: "Your maximum App ID limit has been reached. You may create up to 10 App IDs every 7 days.""#;
        assert!(limit(answer).unwrap().contains("7 días"));
        assert!(limit("Error: no device").is_none());
    }
}
