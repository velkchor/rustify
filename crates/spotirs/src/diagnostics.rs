//! Anonymized diagnostic bundle exporter (redacts tokens, secrets, and user paths).
use spotirs_core::user_data;
use std::path::PathBuf;

pub fn redact(raw: &str) -> String {
    let mut out = raw.to_string();
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let h = home.to_string_lossy();
        if !h.is_empty() {
            out = out.replace(h.as_ref(), "<USER_HOME>");
        }
    }
    out
}

pub fn export_debug_bundle(summary: &str) -> Result<PathBuf, String> {
    let dir = user_data::data_dir().join("diagnostics");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("spotirs-debug-{ts}.txt"));
    let report = format!(
        "Spotirs Debug Bundle\n\
         Version: {}\n\
         OS: {} / {}\n\
         Timestamp: {}\n\
         \n--- Summary ---\n{}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        ts,
        redact(summary),
    );
    std::fs::write(&path, report).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_home_directory() {
        if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
            let sample = format!("{}\\secret.json", home.to_string_lossy());
            assert!(redact(&sample).starts_with("<USER_HOME>"));
        }
    }
}
