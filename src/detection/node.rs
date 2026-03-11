use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects NodeJS projects via `.nvmrc` or `.node-version` files.
pub struct NodeDetector;

impl Detector for NodeDetector {
    fn name(&self) -> &str {
        "node"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        // .nvmrc takes priority, then .node-version
        let version = read_version_file(dir, ".nvmrc")
            .or_else(|| read_version_file(dir, ".node-version"));

        match version {
            Some(v) => vec![Overlay::builtin(
                format!("nodejs@{v}"),
                format!("node/{v}"),
            )],
            None => vec![],
        }
    }
}

fn read_version_file(dir: &Path, filename: &str) -> Option<String> {
    let path = dir.join(filename);
    if path.exists() {
        let raw = std::fs::read_to_string(&path).ok()?;
        let version = raw.trim().trim_start_matches('v').to_string();
        if !version.is_empty() {
            return Some(version);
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
    fn test_nvmrc() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".nvmrc"), "20.0.0\n").unwrap();
        let overlays = NodeDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "nodejs@20.0.0");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=node/20.0.0"
        );
    }

    #[test]
    fn test_nvmrc_strips_v_prefix() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".nvmrc"), "v18.12.0\n").unwrap();
        let overlays = NodeDetector.detect(tmp.path());
        assert_eq!(overlays[0].name, "nodejs@18.12.0");
    }

    #[test]
    fn test_node_version_file() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".node-version"), "16.0.0").unwrap();
        let overlays = NodeDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "nodejs@16.0.0");
    }

    #[test]
    fn test_nvmrc_takes_priority_over_node_version() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".nvmrc"), "20").unwrap();
        fs::write(tmp.path().join(".node-version"), "18").unwrap();
        let overlays = NodeDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "nodejs@20");
    }

    #[test]
    fn test_no_node_files() {
        let tmp = TempDir::new().unwrap();
        let overlays = NodeDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
