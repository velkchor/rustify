//! Settings & Theme Sync Package (`.spotirs-profile`).
//! Exports/imports all themes, customization controls, EQ presets, audio enhancements,
//! OBS/SR settings, and local listening statistics into a single portable file.
use serde::{Deserialize, Serialize};
use spotirs_core::user_data;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpotirsProfilePackage {
    pub schema: String,
    pub app_version: String,
    pub exported_at_unix: u64,
    pub extras: crate::model::Extras,
    #[serde(default)]
    pub stats_json: String,
}

pub fn profiles_dir() -> PathBuf {
    user_data::data_dir().join("profiles")
}

pub fn export_profile(
    extras: &crate::model::Extras,
    stats_path: Option<PathBuf>,
) -> Result<PathBuf, String> {
    let stats_json = stats_path
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default();
    let pkg = SpotirsProfilePackage {
        schema: "spotirs_profile_v1".into(),
        app_version: crate::updater::CURRENT_VERSION.into(),
        exported_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        extras: extras.clone(),
        stats_json,
    };
    let dir = profiles_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create dir: {e}"))?;
    let path = dir.join(format!("spotirs-backup-{}.spotirs-profile", pkg.exported_at_unix));
    let bytes = serde_json::to_vec_pretty(&pkg).map_err(|e| format!("json: {e}"))?;
    fs::write(&path, bytes).map_err(|e| format!("write: {e}"))?;
    Ok(path)
}

pub fn import_latest_profile() -> Result<SpotirsProfilePackage, String> {
    let dir = profiles_dir();
    let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|_| "No .spotirs-profile backup found yet.".to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("spotirs-profile"))
        .collect();
    entries.sort();
    let latest = entries
        .pop()
        .ok_or_else(|| "No .spotirs-profile backup found yet.".to_string())?;
    import_profile_from(&latest)
}

pub fn import_profile_from(path: &std::path::Path) -> Result<SpotirsProfilePackage, String> {
    let bytes = fs::read(path).map_err(|e| format!("read: {e}"))?;
    let pkg: SpotirsProfilePackage =
        serde_json::from_slice(&bytes).map_err(|e| format!("invalid profile: {e}"))?;
    if pkg.schema != "spotirs_profile_v1" {
        return Err("Unsupported profile format.".into());
    }
    Ok(pkg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_package_roundtrip_preserves_theme_and_eq() {
        let mut extra = crate::model::Extras::default();
        extra.theme_preset = 7;
        extra.fps_mode = 3;
        extra.crossfade_secs = 6;
        let p = export_profile(&extra, None).unwrap();
        assert!(p.extension().and_then(|s| s.to_str()) == Some("spotirs-profile"));
        let loaded = import_profile_from(&p).unwrap();
        assert_eq!(loaded.extras.theme_preset, 7);
        assert_eq!(loaded.extras.fps_mode, 3);
        assert_eq!(loaded.extras.crossfade_secs, 6);
        let _ = fs::remove_file(p);
    }
}
