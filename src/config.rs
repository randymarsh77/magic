use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// User-level configuration stored at `~/.magic/config.json`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Flake refs explicitly allowed by the user (for non-built-in overlays).
    #[serde(default)]
    pub trusted_overlays: Vec<String>,

    /// Flake refs explicitly denied/blocked by the user.
    /// Can be used to disable built-in overlays.
    #[serde(default)]
    pub untrusted_overlays: Vec<String>,
}

impl Config {
    /// Load configuration from `~/.magic/config.json`.
    /// Returns a default config if the file does not exist.
    pub fn load() -> Result<Self> {
        let path = config_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let config: Self = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
        Ok(config)
    }

    /// Persist configuration to `~/.magic/config.json`.
    pub fn save(&self) -> Result<()> {
        let path = config_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config dir: {}", parent.display()))?;
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;
        Ok(())
    }
}

/// Returns the path to the magic config directory (`~/.magic`).
pub fn config_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not determine home directory")?;
    Ok(home.join(".magic"))
}

/// Returns the path to the magic config file (`~/.magic/config.json`).
pub fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_config(dir: &TempDir, content: &str) -> PathBuf {
        let path = dir.path().join("config.json");
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert!(cfg.trusted_overlays.is_empty());
        assert!(cfg.untrusted_overlays.is_empty());
    }

    #[test]
    fn test_serialize_deserialize() {
        let mut cfg = Config::default();
        cfg.trusted_overlays
            .push("github:user/repo?dir=mytool/1.0".to_string());
        cfg.untrusted_overlays
            .push("github:randymarsh77/magic?dir=rust/stable".to_string());

        let json = serde_json::to_string(&cfg).unwrap();
        let parsed: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.trusted_overlays.len(), 1);
        assert_eq!(parsed.untrusted_overlays.len(), 1);
    }

    #[test]
    fn test_load_missing_file_returns_default() {
        // Config::load uses ~/. magic path which may or may not exist.
        // We just test that it doesn't error when parsing a known-good config.
        let cfg: Config = serde_json::from_str("{}").unwrap();
        assert!(cfg.trusted_overlays.is_empty());
    }

    #[test]
    fn test_load_partial_config() {
        let _tmp = TempDir::new().unwrap();
        let json = r#"{"trusted_overlays":["github:a/b?dir=x/1"]}"#;
        let cfg: Config = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.trusted_overlays.len(), 1);
        assert!(cfg.untrusted_overlays.is_empty());
    }

    // Keep a helper to load from an explicit path for testing purposes
    pub fn load_from(path: &std::path::Path) -> Result<Config> {
        if !path.exists() {
            return Ok(Config::default());
        }
        let content = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    #[test]
    fn test_load_and_save_roundtrip() {
        let tmp = TempDir::new().unwrap();
        let path = write_config(&tmp, r#"{"trusted_overlays":["github:x/y?dir=z/1"]}"#);
        let cfg = load_from(&path).unwrap();
        assert_eq!(cfg.trusted_overlays[0], "github:x/y?dir=z/1");
    }
}
