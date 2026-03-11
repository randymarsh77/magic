use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects Python projects via `requirements.txt`, `pyproject.toml`, or `setup.py`.
pub struct PythonDetector;

impl Detector for PythonDetector {
    fn name(&self) -> &str {
        "python"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        let markers = ["requirements.txt", "pyproject.toml", "setup.py", "setup.cfg"];
        let found = markers.iter().any(|m| dir.join(m).exists());
        if found {
            // Try to read python version from .python-version if present
            if let Some(version) = read_python_version(dir) {
                vec![Overlay::builtin(
                    format!("python@{version}"),
                    format!("python/{version}"),
                )]
            } else {
                vec![Overlay::builtin("python@3", "python/3")]
            }
        } else {
            vec![]
        }
    }
}

fn read_python_version(dir: &Path) -> Option<String> {
    let path = dir.join(".python-version");
    if path.exists() {
        let raw = std::fs::read_to_string(&path).ok()?;
        let version = raw.trim().to_string();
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
    fn test_requirements_txt() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("requirements.txt"), "requests==2.28.0\n").unwrap();
        let overlays = PythonDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "python@3");
    }

    #[test]
    fn test_pyproject_toml() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("pyproject.toml"), "[tool.poetry]\n").unwrap();
        let overlays = PythonDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
    }

    #[test]
    fn test_python_version_file() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("requirements.txt"), "").unwrap();
        fs::write(tmp.path().join(".python-version"), "3.11.4\n").unwrap();
        let overlays = PythonDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "python@3.11.4");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=python/3.11.4"
        );
    }

    #[test]
    fn test_no_python_files() {
        let tmp = TempDir::new().unwrap();
        let overlays = PythonDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
