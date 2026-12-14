//! Demo record (roadmap phase 2 spec §4.4): a fictitious person installed in
//! a fresh folder under the OS temp dir, opened read-only, deleted on close
//! and, after a crash, on the next start.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use hr_core::method::{self, Config, DEMO_PERSON_ID, Profile};

use crate::error::AppError;

/// Name prefix of every demo folder directly under the temp dir.
pub const PREFIX: &str = "tjm-health-demo-";

/// Installs the demo record in `language` (`pt-BR` or `en`, roadmap phase 4
/// R15) in a new `<temp>/tjm-health-demo-<n>/` folder. A failed install
/// removes the folder.
pub fn create(temp: &Path, validator: Option<&Path>, language: &str) -> Result<PathBuf, AppError> {
    let (language, country) = if language == "en" {
        ("en", "US")
    } else {
        ("pt-BR", "BR")
    };
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = temp.join(format!("{PREFIX}{}-{seed:x}", std::process::id()));
    let config = Config::new(
        DEMO_PERSON_ID,
        method::demo_person_name(language),
        Profile::Lay,
        false,
    )
    .with_locale(language, country);
    let result = method::write_new_record(&dir, &config, validator).and_then(|()| {
        method::write_files_under(&dir, &method::demo_person(&config.record.language)?)
    });
    match result {
        Ok(()) => Ok(dir),
        Err(e) => {
            let _ = fs::remove_dir_all(&dir);
            Err(AppError::new(
                "demo.failed",
                format!("não foi possível abrir a demonstração: {e}"),
            )
            .with("error", e))
        }
    }
}

/// True for a folder named `tjm-health-demo-*` directly under `temp`.
pub fn is_demo_dir(temp: &Path, path: &Path) -> bool {
    path.parent() == Some(temp)
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(PREFIX) && n.len() > PREFIX.len())
}

/// Deletes `path` when it is a demo folder; anything else is left alone.
pub fn remove(temp: &Path, path: &Path) -> std::io::Result<()> {
    if is_demo_dir(temp, path) && path.is_dir() {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

/// Deletes the demo folders left under `temp` (crash recovery). Symlinks
/// are never followed. Returns how many were removed.
pub fn cleanup(temp: &Path) -> usize {
    let Ok(entries) = fs::read_dir(temp) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| is_demo_dir(temp, &e.path()))
        .filter(|e| fs::remove_dir_all(e.path()).is_ok())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let t = std::env::temp_dir().join(format!("hr-demo-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&t);
        fs::create_dir_all(&t).unwrap();
        t
    }

    #[test]
    fn prefix_matching() {
        let t = Path::new("/tmp/x");
        assert!(is_demo_dir(t, &t.join("tjm-health-demo-1-ab")));
        assert!(!is_demo_dir(t, &t.join("tjm-health-demo-")));
        assert!(!is_demo_dir(t, &t.join("tjm-health-demoX")));
        assert!(!is_demo_dir(t, &t.join("other")));
        assert!(!is_demo_dir(t, &t.join("a/tjm-health-demo-1")));
        assert!(!is_demo_dir(t, Path::new("/tmp/y/tjm-health-demo-1")));
    }

    #[test]
    fn cleanup_removes_only_demo_folders() {
        let t = scratch("cleanup");
        fs::create_dir_all(t.join("tjm-health-demo-1/people")).unwrap();
        fs::create_dir_all(t.join("keep/tjm-health-demo-2")).unwrap();
        fs::create_dir_all(t.join("tjm-health-other")).unwrap();
        fs::write(t.join("tjm-health-demo-file"), "x").unwrap();
        assert_eq!(cleanup(&t), 1);
        assert!(!t.join("tjm-health-demo-1").exists());
        assert!(t.join("keep/tjm-health-demo-2").is_dir());
        assert!(t.join("tjm-health-other").is_dir());
        assert!(t.join("tjm-health-demo-file").is_file());
        remove(&t, &t.join("keep")).unwrap();
        assert!(t.join("keep").is_dir());
        fs::remove_dir_all(t).unwrap();
    }

    #[test]
    fn create_and_remove() {
        let t = scratch("create");
        for (language, visit) in [
            ("pt-BR", "visits/2026-03-05_cardiologia.md"),
            ("en", "visits/2026-03-05_cardiology.md"),
            ("xx", "visits/2026-03-05_cardiologia.md"),
        ] {
            let dir = create(&t, None, language).unwrap();
            assert!(is_demo_dir(&t, &dir));
            let r = dir.to_str().unwrap();
            assert_eq!(hr_core::validate(r, "").unwrap(), vec![], "{language}");
            assert!(
                dir.join("people/demo/exams/imaging/2026-02-20_us-abdomen.md")
                    .is_file()
            );
            assert!(dir.join("people/demo").join(visit).is_file(), "{language}");
            remove(&t, &dir).unwrap();
            assert!(!dir.exists());
        }
        fs::remove_dir_all(t).unwrap();
    }
}
