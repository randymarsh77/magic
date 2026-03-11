use crate::config::Config;
use crate::detection::detect_overlays;
use crate::git::resolve_source_dir;
use crate::magic_file::MagicFile;
use crate::overlay::Overlay;
use crate::trust::filter_trusted;
use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::Command;

/// The result of resolving overlays for a directory.
#[derive(Debug)]
pub struct EnvResolution {
    /// The git repository root used as the detection source.
    pub source_dir: Option<std::path::PathBuf>,
    /// All detected overlays before trust filtering.
    pub all_overlays: Vec<Overlay>,
    /// Overlays that are trusted (subset of all_overlays).
    pub trusted_overlays: Vec<Overlay>,
}

/// Resolve the overlays that should be applied for `current_dir`.
pub fn resolve_env(current_dir: &Path, config: &Config) -> Result<EnvResolution> {
    // Find the git repository root
    let source_dir = resolve_source_dir(current_dir);

    let detect_dir = source_dir.as_deref().unwrap_or(current_dir);

    // Load the .magic file from the detection directory
    let magic_file = MagicFile::load(detect_dir)?;

    // Collect overlays from auto-detection (unless disabled)
    let mut all_overlays = if magic_file.disable_auto_detect {
        Vec::new()
    } else {
        detect_overlays(detect_dir)
    };

    // Add overlays from the .magic file (append, then deduplicate)
    all_overlays.extend(magic_file.overlays);
    let all_overlays = crate::overlay::merge_overlays(all_overlays);

    // Apply trust filtering
    let trusted_overlays = filter_trusted(all_overlays.clone(), config);

    Ok(EnvResolution {
        source_dir,
        all_overlays,
        trusted_overlays,
    })
}

/// Generate shell export statements that activate the trusted overlays.
///
/// This calls `nix print-dev-env <flake_ref>` for each trusted overlay and
/// aggregates the resulting environment variable declarations.
///
/// If Nix is not installed, each overlay's activation command is printed as a
/// comment so the user knows what would be activated.
pub fn export_env(resolution: &EnvResolution, shell: &str) -> Result<String> {
    if resolution.trusted_overlays.is_empty() {
        return Ok(String::new());
    }

    let mut output = String::new();

    for overlay in &resolution.trusted_overlays {
        match invoke_nix_print_dev_env(&overlay.flake_ref, shell) {
            Ok(env_script) => {
                output.push_str(&env_script);
                output.push('\n');
            }
            Err(e) => {
                // Emit a comment instead of aborting — Nix may not be installed
                output.push_str(&format!(
                    "# magic: could not activate overlay '{}' ({}): {}\n",
                    overlay.name, overlay.flake_ref, e
                ));
            }
        }
    }

    Ok(output)
}

fn invoke_nix_print_dev_env(flake_ref: &str, _shell: &str) -> Result<String> {
    let output = Command::new("nix")
        .args(["print-dev-env", flake_ref])
        .output()
        .context("Failed to invoke `nix`. Is Nix installed?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "`nix print-dev-env {}` failed: {}",
            flake_ref,
            stderr.trim()
        );
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_config() -> Config {
        Config::default()
    }

    #[test]
    fn test_resolve_env_empty_dir() {
        let tmp = TempDir::new().unwrap();
        let config = make_config();
        let res = resolve_env(tmp.path(), &config).unwrap();
        assert!(res.all_overlays.is_empty());
        assert!(res.trusted_overlays.is_empty());
    }

    #[test]
    fn test_resolve_env_uses_git_root() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        // Put .nvmrc in git root
        fs::write(tmp.path().join(".nvmrc"), "20\n").unwrap();
        // Run detect from a subdir
        let subdir = tmp.path().join("src");
        fs::create_dir_all(&subdir).unwrap();
        let config = make_config();
        let res = resolve_env(&subdir, &config).unwrap();
        // Detection should find .nvmrc in the git root
        assert_eq!(res.all_overlays.len(), 1);
        assert!(res.all_overlays[0].name.contains("nodejs"));
    }

    #[test]
    fn test_resolve_env_magic_file_overlays() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        let magic_content = r#"{
            "overlays": [
                {
                    "name": "custom@1.0",
                    "flake_ref": "github:user/repo?dir=custom/1.0",
                    "builtin": false
                }
            ]
        }"#;
        fs::write(tmp.path().join(".magic"), magic_content).unwrap();
        let mut config = make_config();
        // Trust the custom overlay
        config
            .trusted_overlays
            .push("github:user/repo?dir=custom/1.0".to_string());
        let res = resolve_env(tmp.path(), &config).unwrap();
        assert_eq!(res.trusted_overlays.len(), 1);
        assert_eq!(res.trusted_overlays[0].name, "custom@1.0");
    }

    #[test]
    fn test_resolve_env_disable_auto_detect() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        fs::write(tmp.path().join(".nvmrc"), "20\n").unwrap();
        fs::write(tmp.path().join(".magic"), r#"{"disable_auto_detect": true}"#).unwrap();
        let config = make_config();
        let res = resolve_env(tmp.path(), &config).unwrap();
        // Auto-detect is disabled, so .nvmrc should not produce an overlay
        assert!(res.all_overlays.is_empty());
    }

    #[test]
    fn test_export_env_empty_resolution() {
        let tmp = TempDir::new().unwrap();
        let config = make_config();
        let res = resolve_env(tmp.path(), &config).unwrap();
        let output = export_env(&res, "bash").unwrap();
        assert!(output.is_empty());
    }
}
