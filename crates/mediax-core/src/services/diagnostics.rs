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

/// Extract a compact version label from `ffmpeg -version`, `ffprobe -version`,
/// or `vlc --version` first line.
pub fn parse_short_version(line: &str, tool: &str) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_lowercase();
    if let Some(idx) = lower.find("version ") {
        let rest = &trimmed[idx + "version ".len()..];
        let token = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches(',');
        if !token.is_empty() {
            return token.to_string();
        }
    }
    // VLC outputs e.g. "VLC media player 3.0.21 Vetinari ..."
    if tool.eq_ignore_ascii_case("vlc") {
        if let Some(tok) = trimmed
            .split_whitespace()
            .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))
        {
            return tok.to_string();
        }
    }
    trimmed.to_string()
}

async fn read_tool_version(binary: &std::path::Path, flag: &str, tool: &str) -> Option<String> {
    let mut cmd = tokio::process::Command::new(binary);
    cmd.arg(flag).stdin(std::process::Stdio::null());
    crate::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let first = text.lines().next().unwrap_or("");
    let v = parse_short_version(first, tool);
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

/// Check every engine dependency (including optional VLC) and return its status.
pub async fn check_dependencies(
    managed_bin_dirs: &[PathBuf],
    app_version: &str,
) -> DiagnosticsReport {
    let mut deps = Vec::new();

    // Detect binaries synchronously, then query versions in parallel so startup
    // diagnostics never stall on sequential process spawns (notably on Windows
    // where antivirus may scan fresh engine binaries on first run).
    let yt_engine = YtDlp::detect(managed_bin_dirs);
    let ff_engine = Ffmpeg::detect(managed_bin_dirs);
    // ffprobe lives next to ffmpeg in every supported distribution.
    let ffprobe_path = match &ff_engine {
        Ok(ff) => Some(
            ff.binary
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(if cfg!(windows) {
                    "ffprobe.exe"
                } else {
                    "ffprobe"
                }),
        ),
        Err(_) => None,
    };

    let (yt_status, ff_status, fp_status) = tokio::join!(
        async {
            match &yt_engine {
                Ok(engine) => {
                    let version = engine.version().await.unwrap_or_default();
                    let source = crate::services::update::engine_source_label(
                        &engine.binary,
                        managed_bin_dirs,
                    );
                    DependencyStatus {
                        name: "yt-dlp".into(),
                        available: !version.is_empty(),
                        version: version.clone(),
                        path: engine.binary.to_string_lossy().to_string(),
                        healthy: !version.is_empty(),
                        message: if version.is_empty() {
                            "binary found but --version failed".into()
                        } else {
                            format!("ready ({}, {})", version, source)
                        },
                    }
                }
                Err(e) => DependencyStatus::missing("yt-dlp", &e.to_string()),
            }
        },
        async {
            match &ff_engine {
                Ok(engine) => {
                    let ver = engine
                        .version()
                        .await
                        .ok()
                        .map(|line| parse_short_version(&line, "ffmpeg"));
                    let ok = ver.as_deref().is_some_and(|v| !v.is_empty());
                    let source = crate::services::update::engine_source_label(
                        &engine.binary,
                        managed_bin_dirs,
                    );
                    DependencyStatus {
                        name: "ffmpeg".into(),
                        available: ok,
                        version: ver.clone().unwrap_or_default(),
                        path: engine.binary.to_string_lossy().to_string(),
                        healthy: ok,
                        message: if ok {
                            format!("ready ({})", source)
                        } else {
                            "binary found but failed to run".into()
                        },
                    }
                }
                Err(e) => DependencyStatus::missing("ffmpeg", &e.to_string()),
            }
        },
        async {
            match &ffprobe_path {
                Some(p) if p.is_file() => {
                    let ver = read_tool_version(p, "-version", "ffprobe")
                        .await
                        .unwrap_or_else(|| "detected".into());
                    let source = crate::services::update::engine_source_label(p, managed_bin_dirs);
                    DependencyStatus {
                        name: "ffprobe".into(),
                        available: true,
                        version: ver,
                        path: p.to_string_lossy().to_string(),
                        healthy: true,
                        message: format!("ready ({})", source),
                    }
                }
                Some(_) => DependencyStatus::missing("ffprobe", "not found next to ffmpeg"),
                None => match &ff_engine {
                    Err(e) => DependencyStatus::missing("ffprobe", &e.to_string()),
                    Ok(_) => DependencyStatus::missing("ffprobe", "not found next to ffmpeg"),
                },
            }
        },
    );
    deps.push(yt_status);
    deps.push(ff_status);
    deps.push(fp_status);

    // Optional VLC playback engine (preferred for live streams & local playback).
    // On Windows, `vlc.exe --version` opens a console window, writes `vlc-help.txt`,
    // and blocks waiting for "Press the RETURN key to continue...", hanging startup
    // dependency checks — so never spawn `vlc.exe --version` on Windows.
    let vlc = match crate::platform::find_vlc() {
        Some(path) => {
            let ver = if cfg!(windows) {
                "installed".into()
            } else {
                read_tool_version(&path, "--version", "vlc")
                    .await
                    .unwrap_or_else(|| "detected".into())
            };
            DependencyStatus {
                name: "vlc".into(),
                available: true,
                version: ver,
                path: path.to_string_lossy().to_string(),
                healthy: true,
                message: "VLC ready".into(),
            }
        }
        None => DependencyStatus::missing("vlc", "optional — install VLC for full playback"),
    };
    deps.push(vlc);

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

    #[test]
    fn parses_tool_versions() {
        assert_eq!(
            parse_short_version(
                "ffmpeg version 7.1-essentials_build-www.gyan.dev Copyright (c) 2000-2024",
                "ffmpeg"
            ),
            "7.1-essentials_build-www.gyan.dev"
        );
        assert_eq!(
            parse_short_version(
                "VLC media player 3.0.21 Vetinari (revision 3.0.21-0)",
                "vlc"
            ),
            "3.0.21"
        );
    }

    #[tokio::test]
    async fn report_always_has_four_engines() {
        let report = check_dependencies(&[], "0.1.0-alpha.1").await;
        assert_eq!(report.dependencies.len(), 4);
        assert_eq!(report.dependencies[0].name, "yt-dlp");
        assert_eq!(report.dependencies[1].name, "ffmpeg");
        assert_eq!(report.dependencies[2].name, "ffprobe");
        assert_eq!(report.dependencies[3].name, "vlc");
    }
}
