use crate::overlay::Overlay;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Contents of a `.magic` file, which allows per-project customization.
///
/// Example `.magic` file:
/// ```json
/// {
///   "overlays": [
///     {
///       "name": "custom-tool@1.0",
///       "flake_ref": "github:myorg/nix-overlays?dir=custom-tool/1.0",
///       "builtin": false
///     }
///   ],
///   "disable_auto_detect": false
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MagicFile {
    /// Additional overlays to apply unconditionally in this directory.
    #[serde(default)]
    pub overlays: Vec<Overlay>,

    /// When true, disable automatic project-file detection and only use
    /// the overlays explicitly listed here.
    #[serde(default)]
    pub disable_auto_detect: bool,
}

impl MagicFile {
    /// Load a `.magic` file from `dir`, or return a default if none exists.
    pub fn load(dir: &Path) -> Result<Self> {
        let path = dir.join(".magic");
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read .magic file: {}", path.display()))?;
        let magic_file: Self = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse .magic file: {}", path.display()))?;
        Ok(magic_file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_missing_file_returns_default() {
        let tmp = TempDir::new().unwrap();
        let mf = MagicFile::load(tmp.path()).unwrap();
        assert!(mf.overlays.is_empty());
        assert!(!mf.disable_auto_detect);
    }

    #[test]
    fn test_load_with_overlays() {
        let tmp = TempDir::new().unwrap();
        let content = r#"{
            "overlays": [
                {
                    "name": "custom@1.0",
                    "flake_ref": "github:user/repo?dir=custom/1.0",
                    "builtin": false
                }
            ]
        }"#;
        fs::write(tmp.path().join(".magic"), content).unwrap();
        let mf = MagicFile::load(tmp.path()).unwrap();
        assert_eq!(mf.overlays.len(), 1);
        assert_eq!(mf.overlays[0].name, "custom@1.0");
        assert!(!mf.overlays[0].builtin);
    }

    #[test]
    fn test_load_disable_auto_detect() {
        let tmp = TempDir::new().unwrap();
        let content = r#"{"disable_auto_detect": true}"#;
        fs::write(tmp.path().join(".magic"), content).unwrap();
        let mf = MagicFile::load(tmp.path()).unwrap();
        assert!(mf.disable_auto_detect);
        assert!(mf.overlays.is_empty());
    }
}
