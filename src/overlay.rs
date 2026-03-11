use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A Nix flake overlay reference.
///
/// Format: `github:randymarsh77/magic?dir=<tool>/<version>`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Overlay {
    /// Human-readable name for display purposes (e.g. "nodejs@20.0.0")
    pub name: String,
    /// Nix flake reference URL (e.g. "github:randymarsh77/magic?dir=node/20")
    pub flake_ref: String,
    /// Whether this overlay is provided by a built-in detector
    pub builtin: bool,
}

impl Overlay {
    pub fn new(name: impl Into<String>, flake_ref: impl Into<String>, builtin: bool) -> Self {
        Self {
            name: name.into(),
            flake_ref: flake_ref.into(),
            builtin,
        }
    }

    /// Create a built-in overlay using the canonical magic flake.
    pub fn builtin(name: impl Into<String>, dir: impl Into<String>) -> Self {
        let dir = dir.into();
        let flake_ref = format!("github:randymarsh77/magic?dir={dir}");
        Self::new(name, flake_ref, true)
    }
}

/// Aggregate a set of overlays, deduplicating by flake_ref.
pub fn merge_overlays(overlays: Vec<Overlay>) -> Vec<Overlay> {
    let mut seen: HashSet<String> = HashSet::new();
    overlays
        .into_iter()
        .filter(|o| seen.insert(o.flake_ref.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overlay_builtin() {
        let o = Overlay::builtin("nodejs@20", "node/20");
        assert_eq!(o.flake_ref, "github:randymarsh77/magic?dir=node/20");
        assert!(o.builtin);
    }

    #[test]
    fn test_merge_deduplicates() {
        let overlays = vec![
            Overlay::builtin("nodejs@20", "node/20"),
            Overlay::builtin("nodejs@20", "node/20"),
            Overlay::builtin("dotnet@8", "dotnet/8.0"),
        ];
        let merged = merge_overlays(overlays);
        assert_eq!(merged.len(), 2);
    }
}
