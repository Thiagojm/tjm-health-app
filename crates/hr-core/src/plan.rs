//! Change plans for the managed files of a record folder (spec §4.6).
//!
//! A plan compares, for every managed file, the base (B, `.health/base/`),
//! the current file (C, on disk), and the newly generated file (N), and says
//! what applying would write. Nothing is written until [`apply`].
//!
//! Three kinds of plan share this: adoption (no base), config changes (add
//! person, profile, git) and method upgrades between app versions
//! ([`crate::upgrade`]).

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::csv::{Read, Reader};
use crate::load::{SCHEMA_VERSION, read_schema_version};
use crate::method::{
    self, Config, Files, MethodManifest, VALIDATOR_NAME, generate, scaffold_person, sha256_hex,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlanKind {
    Adopt,
    Config,
    Upgrade,
}

/// What the plan proposes for one managed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// C = N.
    Unchanged,
    /// C and B are missing: create N.
    Create,
    /// C = B ≠ N: replace with N.
    Replace,
    /// B = N ≠ C: the user edited it and the method did not change.
    KeepUser,
    /// All differ and the line merge is clean: write the merged text.
    Merge,
    /// All differ with conflicts, or an existing file during adoption.
    Conflict,
    /// C is missing but B exists: the user deleted it.
    Restore,
    /// Adoption of a reference CSV: append the ids missing from C.
    AppendRows,
    /// Reference CSV merged by id: rows the user left unchanged take the
    /// new row, new ids are appended, user rows are kept, none removed.
    MergeRows,
    /// C is missing and the user chose to keep it deleted earlier (recorded
    /// in the manifest): not offered again.
    Deleted,
}

/// The user's decision for one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Choice {
    /// Write `proposed`.
    Apply,
    /// Keep C; write N next to it as `<path>.new` (conflicts) or nothing.
    KeepMine,
    /// Write N, replacing C (C is backed up).
    TakeNew,
    /// Leave a deleted file deleted.
    KeepDeleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub path: String,
    pub action: Action,
    pub choice: Choice,
    /// C as text (lossy), when it exists.
    pub current: Option<String>,
    /// What `Choice::Apply` writes.
    pub proposed: String,
    /// N, written by `TakeNew` and as `<path>.new` by `KeepMine`.
    pub new: String,
    /// sha256 of C when the plan was made; `apply` refuses if it changed.
    pub current_sha: Option<String>,
}

impl Item {
    /// Whether applying this item writes anything, with its current choice.
    pub fn writes(&self) -> bool {
        match self.action {
            Action::Unchanged | Action::KeepUser | Action::Deleted => false,
            Action::Restore => self.choice != Choice::KeepDeleted,
            _ => true,
        }
    }

    /// Whether the user must look at this item before applying.
    pub fn needs_review(&self) -> bool {
        matches!(
            self.action,
            Action::Merge | Action::Conflict | Action::Restore
        )
    }

    /// Unified diff from C (or empty) to what the current choice writes.
    pub fn diff(&self) -> String {
        let from = self.current.as_deref().unwrap_or("");
        let to = match self.choice {
            Choice::TakeNew => &self.new,
            Choice::KeepMine | Choice::KeepDeleted => from,
            Choice::Apply => &self.proposed,
        };
        diffy::create_patch(from, to).to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub kind: PlanKind,
    pub config: Config,
    pub items: Vec<Item>,
    /// Data files created only if absent: a new person's skeleton and the
    /// schema 0→1 migration files.
    pub create_if_absent: Vec<String>,
    /// Managed files the user deleted and chose to keep deleted, carried
    /// over from the manifest (those restored by hand drop out).
    pub deleted: Vec<String>,
    #[serde(skip)]
    data: Files,
    /// N: the managed files this plan installs (and writes as the new base).
    #[serde(skip)]
    managed: Files,
}

impl Plan {
    /// True when nothing needs the user's review (spec: auto-apply).
    pub fn is_automatic(&self) -> bool {
        !self.items.iter().any(Item::needs_review)
    }

