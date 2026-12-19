//! Diagnostics: dependency health snapshot and environment report.

use crate::engines::ffmpeg::Ffmpeg;
use crate::engines::ytdlp::YtDlp;
use crate::services::update::DependencyStatus;
use std::path::PathBuf;

/// Full diagnostics report for the Diagnostics screen.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DiagnosticsReport {
    pub platform: String,
    pub app_version: String,
    pub data_dir: String,
    pub log_dir: String,
    pub dependencies: Vec<DependencyStatus>,
}

/// Check every engine dependency and return its status.
pub async fn check_dependencies(
    managed_bin_dirs: &[PathBuf],
    app_version: &str,
) -> DiagnosticsReport {
    let mut deps = Vec::new();

    match YtDlp::detect(managed_bin_dirs) {
        Ok(engine) => {
            let version = engine.version().await.unwrap_or_default();
            deps.push(DependencyStatus {
                name: "yt-dlp".into(),
                available: !version.is_empty(),
                version: version.clone(),
                path: engine.binary.to_string_lossy().to_string(),
                healthy: !version.is_empty(),
                message: if version.is_empty() {
                    "binary found but --version failed".into()
                } else {
                    format!("ready ({})", version)
                },
            });
        }
        Err(e) => deps.push(DependencyStatus::missing("yt-dlp", &e.to_string())),
    }

    match Ffmpeg::detect(managed_bin_dirs) {
        Ok(engine) => {
            let ok = engine.version().await.is_ok();
            deps.push(DependencyStatus {
                name: "ffmpeg".into(),
                available: ok,
                version: if ok { "detected".into() } else { String::new() },
                path: engine.binary.to_string_lossy().to_string(),
                healthy: ok,
                message: if ok {
                    "ready".into()
                } else {
                    "binary found but failed to run".into()
                },
            });
        }
        Err(e) => deps.push(DependencyStatus::missing("ffmpeg", &e.to_string())),
    }

    // ffprobe lives next to ffmpeg in every supported distribution.
    let ffprobe = match Ffmpeg::detect(managed_bin_dirs) {
        Ok(ff) => {
            let p = ff
                .binary
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(if cfg!(windows) {
                    "ffprobe.exe"
                } else {
                    "ffprobe"
                });
            if p.is_file() {
                DependencyStatus {
                    name: "ffprobe".into(),
                    available: true,
                    version: "detected".into(),
                    path: p.to_string_lossy().to_string(),
                    healthy: true,
                    message: "ready".into(),
                }
            } else {
                DependencyStatus::missing("ffprobe", "not found next to ffmpeg")
            }
        }
        Err(e) => DependencyStatus::missing("ffprobe", &e.to_string()),
    };
    deps.push(ffprobe);

    let (data_dir, _, log_dir) = crate::platform::ensure_app_dirs().unwrap_or_else(|_| {
        (
            PathBuf::from("(unresolved)"),
            PathBuf::new(),
            PathBuf::from("(unresolved)"),
        )
    });

    DiagnosticsReport {
        platform: crate::platform::desktop::platform_name().to_string(),
        app_version: app_version.to_string(),
        data_dir: data_dir.to_string_lossy().to_string(),
        log_dir: log_dir.to_string_lossy().to_string(),
        dependencies: deps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn report_always_has_three_engines() {
        let report = check_dependencies(&[], "0.1.0").await;
        assert_eq!(report.dependencies.len(), 3);
        assert_eq!(report.dependencies[0].name, "yt-dlp");
        assert_eq!(report.dependencies[1].name, "ffmpeg");
        assert_eq!(report.dependencies[2].name, "ffprobe");
    }
}
