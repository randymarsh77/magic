use crate::overlay::Overlay;
use std::path::Path;

use super::Detector;

/// Detects .NET projects via `global.json` (version-pinned) or `*.csproj` / `*.fsproj` / `*.sln`.
pub struct DotnetDetector;

impl Detector for DotnetDetector {
    fn name(&self) -> &str {
        "dotnet"
    }

    fn detect(&self, dir: &Path) -> Vec<Overlay> {
        // global.json has an explicit SDK version — highest priority
        if let Some(version) = read_global_json_version(dir) {
            return vec![Overlay::builtin(
                format!("dotnet@{version}"),
                format!("dotnet/{version}"),
            )];
        }

        // Fall back to detecting project files without a pinned version
        if has_dotnet_project_files(dir) {
            return vec![Overlay::builtin("dotnet@latest", "dotnet/latest")];
        }

        vec![]
    }
}

fn read_global_json_version(dir: &Path) -> Option<String> {
    let path = dir.join("global.json");
    if !path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(&path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    value
        .get("sdk")
        .and_then(|s| s.get("version"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn has_dotnet_project_files(dir: &Path) -> bool {
    let extensions = ["csproj", "fsproj", "vbproj", "sln"];
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Some(ext) = entry.path().extension() {
                if extensions.contains(&ext.to_string_lossy().as_ref()) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_global_json_version() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("global.json"),
            r#"{"sdk":{"version":"8.0.100"}}"#,
        )
        .unwrap();
        let overlays = DotnetDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "dotnet@8.0.100");
        assert_eq!(
            overlays[0].flake_ref,
            "github:randymarsh77/magic?dir=dotnet/8.0.100"
        );
    }

    #[test]
    fn test_csproj_without_global_json() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("App.csproj"), "<Project></Project>").unwrap();
        let overlays = DotnetDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "dotnet@latest");
    }

    #[test]
    fn test_sln_file() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("App.sln"), "").unwrap();
        let overlays = DotnetDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
    }

    #[test]
    fn test_global_json_takes_priority() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("global.json"),
            r#"{"sdk":{"version":"7.0.400"}}"#,
        )
        .unwrap();
        fs::write(tmp.path().join("App.csproj"), "").unwrap();
        let overlays = DotnetDetector.detect(tmp.path());
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].name, "dotnet@7.0.400");
    }

    #[test]
    fn test_no_dotnet_files() {
        let tmp = TempDir::new().unwrap();
        let overlays = DotnetDetector.detect(tmp.path());
        assert!(overlays.is_empty());
    }
}
