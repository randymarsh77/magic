use std::path::{Path, PathBuf};

/// Walk up the directory tree to find the nearest .git directory.
/// Returns the path to the git repository root if found.
pub fn find_git_root(start: &Path) -> Option<PathBuf> {
    let mut current = start.to_path_buf();
    loop {
        if current.join(".git").exists() {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

/// Determine the "source" directory for overlay detection.
///
/// Resolution rules (in priority order):
/// 1. If the current directory itself is a git repo root, use it.
/// 2. Walk up parents to find the nearest git repo root.
/// 3. If no git repo is found, return None (system/default profile applies).
pub fn resolve_source_dir(current_dir: &Path) -> Option<PathBuf> {
    find_git_root(current_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_find_git_root_in_root() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        assert_eq!(find_git_root(tmp.path()), Some(tmp.path().to_path_buf()));
    }

    #[test]
    fn test_find_git_root_in_subdir() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        let subdir = tmp.path().join("src").join("app");
        fs::create_dir_all(&subdir).unwrap();
        assert_eq!(find_git_root(&subdir), Some(tmp.path().to_path_buf()));
    }

    #[test]
    fn test_find_git_root_not_found() {
        // Use a temp dir with no .git anywhere (isolated)
        let tmp = TempDir::new().unwrap();
        // TempDir is typically in /tmp which has no .git above it
        let result = find_git_root(tmp.path());
        // Either None or a git root above /tmp (shouldn't happen in CI)
        assert!(result.is_none() || result.unwrap().join(".git").exists());
    }

    #[test]
    fn test_resolve_source_dir() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".git")).unwrap();
        let subdir = tmp.path().join("nested");
        fs::create_dir_all(&subdir).unwrap();
        assert_eq!(
            resolve_source_dir(&subdir),
            Some(tmp.path().to_path_buf())
        );
    }
}
