//! Record-folder operations behind the Tauri commands, free of Tauri types
//! so they can be tested directly: inspect, install, adopt and config plans,
//! inbox copy, git, and the read-only guard.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use hr_core::Violation;
use hr_core::method::{self, Config, Prompt, VALIDATOR_NAME};
use hr_core::plan::{self, Applied, Choice, Plan};
use hr_core::upgrade;
use serde::{Deserialize, Serialize};

use crate::appstate::OnboardingState;
use crate::confine;
use crate::error::{AppError, Msg};

// ---------------------------------------------------------------- inspect

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FolderKind {
    /// Does not exist yet: can be created.
    Missing,
    Empty,
    /// An installed record.
    Record {
        schema_version: u32,
        read_only: bool,
    },
    /// A prototype-format folder (has `people/`, no `.health/`): adoptable.
    Adoptable {
        people: Vec<String>,
        git_repo: bool,
    },
    /// Not empty and not a record.
    Other,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderInfo {
    pub path: String,
    #[serde(flatten)]
    pub kind: FolderKind,
    /// Inside OneDrive, Dropbox, Google Drive, or iCloud (spec §4.9).
    pub sync_warning: bool,
}

pub fn is_sync_folder(path: &Path) -> bool {
    path.components().any(|c| {
        let s = c.as_os_str().to_string_lossy().to_lowercase();
        s.starts_with("onedrive")
            || s.starts_with("dropbox")
            || s == "google drive"
            || s == "googledrive"
            || s == "my drive"
            || s == "meu drive"
            || s.starts_with("icloud")
            || s == "mobile documents"
    })
}

pub fn inspect(path: &Path) -> io::Result<FolderInfo> {
    let kind = if !path.exists() {
        FolderKind::Missing
    } else if !path.is_dir() {
        FolderKind::Other
    } else if path.join(".health/config.toml").is_file() {
        match hr_core::load::read_schema_version(&path.to_string_lossy()) {
            Ok(v) => FolderKind::Record {
                schema_version: v,
                read_only: false,
            },
            Err(hr_core::Error::SchemaTooNew { found, .. }) => FolderKind::Record {
                schema_version: found,
                read_only: true,
            },
            Err(e) => return Err(io::Error::other(e.to_string())),
        }
    } else if path.join("people").is_dir() {
        FolderKind::Adoptable {
            people: plan::person_dirs(path)?,
            git_repo: path.join(".git").exists(),
        }
    } else if fs::read_dir(path)?.next().is_none() {
        FolderKind::Empty
    } else {
        FolderKind::Other
    };
    Ok(FolderInfo {
        path: path.to_string_lossy().into_owned(),
        kind,
        sync_warning: is_sync_folder(path),
    })
}

/// Refuses writes to a folder written by a newer app (R10).
pub fn ensure_writable(root: &Path) -> Result<(), AppError> {
    match hr_core::load::read_schema_version(&root.to_string_lossy()) {
        Ok(_) => Ok(()),
        Err(e) => {
            Err(AppError::new("record.read_only", format!("somente leitura: {e}")).with("error", e))
        }
    }
}

// -------------------------------------------------------------------- git

fn command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

fn git<I, S>(root: &Path, args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let out = command("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git indisponível: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn git_available() -> bool {
    command("git")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Whether git has a user name and e-mail for commits made in `dir`.
pub fn git_has_identity(dir: &Path) -> bool {
    let dir = if dir.is_dir() {
        dir.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    ["user.name", "user.email"]
        .iter()
        .all(|k| git(&dir, ["config", "--get", k]).is_ok_and(|v| !v.is_empty()))
}

/// Name and e-mail asked by the wizard when git has no identity.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Identity {
    pub name: String,
    pub email: String,
}

fn set_identity_if_missing(root: &Path, identity: Option<&Identity>) -> Result<(), String> {
    if git_has_identity(root) {
        return Ok(());
    }
    let Some(id) = identity else {
        return Err("git não tem nome e e-mail configurados".into());
    };
    git(root, ["config", "user.name", id.name.as_str()])?;
    git(root, ["config", "user.email", id.email.as_str()])?;
    Ok(())
}

/// `git init` (when needed) and a commit of everything not ignored.
fn git_init_commit(root: &Path, message: &str, identity: Option<&Identity>) -> Result<(), String> {
    if !root.join(".git").exists() {
        git(root, ["init", "-q"])?;
    }
    set_identity_if_missing(root, identity)?;
    git(root, ["add", "-A"])?;
    git(root, ["commit", "-q", "-m", message])?;
    Ok(())
}

/// Commits only `paths` (spec §4.6: app commits are limited to the files the
/// app itself changed).
fn git_commit_paths(
    root: &Path,
    message: &str,
    paths: &[String],
    identity: Option<&Identity>,
) -> Result<(), String> {
    set_identity_if_missing(root, identity)?;
    let mut add = vec!["add", "--"];
    add.extend(paths.iter().map(String::as_str));
    git(root, &add)?;
    let mut commit = vec!["commit", "-q", "-m", message, "--"];
    commit.extend(paths.iter().map(String::as_str));
    git(root, &commit)?;
    Ok(())
}

// ----------------------------------------------------------------- report

#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    /// Completed steps, in order.
    pub steps: Vec<Msg>,
    /// Validation result as `path:line: message`.
    pub violations: Vec<String>,
    /// Problems that did not stop the operation.
    pub warnings: Vec<Msg>,
    pub new_files: Vec<String>,
    pub backup: Option<String>,
}

fn violations(root: &Path) -> Result<Vec<String>, String> {
    hr_core::validate(&root.to_string_lossy(), "")
        .map(|vs| vs.iter().map(Violation::to_string).collect())
        .map_err(|e| e.to_string())
}

fn validation_step(root: &Path, report: &mut Report) {
    match violations(root) {
        Ok(vs) => {
            report.steps.push(
                Msg::new(
                    "validation.count",
                    format!("validação: {} violação(ões)", vs.len()),
                )
                .with("count", vs.len()),
            );
            report.violations = vs;
        }
        Err(e) => report.warnings.push(
            Msg::new("validation.failed", format!("a validação não rodou: {e}")).with("error", e),
        ),
    }
}

// ---------------------------------------------------------------- install

/// Install sequence of spec §4.5. On failure the error lists the steps
/// already done; nothing is deleted.
pub fn install(
    root: &Path,
    config: &Config,
    validator: Option<&Path>,
    identity: Option<&Identity>,
) -> Result<Report, AppError> {
    let mut report = Report::default();
    method::write_new_record(root, config, validator).map_err(|e| {
        AppError::new(
            "record.create_failed",
            format!("não foi possível criar o registro: {e}. Nada foi apagado; confira a pasta."),
        )
        .with("error", e)
    })?;
    report.steps.push(Msg::new(
        "install.files",
        "arquivos do método e da primeira pessoa escritos",
    ));
    report.steps.push(Msg::new(
        "install.health",
        ".health/ escrito (base, config.toml, method.toml)",
    ));
    match validator {
        Some(_) => report.steps.push(Msg::new(
            "install.validator",
            "validador copiado para .health/bin/",
        )),
        None => report.warnings.push(Msg::new(
            "install.no_validator",
            "validador não encontrado junto do app; não foi copiado",
        )),
    }
    validation_step(root, &mut report);
    if config.record.git {
        match git_init_commit(root, "chore: initialize health record", identity) {
            Ok(()) => report.steps.push(Msg::new(
                "git.init",
                "git: repositório criado com o commit inicial",
            )),
            Err(e) => report.warnings.push(
                Msg::new(
                    "git.init_failed",
                    format!("git: commit inicial não criado: {e}"),
                )
                .with("error", e),
            ),
        }
    }
    Ok(report)
}

// ------------------------------------------------------------------ plans

/// One plan item as the preview shows it.
#[derive(Debug, Clone, Serialize)]
pub struct ItemView {
    pub path: String,
    pub action: plan::Action,
    pub choice: Choice,
    pub needs_review: bool,
    pub writes: bool,
    /// Unified diff of what `Apply` writes.
    pub diff_apply: String,
    /// Unified diff of taking the new file.
    pub diff_new: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanView {
    pub kind: plan::PlanKind,
    pub items: Vec<ItemView>,
    pub create_if_absent: Vec<String>,
    pub automatic: bool,
    pub noop: bool,
}

pub fn view(p: &Plan) -> PlanView {
    let items = p
        .items
        .iter()
        .map(|it| {
            let from = it.current.as_deref().unwrap_or("");
            ItemView {
                path: it.path.clone(),
                action: it.action,
                choice: it.choice,
                needs_review: it.needs_review(),
                writes: it.writes(),
                diff_apply: diffy::create_patch(from, &it.proposed).to_string(),
                diff_new: diffy::create_patch(from, &it.new).to_string(),
            }
        })
        .collect();
    PlanView {
        kind: p.kind,
        items,
        create_if_absent: p.create_if_absent.clone(),
        automatic: p.is_automatic(),
        noop: p.is_noop(),
    }
}

/// Sets the user's choices (path → choice) on a plan.
pub fn set_choices(p: &mut Plan, choices: &std::collections::HashMap<String, Choice>) {
    for it in &mut p.items {
        if let Some(c) = choices.get(&it.path) {
            it.choice = *c;
        }
    }
}

/// Paths to commit after an apply: the files written plus `.health/`
/// metadata (never the ignored binaries or backups, nor `.new` files).
fn commit_paths(applied: &Applied) -> Vec<String> {
    let mut paths = applied.written.clone();
    paths.extend(
        [".health/base", ".health/config.toml", ".health/method.toml"]
            .iter()
            .map(|s| s.to_string()),
    );
    paths
}

/// Applies a plan, then validates and (when git is on) commits.
pub fn apply_plan(
    root: &Path,
    p: &Plan,
    validator: Option<&Path>,
    identity: Option<&Identity>,
) -> Result<Report, AppError> {
    ensure_writable(root)?;
    let was_repo = root.join(".git").exists();
    let old_version = method_version(root).unwrap_or_else(|| "?".into());
    let applied = plan::apply(root, p, validator)?;
    let mut report = Report {
        new_files: applied.new_files.clone(),
        backup: applied.backup.clone(),
        ..Report::default()
    };
    let written = applied.written.len();
    report.steps.push(
        Msg::new("apply.written", format!("{written} arquivo(s) escrito(s)"))
            .with("count", written),
    );
    if let Some(b) = &applied.backup {
        report
            .steps
            .push(Msg::new("apply.backup", format!("cópia de segurança em {b}")).with("path", b));
    }
    validation_step(root, &mut report);
    if p.config.record.git {
        if !git_available() {
            report.warnings.push(Msg::new(
                "git.missing",
                "git não encontrado: peça ao agente para fazer o commit",
            ));
        } else {
            let result = match (p.kind, was_repo) {
                (plan::PlanKind::Adopt, false) => {
                    git_init_commit(root, "chore: adopt health record", identity)
                }
                (plan::PlanKind::Adopt, true) => git_commit_paths(
                    root,
                    "chore: adopt health record method",
                    &commit_paths(&applied),
                    identity,
                ),
                (plan::PlanKind::Config, _) => git_commit_paths(
                    root,
                    "chore: update health record settings",
                    &commit_paths(&applied),
                    identity,
                ),
                (plan::PlanKind::Upgrade, _) => git_commit_paths(
                    root,
                    &format!("chore: method {old_version} -> {}", method::METHOD_VERSION),
                    &commit_paths(&applied),
                    identity,
                ),
            };
            match result {
                Ok(()) => report
                    .steps
                    .push(Msg::new("git.commit", "git: commit criado")),
                Err(e) => report.warnings.push(
                    Msg::new("git.commit_failed", format!("git: commit não criado: {e}"))
                        .with("error", e),
                ),
            }
        }
    }
    Ok(report)
}

/// Upgrade plan to this build's method (spec §4.6).
pub fn plan_upgrade(root: &Path) -> Result<Plan, AppError> {
    ensure_writable(root)?;
    Ok(upgrade::plan_upgrade(root)?)
}

/// Plan for adding a person (skeleton plus regenerated rules).
pub fn plan_add_person(root: &Path, id: &str, name: &str) -> Result<Plan, AppError> {
    ensure_writable(root)?;
    if !method::is_person_id(id) {
        return Err(AppError::new(
            "person.invalid_id",
            format!("id inválido \"{id}\": use letras minúsculas, números e hífen"),
        )
        .with("id", id));
    }
    if name.trim().is_empty() {
        return Err(name_required());
    }
    let mut config = plan::read_config(root)?;
    if config.people.contains_key(id) || root.join("people").join(id).exists() {
        return Err(AppError::new(
            "person.exists",
            format!("já existe uma pessoa com o id \"{id}\""),
        )
        .with("id", id));
    }
    config.people.insert(
        id.into(),
        method::PersonSettings {
            name: name.trim().into(),
        },
    );
    Ok(plan::plan_config_change(root, &config)?)
}

/// The "informe o nome" error.
pub fn name_required() -> AppError {
    AppError::new("person.name_required", "informe o nome")
}

/// Countries a record can name (roadmap phase 4 decision 3).
pub const COUNTRIES: [&str; 5] = ["BR", "US", "GB", "PT", "other"];

/// Refuses a record language without a method locale or an unknown country.
pub fn check_locale(language: &str, country: &str) -> Result<(), AppError> {
    if !method::LANGUAGES.contains(&language) {
        return Err(AppError::new(
            "app.bad_language",
            format!("idioma não suportado: {language}"),
        )
        .with("language", language));
    }
    if !COUNTRIES.contains(&country) {
        return Err(AppError::new(
            "record.bad_country",
            format!("país não suportado: {country}"),
        )
        .with("country", country));
    }
    Ok(())
}

/// Plan for new settings (profile, git, record language and country). A
/// language change regenerates the managed files only; the people's files
/// keep their language (roadmap phase 4 R17).
pub fn plan_settings(
    root: &Path,
    profile: method::Profile,
    git: bool,
    language: &str,
    country: &str,
) -> Result<Plan, AppError> {
    ensure_writable(root)?;
    check_locale(language, country)?;
    let mut config = plan::read_config(root)?.with_locale(language, country);
    config.record.profile = profile;
    config.record.git = git;
    Ok(plan::plan_config_change(root, &config)?)
}

// ------------------------------------------------------------------ inbox

#[derive(Debug, Clone, Serialize)]
pub struct CopyResult {
    pub source: String,
    /// Name in `inbox/` on success.
    pub name: Option<String>,
    pub error: Option<AppError>,
}

/// `name`, `name (2)`, `name (3)`… keeping the extension.
fn candidate(name: &str, n: usize) -> String {
    if n == 1 {
        return name.into();
    }
    match name.rfind('.') {
        Some(i) if i > 0 => format!("{} ({n}){}", &name[..i], &name[i..]),
        _ => format!("{name} ({n})"),
    }
}

fn copy_one(root: &Path, source: &Path) -> Result<String, AppError> {
    let meta = fs::metadata(source)?;
    if !meta.is_file() {
        return Err(AppError::new(
            "inbox.not_file",
            "só arquivos podem ser copiados (pastas não)",
        ));
    }
    let name = source
        .file_name()
        .ok_or_else(|| AppError::new("inbox.bad_name", "nome de arquivo inválido"))?
        .to_string_lossy()
        .into_owned();
    let mut src = fs::File::open(source)?;
    for n in 1..10_000 {
        let rel = format!("inbox/{}", candidate(&name, n));
        let dest = confine::resolve(root, &rel)?;
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dest)
        {
            Ok(mut out) => {
                if let Err(e) = io::copy(&mut src, &mut out) {
                    drop(out);
                    let _ = fs::remove_file(&dest);
                    return Err(e.into());
                }
                return Ok(candidate(&name, n));
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(AppError::new("inbox.too_many", "nomes demais em uso"))
}

/// Copies files into `inbox/` (R13): sources are only read; a name in use
/// gets a ` (2)` suffix; each file reports its own result.
pub fn copy_to_inbox(root: &Path, sources: &[PathBuf]) -> Result<Vec<CopyResult>, AppError> {
    ensure_writable(root)?;
    let inbox = confine::resolve(root, "inbox")?;
    fs::create_dir_all(&inbox)?;
    Ok(sources
        .iter()
        .map(|s| {
            let r = copy_one(root, s);
            CopyResult {
                source: s.to_string_lossy().into_owned(),
                name: r.as_ref().ok().cloned(),
                error: r.err(),
            }
        })
        .collect())
}

// ----------------------------------------------------------------- record

#[derive(Debug, Clone, Serialize)]
pub struct PersonView {
    pub id: String,
    pub name: String,
}

/// What the shell shows for an open record.
#[derive(Debug, Clone, Serialize)]
pub struct RecordInfo {
    pub root: String,
    pub read_only: bool,
    /// Error text when the folder cannot be fully read (read-only banner).
    pub read_only_reason: Option<String>,
    pub schema_version: u32,
    pub method_version: Option<String>,
    pub config: Option<Config>,
    pub people: Vec<PersonView>,
    /// Names of the files waiting in `inbox/`; `inbox_count` is their number.
    pub inbox_files: Vec<String>,
    pub inbox_count: usize,
    pub violations: Vec<String>,
    pub git_available: bool,
    /// Method version check of an installed, writable folder.
    pub upgrade: Option<upgrade::Status>,
    /// Unix time of this record's last backup (filled from the app state).
    pub last_backup: Option<u64>,
    /// Onboarding choices by person id (filled from the app state).
    pub onboarding: BTreeMap<String, OnboardingState>,
    /// The fictitious demo record (roadmap phase 2 spec §4.4).
    pub demo: bool,
}

#[derive(Deserialize)]
struct Versions {
    method_version: Option<String>,
}

fn method_version(root: &Path) -> Option<String> {
    fs::read_to_string(root.join(".health/method.toml"))
        .ok()
        .and_then(|s| toml::from_str::<Versions>(&s).ok())
        .and_then(|v| v.method_version)
}

pub fn record_info(root: &Path) -> Result<RecordInfo, AppError> {
    let r = root.to_string_lossy();
    let method_version = method_version(root);
    let config = plan::read_config(root).ok();
    let mut people: Vec<PersonView> = plan::person_dirs(root)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|id| PersonView {
            name: config
                .as_ref()
                .and_then(|c| c.people.get(&id))
                .map_or_else(|| id.clone(), |p| p.name.clone()),
            id,
        })
        .collect();
    people.sort_by(|a, b| a.name.cmp(&b.name));
    let info =
        |read_only, reason, schema_version, inbox_files: Vec<String>, violations| RecordInfo {
            root: r.to_string(),
            read_only,
            read_only_reason: reason,
            schema_version,
            method_version: method_version.clone(),
            config: config.clone(),
            people: people.clone(),
            inbox_count: inbox_files.len(),
            inbox_files,
            violations,
            git_available: git_available(),
            upgrade: None,
            last_backup: None,
            onboarding: BTreeMap::new(),
            demo: false,
        };
    match hr_core::load(&r, None) {
        Ok(rec) => {
            let mut i = info(
                false,
                None,
                rec.schema_version,
                rec.inbox_files,
                rec.violations.iter().map(Violation::to_string).collect(),
            );
            if config.is_some() {
                // A broken method.toml only hides the banner; loading worked.
                i.upgrade = upgrade::status(root).ok();
            }
            Ok(i)
        }
        Err(e @ hr_core::Error::SchemaTooNew { found, .. }) => {
            Ok(info(true, Some(e.to_string()), found, vec![], vec![]))
        }
        Err(e) => Err(e.into()),
    }
}

/// On open: copy the validator for this OS when it is missing or outdated
/// (it is managed and always replaced, spec §6). Returns whether it wrote.
pub fn refresh_validator(root: &Path, bundled: Option<&Path>) -> Result<bool, AppError> {
    let Some(bin) = bundled else { return Ok(false) };
    ensure_writable(root)?;
    Ok(plan::install_validator(root, bin)?)
}

/// Name of the validator sidecar installed next to the app executable.
const SIDECAR: &str = if cfg!(windows) {
    "hr-validate-sidecar.exe"
} else {
    "hr-validate-sidecar"
};

/// The validator shipped with the app, next to the app executable: the Tauri
/// sidecar when bundled, else the workspace build (development). Empty
/// files are the build placeholder (see `build.rs`) and are skipped.
pub fn bundled_validator() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [SIDECAR, VALIDATOR_NAME]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0))
}

/// The request catalog for `person`. The name is added to each request only
/// when the record has more than one person (the folders the app lists, which
/// may include one created outside it).
pub fn prompts(root: &Path, config: &Config, person: &str) -> Result<Vec<Prompt>, AppError> {
    let several = plan::person_dirs(root).map_err(|e| e.to_string())?.len() > 1;
    let name = config
        .people
        .get(person)
        .map_or(person, |p| p.name.as_str());
    Ok(method::prompts(
        &config.record.language,
        several.then_some(name),
    )?)
}
