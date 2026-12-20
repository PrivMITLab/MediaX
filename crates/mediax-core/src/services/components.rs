//! Signed component manifest schema and safe update selection logic.
//!
//! Keeps MediaX application updates strictly separate from individual engine
//! component updates (`yt-dlp`, `ffmpeg`+`ffprobe` pair, `mpv`, `streamlink`,
//! `gallery-dl`, `aria2`).

use crate::services::update::compare_versions;
use serde::{Deserialize, Serialize};

/// Lifecycle state displayed in the Component Manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComponentState {
    Installed,
    Missing,
    UpToDate,
    UpdateAvailable,
    Outdated,
    Unsupported,
    UpdateFailed,
    VerificationFailed,
    Unknown,
}

impl ComponentState {
    pub fn label(self) -> &'static str {
        match self {
            ComponentState::Installed => "Installed",
            ComponentState::Missing => "Missing",
            ComponentState::UpToDate => "Up to Date",
            ComponentState::UpdateAvailable => "Update Available",
            ComponentState::Outdated => "Outdated",
            ComponentState::Unsupported => "Unsupported",
            ComponentState::UpdateFailed => "Update Failed",
            ComponentState::VerificationFailed => "Verification Failed",
            ComponentState::Unknown => "Unknown",
        }
    }
}

/// Top-level `components-manifest.json` schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentManifest {
    pub schema_version: u32,
    pub generated_at: String,
    pub components: Vec<ComponentArtifact>,
}

/// One verified platform/arch component artifact entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentArtifact {
    pub id: String,
    pub version: String,
    pub channel: String,
    pub platform: String,
    pub arch: String,
    pub download_url: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub license: String,
    pub distributor: String,
    pub min_mediax_version: String,
    #[serde(default)]
    pub paired_with: Option<String>,
    #[serde(default)]
    pub changelog_url: Option<String>,
}

/// Select the matching artifact for `(component_id, os, arch, channel)`.
pub fn select_component_asset<'a>(
    manifest: &'a ComponentManifest,
    component_id: &str,
    platform: &str,
    arch: &str,
    channel: &str,
) -> Option<&'a ComponentArtifact> {
    manifest.components.iter().find(|c| {
        c.id.eq_ignore_ascii_case(component_id)
            && c.platform.eq_ignore_ascii_case(platform)
            && c.arch.eq_ignore_ascii_case(arch)
            && c.channel.eq_ignore_ascii_case(channel)
    })
}

/// Reject downgrade attacks when validating a candidate component version.
pub fn is_valid_component_upgrade(installed: &str, candidate: &str) -> bool {
    compare_versions(candidate.trim(), installed.trim()) == std::cmp::Ordering::Greater
}

/// Compute honest [`ComponentState`] from installed vs manifest version.
pub fn evaluate_component_state(installed: Option<&str>, latest: Option<&str>) -> ComponentState {
    let Some(inst) = installed.map(str::trim).filter(|s| !s.is_empty()) else {
        return ComponentState::Missing;
    };
    let Some(lat) = latest.map(str::trim).filter(|s| !s.is_empty()) else {
        return ComponentState::Installed;
    };
    match compare_versions(inst, lat) {
        std::cmp::Ordering::Less => ComponentState::UpdateAvailable,
        std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => ComponentState::UpToDate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> ComponentManifest {
        ComponentManifest {
            schema_version: 1,
            generated_at: "2026-12-20T00:00:00Z".into(),
            components: vec![ComponentArtifact {
                id: "yt-dlp".into(),
                version: "2026.12.12".into(),
                channel: "stable".into(),
                platform: "windows".into(),
                arch: "x86_64".into(),
                download_url:
                    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe".into(),
                size_bytes: 18_000_000,
                sha256: "abc".into(),
                license: "Unlicense".into(),
                distributor: "yt-dlp".into(),
                min_mediax_version: "0.1.0".into(),
                paired_with: None,
                changelog_url: None,
            }],
        }
    }

    #[test]
    fn selects_matching_platform_and_arch_only() {
        let m = sample_manifest();
        assert!(select_component_asset(&m, "yt-dlp", "windows", "x86_64", "stable").is_some());
        assert!(select_component_asset(&m, "yt-dlp", "linux", "x86_64", "stable").is_none());
    }

    #[test]
    fn blocks_downgrade_and_evaluates_state() {
        assert!(is_valid_component_upgrade("2026.12.10", "2026.12.12"));
        assert!(!is_valid_component_upgrade("2026.12.12", "2026.12.10"));
        assert_eq!(
            evaluate_component_state(None, Some("2026.12.12")),
            ComponentState::Missing
        );
        assert_eq!(
            evaluate_component_state(Some("2026.12.12"), Some("2026.12.12")),
            ComponentState::UpToDate
        );
        assert_eq!(
            evaluate_component_state(Some("2026.12.01"), Some("2026.12.12")),
            ComponentState::UpdateAvailable
        );
    }
}
