//! Whole-folder zip backup of a record (roadmap phase 1 spec §4.3). No Tauri
//! here: the command in `commands.rs` owns the dialog and the app state.

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupStats {
    pub files: u64,
    /// Size of the finished zip.
    pub bytes: u64,
}

/// Rejects a destination inside the record (it would back itself up, and a
/// sync of the record would carry its own backups).
pub fn check_destination(root: &Path, dest: &Path) -> Result<(), AppError> {
    let root = root.canonicalize().map_err(AppError::internal)?;
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| AppError::new("backup.invalid_destination", "destino inválido"))?
        .canonicalize()
        .map_err(AppError::internal)?;
    if parent.starts_with(&root) {
        return Err(AppError::new(
            "backup.inside_record",
            "Escolha um local fora da pasta do registro.",
        ));
    }
    Ok(())
}

fn partial_path(dest: &Path) -> PathBuf {
    let mut name = dest.file_name().unwrap_or_default().to_os_string();
    name.push(".partial");
    dest.with_file_name(name)
}

/// Writes every file and folder under `root` into a zip at `dest`, under one
/// top-level folder named after `root`. Symlinks are skipped. The zip is
/// written to `<dest>.partial` and renamed when complete; on any error the
/// partial file is removed and nothing is left at the destination.
pub fn write_zip(root: &Path, dest: &Path) -> Result<BackupStats, AppError> {
    let partial = partial_path(dest);
    let result = (|| {
        let file = File::create(&partial).map_err(AppError::internal)?;
        let mut zip = ZipWriter::new(BufWriter::new(file));
        let top = root
            .file_name()
            .map_or_else(|| "registro".into(), |n| n.to_string_lossy().into_owned());
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.add_directory(format!("{top}/"), opts)
            .map_err(AppError::internal)?;
        let mut files = 0;
        add_dir(&mut zip, root, &top, opts, &mut files)?;
        let mut w = zip.finish().map_err(AppError::internal)?;
        io::Write::flush(&mut w).map_err(AppError::internal)?;
        w.into_inner()
            .map_err(AppError::internal)?
            .sync_all()
            .map_err(AppError::internal)?;
        fs::rename(&partial, dest).map_err(AppError::internal)?;
        let bytes = fs::metadata(dest).map_err(AppError::internal)?.len();
        Ok(BackupStats { files, bytes })
    })();
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

fn add_dir(
    zip: &mut ZipWriter<BufWriter<File>>,
    dir: &Path,
    prefix: &str,
    opts: SimpleFileOptions,
    files: &mut u64,
) -> Result<(), AppError> {
    let fail = |name: &str, e: &dyn std::fmt::Display| {
        let rel = name.split_once('/').map_or(name, |(_, r)| r);
        format!("não foi possível ler {rel}: {e}")
    };
    let mut entries: Vec<_> = fs::read_dir(dir)
        .and_then(|d| d.collect::<io::Result<Vec<_>>>())
        .map_err(|e| fail(prefix, &e))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        let meta = fs::symlink_metadata(entry.path()).map_err(|e| fail(&name, &e))?;
        let opts = match meta.modified().ok().and_then(zip_time) {
            Some(t) => opts.last_modified_time(t),
            None => opts,
        };
        if meta.is_symlink() {
            continue;
        } else if meta.is_dir() {
            zip.add_directory(format!("{name}/"), opts)
                .map_err(AppError::internal)?;
            add_dir(zip, &entry.path(), &name, opts, files)?;
        } else {
            let mut src = File::open(entry.path()).map_err(|e| fail(&name, &e))?;
            zip.start_file(&name, opts.large_file(meta.len() >= u32::MAX as u64))
                .map_err(AppError::internal)?;
            io::copy(&mut src, zip).map_err(|e| fail(&name, &e))?;
            *files += 1;
        }
    }
    Ok(())
}

