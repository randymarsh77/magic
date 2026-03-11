use crate::overlay::Overlay;
use std::path::Path;

mod dotnet;
mod go;
mod node;
mod python;
mod ruby;
mod rust_lang;

/// A detection plugin inspects a directory and returns any overlays it detects.
pub trait Detector: Send + Sync {
    /// Name of this detector (for display/debug).
    #[allow(dead_code)]
    fn name(&self) -> &str;
    /// Inspect `dir` and return detected overlays.
    fn detect(&self, dir: &Path) -> Vec<Overlay>;
}

/// Returns the list of all built-in detectors.
pub fn builtin_detectors() -> Vec<Box<dyn Detector>> {
    vec![
        Box::new(node::NodeDetector),
        Box::new(dotnet::DotnetDetector),
        Box::new(rust_lang::RustDetector),
        Box::new(go::GoDetector),
        Box::new(python::PythonDetector),
        Box::new(ruby::RubyDetector),
    ]
}

/// Run all detectors against `dir` and return the aggregated overlay list.
pub fn detect_overlays(dir: &Path) -> Vec<Overlay> {
    let detectors = builtin_detectors();
    let mut overlays = Vec::new();
    for detector in &detectors {
        overlays.extend(detector.detect(dir));
    }
    crate::overlay::merge_overlays(overlays)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_detect_empty_dir() {
        let tmp = TempDir::new().unwrap();
        let overlays = detect_overlays(tmp.path());
        assert!(overlays.is_empty());
    }

    #[test]
    fn test_detect_nvmrc() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".nvmrc"), "20.0.0\n").unwrap();
        let overlays = detect_overlays(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert!(overlays[0].name.contains("nodejs"));
        assert!(overlays[0].flake_ref.contains("node/20.0.0"));
    }

    #[test]
    fn test_detect_global_json() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("global.json"),
            r#"{"sdk":{"version":"8.0.100"}}"#,
        )
        .unwrap();
        let overlays = detect_overlays(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert!(overlays[0].name.contains("dotnet"));
        assert!(overlays[0].flake_ref.contains("dotnet/8.0.100"));
    }

    #[test]
    fn test_detect_multiple() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".nvmrc"), "18\n").unwrap();
        fs::write(tmp.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        let overlays = detect_overlays(tmp.path());
        assert_eq!(overlays.len(), 2);
    }
}
