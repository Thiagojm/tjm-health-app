//! Root-confined paths (spec §4.8): every file the app touches inside a
//! record folder is resolved here, and anything outside the root is refused.

use std::path::{Component, Path, PathBuf};

use crate::error::AppError;

fn outside(rel: &str) -> AppError {
    AppError::new(
        "confine.outside",
        format!("caminho fora da pasta do registro: {rel}"),
    )
    .with("path", rel)
}

fn invalid() -> AppError {
    AppError::new("confine.invalid", "caminho inválido")
}

/// Resolves `rel` (a path relative to `root`) and returns the canonical
/// path, refusing absolute paths, `..`, and symlinks or junctions that lead
/// outside the root. `rel` need not exist; its deepest existing ancestor is
/// checked instead.
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf, AppError> {
    let rel_path = Path::new(rel);
    if rel.is_empty() {
        return Err(AppError::new("confine.empty", "caminho vazio"));
    }
    for c in rel_path.components() {
        match c {
            Component::Normal(_) | Component::CurDir => {}
            _ => return Err(outside(rel)),
        }
    }
    let root = root.canonicalize().map_err(|e| {
        AppError::new(
            "confine.root",
            format!("pasta do registro inacessível: {e}"),
        )
        .with("error", e)
    })?;
    let target = root.join(rel_path);
    // Canonicalize the deepest existing ancestor (it resolves symlinks).
    let mut existing = target.as_path();
    let mut rest = vec![];
    while !existing.exists() {
        rest.push(existing.file_name().ok_or_else(invalid)?.to_owned());
        existing = existing.parent().ok_or_else(invalid)?;
    }
    let mut canon = existing.canonicalize().map_err(|e| {
        AppError::new("confine.inaccessible", format!("caminho inacessível: {e}")).with("error", e)
    })?;
    if !canon.starts_with(&root) {
        return Err(outside(rel));
    }
    for part in rest.into_iter().rev() {
        canon.push(part);
    }
    Ok(canon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hr-confine-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("root/inbox")).unwrap();
        fs::create_dir_all(d.join("outside")).unwrap();
        d
    }

    #[test]
    fn inside_paths_resolve() {
        let d = temp("inside");
        let root = d.join("root");
        let p = resolve(&root, "inbox/new file.pdf").unwrap();
        assert!(p.ends_with("inbox/new file.pdf"));
        assert!(p.starts_with(root.canonicalize().unwrap()));
        assert!(resolve(&root, "./inbox").is_ok());
        assert!(resolve(&root, "a/b/c.txt").is_ok());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn escapes_are_refused() {
        let d = temp("escape");
        let root = d.join("root");
        for bad in ["", "..", "../outside", "inbox/../../outside", "inbox/.."] {
            assert!(resolve(&root, bad).is_err(), "{bad:?}");
        }
        let e = resolve(&root, "../x").unwrap_err();
        assert_eq!(
            (e.code, e.params["path"].as_str()),
            ("confine.outside", "../x")
        );
        let abs = d.join("outside").to_string_lossy().into_owned();
        assert!(resolve(&root, &abs).is_err());
        #[cfg(windows)]
        assert!(resolve(&root, "C:\\Windows").is_err() && resolve(&root, "\\Windows").is_err());
        #[cfg(unix)]
        assert!(resolve(&root, "/etc/passwd").is_err());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn symlink_escape_is_refused() {
        let d = temp("symlink");
        let root = d.join("root");
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(d.join("outside"), root.join("link")).is_ok();
        // Symlinks need Developer Mode or admin on Windows; skip when denied.
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_dir(d.join("outside"), root.join("link")).is_ok();
        if made {
            assert!(resolve(&root, "link").is_err());
            assert!(resolve(&root, "link/file.txt").is_err());
        } else {
            eprintln!("symlink creation not permitted; skipped");
        }
        fs::remove_dir_all(d).unwrap();
    }
}