/// File time for the zip entry (UTC; zip stores no zone). `None` outside the
/// format's 1980–2107 range.
fn zip_time(t: SystemTime) -> Option<DateTime> {
    let secs = t.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    let year = yoe + era * 400 + i64::from(month <= 2);
    DateTime::from_date_and_time(
        u16::try_from(year).ok()?,
        month,
        day,
        (rem / 3600) as u8,
        (rem % 3600 / 60) as u8,
        (rem % 60) as u8,
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hr-backup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn record(base: &Path) -> PathBuf {
        let root = base.join("meu-registro");
        for d in [
            "people/ana/labs",
            "inbox",
            ".git/objects",
            ".health/backups",
            "vazia",
        ] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        fs::write(root.join("people/ana/labs/2026.csv"), "a,b\n1,2\n").unwrap();
        fs::write(root.join("inbox/laudo.pdf"), [0u8, 1, 2, 255]).unwrap();
        fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(root.join(".health/backups/old.md"), "x").unwrap();
        fs::write(root.join("AGENTS.md"), "# regras").unwrap();
        root
    }

    fn names(zip: &Path) -> Vec<String> {
        let mut a = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
        (0..a.len())
            .map(|i| a.by_index(i).unwrap().name().unwrap().to_string())
            .collect()
    }

    #[test]
    fn zips_the_whole_folder_under_its_name() {
        let base = temp("ok");
        let root = record(&base);
        let out = temp("ok-out").join("copia.zip");
        let stats = write_zip(&root, &out).unwrap();
        assert_eq!(stats.files, 5);
        assert_eq!(stats.bytes, fs::metadata(&out).unwrap().len());
        assert!(!partial_path(&out).exists());
        let n = names(&out);
        for want in [
            "meu-registro/",
            "meu-registro/.git/HEAD",
            "meu-registro/.health/backups/old.md",
            "meu-registro/AGENTS.md",
            "meu-registro/inbox/laudo.pdf",
            "meu-registro/people/ana/labs/2026.csv",
            "meu-registro/vazia/",
        ] {
            assert!(n.iter().any(|x| x == want), "{want} missing from {n:?}");
        }
        assert!(n.iter().all(|x| x.starts_with("meu-registro/")));
        let mut a = zip::ZipArchive::new(File::open(&out).unwrap()).unwrap();
        let mut pdf = vec![];
        a.by_name("meu-registro/inbox/laudo.pdf")
            .unwrap()
            .read_to_end(&mut pdf)
            .unwrap();
        assert_eq!(pdf, [0u8, 1, 2, 255]);
        fs::remove_dir_all(base).unwrap();
        fs::remove_dir_all(out.parent().unwrap()).unwrap();
    }

    #[test]
    fn destination_inside_the_record_is_rejected() {
        let base = temp("inside");
        let root = record(&base);
        assert!(check_destination(&root, &root.join("c.zip")).is_err());
        assert!(check_destination(&root, &root.join("inbox/c.zip")).is_err());
        assert!(check_destination(&root, &base.join("c.zip")).is_ok());
        // A sibling whose name starts with the root's is outside.
        fs::create_dir_all(base.join("meu-registro-copias")).unwrap();
        assert!(check_destination(&root, &base.join("meu-registro-copias/c.zip")).is_ok());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn a_failure_leaves_nothing_behind() {
        let base = temp("fail");
        let root = record(&base);
        // The final rename fails: a folder already holds the zip's name.
        let out = base.join("copia.zip");
        fs::create_dir_all(out.join("x")).unwrap();
        assert!(write_zip(&root, &out).is_err());
        assert!(!partial_path(&out).exists());
        assert!(out.is_dir());
        // The partial file cannot be created.
        let out = base.join("nao-existe/copia.zip");
        assert!(write_zip(&root, &out).is_err());
        assert!(!out.exists() && !partial_path(&out).exists());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_skipped_and_unreadable_files_abort() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let base = temp("unix");
        let root = record(&base);
        symlink("/etc", root.join("fora")).unwrap();
        let out = base.join("copia.zip");
        write_zip(&root, &out).unwrap();
        assert!(names(&out).iter().all(|n| !n.contains("fora")));
        let secret = root.join("people/ana/segredo.md");
        fs::write(&secret, "x").unwrap();
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
        if File::open(&secret).is_err() {
            // Not root: the file is unreadable, so the backup aborts.
            let out = base.join("copia2.zip");
            let err = write_zip(&root, &out).unwrap_err();
            assert!(err.message.contains("people/ana/segredo.md"), "{err}");
            assert!(!out.exists() && !partial_path(&out).exists());
        }
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o644)).unwrap();
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn zip_time_converts_unix_seconds() {
        let t = UNIX_EPOCH + std::time::Duration::from_secs(1_781_308_800 + 3_723);
        let d = zip_time(t).unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2026, 6, 13));
        assert_eq!((d.hour(), d.minute(), d.second()), (1, 2, 2));
        assert!(zip_time(UNIX_EPOCH).is_none());
    }
}
