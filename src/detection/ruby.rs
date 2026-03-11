use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects Ruby projects via `Gemfile` or `.ruby-version`.
pub struct RubyDetector;

impl Detector for RubyDetector {
    fn name(&self) -> &str {
        "ruby"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        let has_gemfile = dir.join("Gemfile").exists();
        let has_ruby_version = dir.join(".ruby-version").exists();

        if !has_gemfile && !has_ruby_version {
            return vec![];
        }

        if let Some(version) = read_ruby_version(dir) {
            vec![Overlay::builtin(
                format!("ruby@{version}"),
                format!("ruby/{version}"),
            )]
        } else {
            vec![Overlay::builtin("ruby@latest", "ruby/latest")]
        }
    }
}

fn read_ruby_version(dir: &Path) -> Option<String> {
    let path = dir.join(".ruby-version");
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
    fn test_gemfile() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("Gemfile"), "source 'https://rubygems.org'\n").unwrap();
        let overlays = RubyDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "ruby@latest");
    }

    #[test]
    fn test_ruby_version_file() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("Gemfile"), "").unwrap();
        fs::write(tmp.path().join(".ruby-version"), "3.2.0\n").unwrap();
        let overlays = RubyDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "ruby@3.2.0");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=ruby/3.2.0"
        );
    }

    #[test]
    fn test_no_ruby_files() {
        let tmp = TempDir::new().unwrap();
        let overlays = RubyDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