    /// True when applying would change nothing on disk except `.health/`.
    pub fn is_noop(&self) -> bool {
        self.create_if_absent.is_empty() && !self.items.iter().any(Item::writes)
    }
}

#[derive(Debug)]
pub enum Error {
    Method(method::Error),
    Io(io::Error),
    Config(String),
    /// A file changed on disk after the plan was made.
    Stale(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Method(e) => e.fmt(f),
            Error::Io(e) => e.fmt(f),
            Error::Config(e) => write!(f, ".health/config.toml: {e}"),
            Error::Stale(p) => write!(f, "{p} changed since the preview; review again"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<method::Error> for Error {
    fn from(e: method::Error) -> Self {
        Error::Method(e)
    }
}

fn read_opt(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Reads `.health/config.toml`.
pub fn read_config(root: &Path) -> Result<Config, Error> {
    let s = fs::read_to_string(root.join(".health/config.toml"))?;
    Config::from_toml(&s).map_err(|e| Error::Config(e.message().to_string()))
}

/// Person ids: the folders under `people/`.
pub fn person_dirs(root: &Path) -> io::Result<Vec<String>> {
    let mut ids = vec![];
    match fs::read_dir(root.join("people")) {
        Ok(rd) => {
            for e in rd {
                let e = e?;
                if e.file_type()?.is_dir() {
                    ids.push(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    ids.sort();
    Ok(ids)
}

/// First fields of the data rows of a CSV.
fn csv_ids(b: &[u8]) -> BTreeSet<String> {
    let mut r = Reader::new(b);
    let mut out = BTreeSet::new();
    let mut header = true;
    while let Read::Record { fields, .. } = r.read() {
        if !std::mem::replace(&mut header, false)
            && let Some(id) = fields.first()
        {
            out.insert(id.clone());
        }
    }
    out
}

/// C plus the rows of N whose id is not in C (reference CSVs have no quoted
/// newlines, so N is split by line).
fn append_missing_rows(current: &[u8], new: &[u8]) -> (String, usize) {
    let have = csv_ids(current);
    let mut out = text(current);
    let mut added = 0;
    for line in text(new).lines().skip(1) {
        let id = line.split(',').next().unwrap_or("");
        if !id.is_empty() && !have.contains(id) {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(line);
            out.push('\n');
            added += 1;
        }
    }
    (out, added)
}

fn item(path: &str, action: Action, current: Option<&[u8]>, proposed: String, new: &[u8]) -> Item {
    let choice = match action {
        Action::Conflict => Choice::KeepMine,
        _ => Choice::Apply,
    };
    Item {
        path: path.into(),
        action,
        choice,
        current: current.map(text),
        proposed,
        new: text(new),
        current_sha: current.map(sha256_hex),
    }
}

/// Absent files of the data migrations (`migrates`), plus the
/// skeleton of every configured person whose folder does not exist.
fn data_files(root: &Path, config: &Config) -> Result<Files, Error> {
    let from =
        read_schema_version(&root.to_string_lossy()).map_err(|e| Error::Config(e.to_string()))?;
    let mut out = Files::new();
    for id in config.people.keys() {
        let skel = scaffold_person(config, id)?;
        let exists = root.join("people").join(id).is_dir();
        for (path, bytes) in skel {
            let migration = migrates(from, &path);
            if (!exists || migration) && !root.join(&path).exists() {
                out.insert(path, bytes);
            }
        }
    }
    Ok(out)
}

/// Data migrations, one step per `schema_version` increase (spec §4.6).
/// Each step only creates files that are absent: `from` is the folder's
/// version, and `path` a file of a person's skeleton.
fn migrates(from: u32, path: &str) -> bool {
    const STEPS: &[(u32, &[&str])] = &[
        // 0 → 1: adopted prototype folders get the v1 per-person files.
        (0, &["/problems.csv", "/actions.csv", "/analyses/.gitkeep"]),
        // 1 → 2 creates no file: applying the plan rewrites `schema_version`
        // in `.health/method.toml` (Phase 3 spec §4.1).
        // 2 → 3: the health-questions folder (overview and questions spec §4.2).
        (2, &["/questions/.gitkeep"]),
        // 3 → 4 creates no file: the optional `health-summary.md` is written
        // by the agent (health summary spec §4.1).
    ];
    STEPS
        .iter()
        .filter(|(step_from, _)| *step_from >= from && *step_from < SCHEMA_VERSION)
        .any(|(_, files)| files.iter().any(|s| path.ends_with(s)))
}

fn finish(
    kind: PlanKind,
    config: Config,
    items: Vec<Item>,
    data: Files,
    managed: Files,
    deleted: Vec<String>,
) -> Plan {
    Plan {
        kind,
        config,
        items,
        create_if_absent: data.keys().cloned().collect(),
        deleted,
        data,
        managed,
    }
}

/// The ids and lines of a reference CSV (no quoted newlines there).
fn csv_rows(text: &str) -> (Option<&str>, Vec<(&str, &str)>) {
    let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
    let header = lines.next();
    let rows = lines
        .filter(|l| !l.is_empty())
        .map(|l| (l.split(',').next().unwrap_or(""), l))
        .collect();
    (header, rows)
}

/// Merges a reference CSV by id (spec §4.6): rows of C equal to B take the
/// row of N; user-modified rows and user-added ids are kept; ids new in N
/// are appended; nothing is removed. The header follows N unless the user
/// changed it.
pub fn merge_rows(base: &str, current: &str, new: &str) -> String {
    let (bh, b) = csv_rows(base);
    let (ch, c) = csv_rows(current);
    let (nh, n) = csv_rows(new);
    let find = |rows: &[(&str, &str)], id: &str| -> Option<String> {
        rows.iter().find(|r| r.0 == id).map(|r| r.1.to_string())
    };
    let header = if ch == bh { nh.or(ch) } else { ch };
    let mut out = String::new();
    if let Some(h) = header {
        out.push_str(h);
        out.push('\n');
    }
    for (id, line) in &c {
        let taken = match find(&b, id) {
            Some(bl) if bl == *line => find(&n, id).unwrap_or_else(|| line.to_string()),
            _ => line.to_string(),
        };
        out.push_str(&taken);
        out.push('\n');
    }
    for (id, line) in &n {
        if !c.iter().any(|r| r.0 == *id) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn is_reference_csv(path: &str) -> bool {
    path.starts_with("reference/") && path.ends_with(".csv")
}

/// Plan for adopting a folder that has no `.health/` (spec §4.6 "Adoption").
pub fn plan_adoption(root: &Path, config: &Config) -> Result<Plan, Error> {
    let new = generate(config)?;
    let mut items = vec![];
    for (path, n) in &new {
        let c = read_opt(&root.join(path))?;
        let it = match c.as_deref() {
            None => item(path, Action::Create, None, text(n), n),
            Some(c) if c == n.as_slice() => item(path, Action::Unchanged, Some(c), text(n), n),
            Some(c) if path.starts_with("reference/") && path.ends_with(".csv") => {
                let (merged, added) = append_missing_rows(c, n);
                let action = if added == 0 {
                    Action::Unchanged
                } else {
                    Action::AppendRows
                };
                item(path, action, Some(c), merged, n)
            }
            Some(c) => item(path, Action::Conflict, Some(c), text(n), n),
        };
        items.push(it);
    }
    let data = data_files(root, config)?;
    Ok(finish(
        PlanKind::Adopt,
        config.clone(),
        items,
        data,
        new,
        vec![],
    ))
}

/// Plan for a changed `config.toml` (add person, profile, git) in an
/// installed folder: three-way comparison against `.health/base/`.
pub fn plan_config_change(root: &Path, config: &Config) -> Result<Plan, Error> {
    three_way(root, config, generate(config)?, PlanKind::Config)
}

/// Paths the manifest records as deleted by the user.
pub fn manifest_deleted(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(".health/method.toml"))
        .ok()
        .and_then(|s| toml::from_str::<MethodManifest>(&s).ok())
        .map(|m| m.deleted)
        .unwrap_or_default()
}

/// The §4.6 table: compares base (B), current (C) and new (N) for every
/// managed file of `new`.
pub(crate) fn three_way(
    root: &Path,
    config: &Config,
    new: Files,
    kind: PlanKind,
) -> Result<Plan, Error> {
    let was_deleted = manifest_deleted(root);
    let mut deleted = vec![];
    let mut items = vec![];
    for (path, n) in &new {
        let c = read_opt(&root.join(path))?;
        let b = read_opt(&root.join(".health/base").join(path))?;
        let it = match (c.as_deref(), b.as_deref()) {
            (Some(c), _) if c == n.as_slice() => item(path, Action::Unchanged, Some(c), text(n), n),
            (None, _) if was_deleted.contains(path) => {
                deleted.push(path.clone());
                item(path, Action::Deleted, None, String::new(), n)
            }
            (None, None) => item(path, Action::Create, None, text(n), n),
            (None, Some(_)) => item(path, Action::Restore, None, text(n), n),
            (Some(c), Some(b)) if c == b => item(path, Action::Replace, Some(c), text(n), n),
            (Some(c), Some(b)) if b == n.as_slice() => {
                item(path, Action::KeepUser, Some(c), text(c), n)
            }
            (Some(c), b) if is_reference_csv(path) => {
                let merged = merge_rows(&b.map(text).unwrap_or_default(), &text(c), &text(n));
                if merged.as_bytes() == c {
                    item(path, Action::KeepUser, Some(c), merged, n)
                } else {
                    item(path, Action::MergeRows, Some(c), merged, n)
                }
            }
            (Some(c), Some(b)) => match diffy::merge(&text(b), &text(c), &text(n)) {
                // C already holds N's change (for example, after an apply
                // interrupted before the manifest): nothing to write.
                Ok(merged) if merged.as_bytes() == c => {
                    item(path, Action::KeepUser, Some(c), merged, n)
                }
                Ok(merged) => item(path, Action::Merge, Some(c), merged, n),
                Err(_) => item(path, Action::Conflict, Some(c), text(n), n),
            },
            (Some(c), None) => item(path, Action::Conflict, Some(c), text(n), n),
        };
        items.push(it);
    }
    let data = data_files(root, config)?;
    Ok(finish(kind, config.clone(), items, data, new, deleted))
}

/// What [`apply`] wrote, relative to the root, for the caller's git commit.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Applied {
    /// Files written outside `.health/`.
    pub written: Vec<String>,
    /// `<path>.new` files left for the agent to merge.
    pub new_files: Vec<String>,
    /// Backup folder, relative to the root, when anything was backed up.
    pub backup: Option<String>,
}

/// UTC timestamp `YYYYMMDDTHHMMSSZ` for backup folder names.
pub fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, rem) = (secs / 86400, secs % 86400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}

fn write(root: &Path, rel: &str, bytes: &[u8]) -> io::Result<()> {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("under the root"))?;
    fs::write(path, bytes)
}

/// Applies `plan` (spec §4.6 Apply, steps 1–3): checks that no planned file
/// changed since the preview, backs up every file it replaces, writes the
/// files, the new data files, `.health/base/`, `config.toml`, the validator
/// (when given), and `method.toml` last. Validation and git are the caller's.
pub fn apply(root: &Path, plan: &Plan, validator: Option<&Path>) -> Result<Applied, Error> {
    for it in &plan.items {
        let now = read_opt(&root.join(&it.path))?.map(|b| sha256_hex(&b));
        if now != it.current_sha {
            return Err(Error::Stale(it.path.clone()));
        }
    }
    let stamp = timestamp();
    let backup_rel = format!(".health/backups/{stamp}");
    let mut applied = Applied::default();
    let mut backup = |rel: &str| -> io::Result<()> {
        if let Some(b) = read_opt(&root.join(rel))? {
            write(root, &format!("{backup_rel}/{rel}"), &b)?;
            applied.backup = Some(backup_rel.clone());
        }
        Ok(())
    };
    let mut writes: Vec<(String, Vec<u8>)> = vec![];
    for it in plan.items.iter().filter(|i| i.writes()) {
        match (it.action, it.choice) {
            (_, Choice::KeepDeleted) => {}
            (Action::Conflict | Action::Merge, Choice::KeepMine) => {
                writes.push((format!("{}.new", it.path), it.new.clone().into_bytes()));
            }
            (_, Choice::TakeNew) => {
                backup(&it.path)?;
                writes.push((it.path.clone(), it.new.clone().into_bytes()));
            }
            (_, _) => {
                backup(&it.path)?;
                writes.push((it.path.clone(), it.proposed.clone().into_bytes()));
            }
        }
    }
    for rel in [".health/config.toml", ".health/method.toml"] {
        backup(rel)?;
    }
    for (rel, bytes) in &writes {
        write(root, rel, bytes)?;
        if rel.ends_with(".new") {
            applied.new_files.push(rel.clone());
        } else {
            applied.written.push(rel.clone());
        }
    }
    for (rel, bytes) in &plan.data {
        let path = root.join(rel);
        if !path.exists() {
            write(root, rel, bytes)?;
            applied.written.push(rel.clone());
        }
    }
    let managed = &plan.managed;
    for (rel, bytes) in managed {
        write(root, &format!(".health/base/{rel}"), bytes)?;
    }
    if let Some(bin) = validator {
        install_validator(root, bin)?;
    }
    write(
        root,
        ".health/config.toml",
        plan.config.to_toml().as_bytes(),
    )?;
    write(
        root,
        ".health/method.toml",
        manifest(plan).to_toml().as_bytes(),
    )?;
    applied.written.sort();
    Ok(applied)
}

/// The new `method.toml`: N's hashes plus the deleted files, including the
/// ones the user chose to keep deleted in this plan.
fn manifest(plan: &Plan) -> MethodManifest {
    let mut m = MethodManifest::new(&plan.managed);
    let mut deleted: BTreeSet<String> = plan.deleted.iter().cloned().collect();
    for it in &plan.items {
        if it.action == Action::Restore && it.choice == Choice::KeepDeleted {
            deleted.insert(it.path.clone());
        }
    }
    m.deleted = deleted.into_iter().collect();
    m
}

/// Path of the validator binary inside a record folder.
pub fn validator_path(root: &Path) -> PathBuf {
    root.join(".health/bin").join(VALIDATOR_NAME)
}

/// Copies the validator into `.health/bin/` unless an identical copy is
/// there (it is managed and always replaced). Returns whether it wrote.
pub fn install_validator(root: &Path, bin: &Path) -> io::Result<bool> {
    let dest = validator_path(root);
    let src = fs::read(bin)?;
    if read_opt(&dest)?.as_deref() == Some(src.as_slice()) {
        return Ok(false);
    }
    fs::create_dir_all(dest.parent().expect("under .health"))?;
    fs::copy(bin, &dest)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_rows() {
        let c = b"id,label\na,A\nb,B";
        let n = b"id,label\na,A2\nc,C\nb,B\nd,D\n";
        let (out, added) = append_missing_rows(c, n);
        assert_eq!(out, "id,label\na,A\nb,B\nc,C\nd,D\n");
        assert_eq!(added, 2);
    }

    #[test]
    fn row_merge() {
        let b = "id,label\na,A\nb,B\nc,C\n";
        // User edited b, added u; method changed a and b, added d.
        let c = "id,label\na,A\nb,Mine\nc,C\nu,User\n";
        let n = "id,label\na,A2\nb,B2\nd,D\n";
        // c dropped from N stays (never removed).
        assert_eq!(
            merge_rows(b, c, n),
            "id,label\na,A2\nb,Mine\nc,C\nu,User\nd,D\n"
        );
        // Header change in N is taken when the user kept the header.
        let n2 = "id,label,unit\na,A,x\n";
        assert!(merge_rows(b, b, n2).starts_with("id,label,unit\na,A,x\n"));
        // CRLF in C still matches B rows.
        let crlf = "id,label\r\na,A\r\n";
        assert_eq!(
            merge_rows("id,label\na,A\n", crlf, "id,label\na,A3\n"),
            "id,label\na,A3\n"
        );
    }

    #[test]
    fn migration_steps() {
        assert!(migrates(0, "people/x/problems.csv"));
        assert!(!migrates(1, "people/x/problems.csv"));
        assert!(!migrates(0, "people/x/timeline.md"));
        assert!(migrates(1, "people/x/questions/.gitkeep"));
        assert!(migrates(2, "people/x/questions/.gitkeep"));
        assert!(!migrates(3, "people/x/questions/.gitkeep"));
        assert!(!migrates(3, "people/x/health-summary.md"));
    }

    #[test]
    fn timestamp_shape() {
        let t = timestamp();
        assert_eq!(t.len(), 16);
        assert!(t.starts_with("20") && t.ends_with('Z') && t.as_bytes()[8] == b'T');
    }
}
