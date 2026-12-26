//! Whole-folder zip backup of a record (roadmap phase 1 spec §4.3) and its
//! restore into a new folder. No Tauri here: the commands in `commands.rs`
//! own the dialogs and the app state.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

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
        return Err(inside_record());
    }
    Ok(())
}

fn inside_record() -> AppError {
    AppError::new(
        "backup.inside_record",
        "Escolha um local fora da pasta do registro.",
    )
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

const CONFIG: &str = ".health/config.toml";

/// Extracts a backup made by [`write_zip`] into a new folder under `parent`,
/// named as in the zip, and returns it. Never writes to an existing folder:
/// the files go to `<name>.partial`, renamed when complete and removed on
/// any error.
pub fn restore_zip(zip: &Path, parent: &Path) -> Result<PathBuf, AppError> {
    let invalid = || {
        AppError::new(
            "backup.not_a_backup",
            "este arquivo não é uma cópia de segurança de um registro",
        )
    };
    let file = File::open(zip).map_err(AppError::internal)?;
    let mut archive = ZipArchive::new(BufReader::new(file)).map_err(|_| invalid())?;
    let top = top_folder(&mut archive).ok_or_else(invalid)?;

    let parent = parent.canonicalize().map_err(AppError::internal)?;
    if parent.ancestors().any(|a| a.join(CONFIG).is_file()) {
        return Err(inside_record());
    }
    let dest = parent.join(&top);
    if dest.exists() {
        return Err(AppError::new(
            "backup.folder_exists",
            format!("já existe uma pasta \"{top}\" nesse local; escolha outro"),
        )
        .with("name", top));
    }
    let partial = partial_path(&dest);
    // Fails if it exists, so the cleanup only removes what was made here.
    fs::create_dir(&partial).map_err(AppError::internal)?;
    let result = (|| {
        archive.extract(&partial).map_err(AppError::internal)?;
        let root = partial.join(&top);
        // The zip holds no modes; opening the record only recopies the
        // validator when its content differs.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let bin = hr_core::plan::validator_path(&root);
            if bin.is_file() {
                fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))
                    .map_err(AppError::internal)?;
            }
        }
        fs::rename(&root, &dest).map_err(AppError::internal)
    })();
    // After a success only the empty wrapper is left.
    let _ = fs::remove_dir_all(&partial);
    result.map(|()| dest)
}

/// The single top-level folder of a record backup; `None` when the zip is
/// anything else or holds symlinks, which `write_zip` never stores.
fn top_folder(archive: &mut ZipArchive<BufReader<File>>) -> Option<String> {
    let names: Vec<String> = archive
        .file_names()
        .map(|n| n.ok().map(|n| n.into_owned()))
        .collect::<Option<_>>()?;
    let top = names
        .iter()
        .find_map(|n| n.strip_suffix(CONFIG)?.strip_suffix('/'))?
        .to_string();
    let mut parts = Path::new(&top).components();
    if !matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return None;
    }
    let prefix = format!("{top}/");
    let plain = names.iter().all(|n| n.starts_with(&prefix))
        && (0..archive.len()).all(|i| archive.by_index_raw(i).is_ok_and(|f| !f.is_symlink()));
    plain.then_some(top)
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

    /// Every path under `dir` with its content (`None` for folders).
    fn tree(dir: &Path) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
        fn walk(
            root: &Path,
            dir: &Path,
            out: &mut std::collections::BTreeMap<PathBuf, Option<Vec<u8>>>,
        ) {
            for e in fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let rel = p.strip_prefix(root).unwrap().to_path_buf();
                if p.is_dir() {
                    out.insert(rel, None);
                    walk(root, &p, out);
                } else {
                    out.insert(rel, Some(fs::read(&p).unwrap()));
                }
            }
        }
        let mut out = Default::default();
        walk(dir, dir, &mut out);
        out
    }

    #[test]
    fn restore_gives_back_the_same_folder() {
        let base = temp("restore");
        let root = record(&base);
        fs::write(root.join(CONFIG), "x").unwrap();
        fs::write(root.join("people/ana/labs/coração.md"), "ç").unwrap();
        let zip = base.join("copia.zip");
        write_zip(&root, &zip).unwrap();
        let to = base.join("novo local");
        fs::create_dir(&to).unwrap();
        let got = restore_zip(&zip, &to).unwrap();
        assert!(got.ends_with("novo local/meu-registro"));
        assert_eq!(tree(&got), tree(&root));
        assert_eq!(fs::read_dir(&to).unwrap().count(), 1, "partial left");

        // An existing folder is never touched, nor is a record written into.
        let before = tree(&base);
        let e = restore_zip(&zip, &base).unwrap_err();
        assert_eq!(e.code, "backup.folder_exists");
        let e = restore_zip(&zip, &root.join("inbox")).unwrap_err();
        assert_eq!(e.code, "backup.inside_record");
        assert_eq!(tree(&base), before);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn restore_refuses_other_files_and_cleans_up_a_damaged_zip() {
        let base = temp("restore-bad");
        let to = base.join("to");
        fs::create_dir(&to).unwrap();
        let zip = base.join("x.zip");
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let make = |entries: &[&str], link: bool| {
            let mut z = ZipWriter::new(File::create(&zip).unwrap());
            for n in entries {
                z.start_file(*n, opts).unwrap();
                io::Write::write_all(&mut z, b"conteudo").unwrap();
            }
            if link {
                z.add_symlink("r/link", "../..", opts).unwrap();
            }
            z.finish().unwrap();
        };
        let refused = |why: &str| {
            let e = restore_zip(&zip, &to).unwrap_err();
            assert_eq!(e.code, "backup.not_a_backup", "{why}");
            assert_eq!(fs::read_dir(&base).unwrap().count(), 2, "{why}");
            assert_eq!(fs::read_dir(&to).unwrap().count(), 0, "{why}");
        };
        fs::write(&zip, "not a zip").unwrap();
        refused("not a zip");
        make(&["r/notes.md"], false);
        refused("no record inside");
        make(&["r/.health/config.toml", "other/a.md"], false);
        refused("two top folders");
        make(&["../.health/config.toml"], false);
        refused("parent as top folder");
        make(&["a/b/.health/config.toml"], false);
        refused("nested record");
        make(&["r/.health/config.toml"], true);
        refused("symlink");

        // Entries that climb out stay inside or fail; nothing lands outside.
        make(&["r/.health/config.toml", "r/../../evil.md"], false);
        let _ = restore_zip(&zip, &to);
        assert!(!base.join("evil.md").exists() && !to.join("evil.md").exists());
        let _ = fs::remove_dir_all(to.join("r"));

        // A flipped content byte fails the checksum and leaves nothing.
        make(&["r/.health/config.toml", "r/a.md"], false);
        let mut bytes = fs::read(&zip).unwrap();
        let at = bytes.windows(8).position(|w| w == b"conteudo").unwrap();
        bytes[at] ^= 1;
        fs::write(&zip, bytes).unwrap();
        assert!(restore_zip(&zip, &to).is_err());
        assert_eq!(fs::read_dir(&to).unwrap().count(), 0);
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
