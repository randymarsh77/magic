use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects Rust projects via `Cargo.toml`.
pub struct RustDetector;

impl Detector for RustDetector {
    fn name(&self) -> &str {
        "rust"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        if dir.join("Cargo.toml").exists() {
            vec![Overlay::builtin("rust@stable", "rust/stable")]
        } else {
            vec![]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_cargo_toml() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        let overlays = RustDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "rust@stable");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=rust/stable"
        );
    }

    #[test]
    fn test_no_cargo_toml() {
        let tmp = TempDir::new().unwrap();
        let overlays = RustDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
