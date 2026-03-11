use crate::config::Config;
use crate::overlay::Overlay;

/// Trust status of an overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustStatus {
    /// Trusted and active.
    Trusted,
    /// Explicitly denied by the user.
    Denied,
}

/// Determine trust status for an overlay given the user config.
///
/// Rules:
/// 1. If the flake_ref appears in `untrusted_overlays`, it is `Denied`.
/// 2. If the overlay is built-in (`overlay.builtin == true`), it is `Trusted` by default.
/// 3. If the flake_ref appears in `trusted_overlays`, it is `Trusted`.
/// 4. Otherwise, it is `Denied` (unknown/external overlays require explicit allow).
pub fn trust_status(overlay: &Overlay, config: &Config) -> TrustStatus {
    if config.untrusted_overlays.contains(&overlay.flake_ref) {
        return TrustStatus::Denied;
    }
    if overlay.builtin {
        return TrustStatus::Trusted;
    }
    if config.trusted_overlays.contains(&overlay.flake_ref) {
        return TrustStatus::Trusted;
    }
    TrustStatus::Denied
}

/// Filter a list of overlays to only the trusted ones.
pub fn filter_trusted(overlays: Vec<Overlay>, config: &Config) -> Vec<Overlay> {
    overlays
        .into_iter()
        .filter(|o| trust_status(o, config) == TrustStatus::Trusted)
        .collect()
}

/// Add a flake_ref to the trusted list in `config` (idempotent).
pub fn allow_overlay(flake_ref: &str, config: &mut Config) {
    if !config.trusted_overlays.contains(&flake_ref.to_string()) {
        config.trusted_overlays.push(flake_ref.to_string());
    }
    // Remove from untrusted if present
    config
        .untrusted_overlays
        .retain(|r| r != flake_ref);
}

/// Add a flake_ref to the untrusted list in `config` (idempotent).
pub fn deny_overlay(flake_ref: &str, config: &mut Config) {
    if !config.untrusted_overlays.contains(&flake_ref.to_string()) {
        config.untrusted_overlays.push(flake_ref.to_string());
    }
    // Remove from trusted if present
    config
        .trusted_overlays
        .retain(|r| r != flake_ref);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_overlay(flake_ref: &str, builtin: bool) -> Overlay {
        Overlay::new("test", flake_ref, builtin)
    }

    #[test]
    fn test_builtin_is_trusted_by_default() {
        let config = Config::default();
        let o = make_overlay("github:randymarsh77/magic?dir=rust/stable", true);
        assert_eq!(trust_status(&o, &config), TrustStatus::Trusted);
    }

    #[test]
    fn test_external_is_denied_by_default() {
        let config = Config::default();
        let o = make_overlay("github:user/custom?dir=mytool/1.0", false);
        assert_eq!(trust_status(&o, &config), TrustStatus::Denied);
    }

    #[test]
    fn test_explicit_trust_for_external() {
        let mut config = Config::default();
        config
            .trusted_overlays
            .push("github:user/custom?dir=mytool/1.0".to_string());
        let o = make_overlay("github:user/custom?dir=mytool/1.0", false);
        assert_eq!(trust_status(&o, &config), TrustStatus::Trusted);
    }

    #[test]
    fn test_deny_overrides_builtin() {
        let mut config = Config::default();
        config
            .untrusted_overlays
            .push("github:randymarsh77/magic?dir=rust/stable".to_string());
        let o = make_overlay("github:randymarsh77/magic?dir=rust/stable", true);
        assert_eq!(trust_status(&o, &config), TrustStatus::Denied);
    }

    #[test]
    fn test_filter_trusted() {
        let mut config = Config::default();
        config
            .untrusted_overlays
            .push("github:randymarsh77/magic?dir=rust/stable".to_string());

        let overlays = vec![
            make_overlay("github:randymarsh77/magic?dir=node/20", true),
            make_overlay("github:randymarsh77/magic?dir=rust/stable", true),
        ];
        let trusted = filter_trusted(overlays, &config);
        assert_eq!(trusted.len(), 1);
        assert!(trusted[0].flake_ref.contains("node/20"));
    }

    #[test]
    fn test_allow_overlay() {
        let mut config = Config::default();
        allow_overlay("github:user/repo?dir=x/1", &mut config);
        assert!(config
            .trusted_overlays
            .contains(&"github:user/repo?dir=x/1".to_string()));
    }

    #[test]
    fn test_allow_removes_from_untrusted() {
        let mut config = Config::default();
        config
            .untrusted_overlays
            .push("github:user/repo?dir=x/1".to_string());
        allow_overlay("github:user/repo?dir=x/1", &mut config);
        assert!(!config
            .untrusted_overlays
            .contains(&"github:user/repo?dir=x/1".to_string()));
    }

    #[test]
    fn test_deny_overlay() {
        let mut config = Config::default();
        deny_overlay("github:randymarsh77/magic?dir=go/1.21", &mut config);
        assert!(config
            .untrusted_overlays
            .contains(&"github:randymarsh77/magic?dir=go/1.21".to_string()));
    }

    #[test]
    fn test_deny_removes_from_trusted() {
        let mut config = Config::default();
        config
            .trusted_overlays
            .push("github:user/repo?dir=x/1".to_string());
        deny_overlay("github:user/repo?dir=x/1", &mut config);
        assert!(!config
            .trusted_overlays
            .contains(&"github:user/repo?dir=x/1".to_string()));
    }

    #[test]
    fn test_allow_is_idempotent() {
        let mut config = Config::default();
        allow_overlay("github:user/repo?dir=x/1", &mut config);
        allow_overlay("github:user/repo?dir=x/1", &mut config);
        assert_eq!(config.trusted_overlays.len(), 1);
    }
}
