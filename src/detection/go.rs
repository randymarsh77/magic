use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects Go projects via `go.mod`.
pub struct GoDetector;

impl Detector for GoDetector {
    fn name(&self) -> &str {
        "go"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        let go_mod = dir.join("go.mod");
        if !go_mod.exists() {
            return vec![];
        }

        // Try to read the Go version from go.mod (`go X.Y` directive)
        if let Some(version) = read_go_version(&go_mod) {
            vec![Overlay::builtin(
                format!("go@{version}"),
                format!("go/{version}"),
            )]
        } else {
            vec![Overlay::builtin("go@latest", "go/latest")]
        }
    }
}

fn read_go_version(go_mod: &Path) -> Option<String> {
    let content = std::fs::read_to_string(go_mod).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(version) = trimmed.strip_prefix("go ") {
            let version = version.trim().to_string();
            if !version.is_empty() {
                return Some(version);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_go_mod_with_version() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("go.mod"),
            "module example.com/app\n\ngo 1.21\n",
        )
        .unwrap();
        let overlays = GoDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "go@1.21");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=go/1.21"
        );
    }

    #[test]
    fn test_go_mod_without_version() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("go.mod"), "module example.com/app\n").unwrap();
        let overlays = GoDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "go@latest");
    }

    #[test]
    fn test_no_go_mod() {
        let tmp = TempDir::new().unwrap();
        let overlays = GoDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
