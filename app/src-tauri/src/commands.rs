//! Tauri commands. All file access goes through `ops`, which resolves paths
//! against the open record (spec §4.8). Errors are coded (`error.rs`); the
//! UI translates them by code.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use hr_core::method::{self, Config, Profile, Prompt};
use hr_core::plan::{self, Choice, Plan};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_log::log;
use tauri_plugin_opener::OpenerExt;

use crate::appstate::{AppState, OnboardingState};
use crate::dashboard::{self, Document, PersonData};
use crate::error::AppError;
use crate::ops::{self, CopyResult, FolderInfo, Identity, PlanView, RecordInfo, Report};
use crate::{backup, confine, demo, search, watch};

/// The open record and the plan awaiting confirmation.
#[derive(Default)]
pub struct Session {
    root: Option<PathBuf>,
    pending: Option<(PathBuf, Plan)>,
    /// Live-reload watch of `root`; dropping it stops the watch.
    watcher: Option<watch::Watcher>,
    /// `root` is the demo record: every write command is refused.
    demo: bool,
}

/// Makes `root` the open record and (re)starts its watch, which emits
/// `record-changed` with a [`watch::Change`].
fn set_root(app: &AppHandle, session: &State<SessionState>, root: &Path) {
    let handle = app.clone();
    let watcher = match watch::watch(root, move |change| {
        let _ = handle.emit("record-changed", change);
    }) {
        Ok(w) => Some(w),
        Err(e) => {
            log::warn!("live reload unavailable: {e}");
            None
        }
    };
    let mut s = session.lock().unwrap();
    let old = s.root.replace(root.to_path_buf());
    s.watcher = watcher;
    // Opening another record over the demo deletes the demo folder.
    if std::mem::take(&mut s.demo)
        && let Some(old) = old.filter(|o| o != root)
        && let Err(e) = demo::remove(&std::env::temp_dir(), &old)
    {
        log::warn!("demo folder not removed: {e}");
    }
}

fn not_found(path: &str) -> AppError {
    AppError::new("file.not_found", format!("arquivo não encontrado: {path}")).with("path", path)
}

/// Refuses a write while the demo is open (roadmap phase 2 spec §4.4).
fn writable(session: &State<SessionState>) -> Result<(), AppError> {
    if session.lock().unwrap().demo {
        return Err(AppError::new(
            "demo.read_only",
            "a demonstração é somente leitura",
        ));
    }
    Ok(())
}

/// The demo is shown read-only, with no reason and no upgrade.
fn demo_view(mut info: RecordInfo) -> RecordInfo {
    info.demo = true;
    info.read_only = true;
    info.read_only_reason = None;
    info.upgrade = None;
    info
}

pub type SessionState = Mutex<Session>;

pub(crate) fn config_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path().app_config_dir().map_err(AppError::internal)
}

fn root(session: &State<SessionState>) -> Result<PathBuf, AppError> {
    session
        .lock()
        .unwrap()
        .root
        .clone()
        .ok_or_else(|| AppError::new("record.none_open", "nenhum registro aberto"))
}

fn remember(app: &AppHandle, path: &Path) {
    if let Ok(dir) = config_dir(app) {
        let mut s = AppState::load(&dir);
        s.add_recent(&path.to_string_lossy());
        if let Err(e) = s.save(&dir) {
            log::warn!("saving app state: {e}");
        }
    }
}

#[derive(Serialize)]
pub struct Recent {
    path: String,
    exists: bool,
    /// Display names of the record's people (visual redesign spec R17);
    /// empty when the config cannot be read.
    people: Vec<String>,
}

#[derive(Serialize)]
pub struct AppStateView {
    notices_accepted: bool,
    recent: Vec<Recent>,
    git_available: bool,
    app_version: String,
    update_check: bool,
    ui_language: Option<String>,
    ui_theme: Option<String>,
}

#[tauri::command]
pub fn app_state(app: AppHandle) -> Result<AppStateView, AppError> {
    let s = AppState::load(&config_dir(&app)?);
    Ok(AppStateView {
        notices_accepted: s.notices_accepted,
        recent: s
            .recent
            .into_iter()
            .map(|p| {
                let exists = Path::new(&p).join(".health/config.toml").is_file();
                let people = if exists {
                    match plan::read_config(Path::new(&p)) {
                        Ok(c) => c.people.into_values().map(|s| s.name).collect(),
                        Err(e) => {
                            log::debug!("recent record config unreadable: {e}");
                            vec![]
                        }
                    }
                } else {
                    vec![]
                };
                Recent {
                    exists,
                    people,
                    path: p,
                }
            })
            .collect(),
        git_available: ops::git_available(),
        app_version: app.package_info().version.to_string(),
        update_check: s.update_check,
        ui_language: s.ui_language,
        ui_theme: s.ui_theme,
    })
}

/// Removes a record from the recent list without touching its folder
/// (visual redesign spec R18).
#[tauri::command]
pub fn forget_recent(app: AppHandle, path: String) -> Result<(), AppError> {
    let dir = config_dir(&app)?;
    let mut s = AppState::load(&dir);
    s.remove_recent(&path);
    s.save(&dir).map_err(AppError::internal)
}

/// Saves the UI language chosen in Settings (roadmap phase 4 spec R9).
#[tauri::command]
pub fn set_ui_language(app: AppHandle, lang: String) -> Result<(), AppError> {
    if lang != "pt-BR" && lang != "en" {
        return Err(
            AppError::new("app.bad_language", format!("idioma não suportado: {lang}"))
                .with("language", &lang),
        );
    }
    let dir = config_dir(&app)?;
    let mut s = AppState::load(&dir);
    s.ui_language = Some(lang);
    s.save(&dir).map_err(AppError::from)
}

/// Saves the color theme chosen in Settings: `light`, `dark`, or `system`
/// to follow the OS again (visual redesign spec R13).
#[tauri::command]
pub fn set_ui_theme(app: AppHandle, theme: String) -> Result<(), AppError> {
    let value = match theme.as_str() {
        "system" => None,
        "light" | "dark" => Some(theme),
        _ => {
            return Err(
                AppError::new("app.bad_theme", format!("tema não suportado: {theme}"))
                    .with("theme", &theme),
            );
        }
    };
    let dir = config_dir(&app)?;
    let mut s = AppState::load(&dir);
    s.ui_theme = value;
    s.save(&dir).map_err(AppError::from)
}

#[tauri::command]
pub fn accept_notices(app: AppHandle) -> Result<(), AppError> {
    let dir = config_dir(&app)?;
    let mut s = AppState::load(&dir);
    s.notices_accepted = true;
    s.save(&dir).map_err(AppError::internal)
}

#[tauri::command]
pub fn inspect_folder(path: String) -> Result<FolderInfo, AppError> {
    ops::inspect(Path::new(&path)).map_err(AppError::internal)
}

#[tauri::command]
pub fn suggest_id(name: String) -> String {
    method::person_id_from_name(&name)
}

#[tauri::command]
pub fn git_identity_missing(path: String) -> bool {
    !ops::git_has_identity(Path::new(&path))
}

fn new_config(id: &str, name: &str, profile: Profile, git: bool) -> Result<Config, AppError> {
    new_config_in(id, name, profile, git, "pt-BR", "BR")
}

/// A new record's config in `language`/`country` (roadmap phase 4 R16).
fn new_config_in(
    id: &str,
    name: &str,
    profile: Profile,
    git: bool,
    language: &str,
    country: &str,
) -> Result<Config, AppError> {
    ops::check_locale(language, country)?;
    if !method::is_person_id(id) {
        return Err(AppError::new(
            "person.invalid_id",
            format!("id inválido \"{id}\": use letras minúsculas, números e hífen"),
        )
        .with("id", id));
    }
    if name.trim().is_empty() {
        return Err(ops::name_required());
    }
    Ok(Config::new(id, name.trim(), profile, git).with_locale(language, country))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn install_record(
    app: AppHandle,
    session: State<SessionState>,
    path: String,
    person_id: String,
    person_name: String,
    profile: Profile,
    git: bool,
    language: String,
    country: String,
    identity: Option<Identity>,
) -> Result<Report, AppError> {
    let root = PathBuf::from(&path);
    let config = new_config_in(&person_id, &person_name, profile, git, &language, &country)?;
    let validator = ops::bundled_validator();
    log::info!("install: starting");
    let report = ops::install(&root, &config, validator.as_deref(), identity.as_ref())?;
    log::info!("install: done, {} warning(s)", report.warnings.len());
    set_root(&app, &session, &root);
    remember(&app, &root);
    Ok(report)
}

/// Adoption plan for a prototype-format folder; kept pending until applied.
#[tauri::command]
pub fn plan_adopt(
    session: State<SessionState>,
    path: String,
    people: HashMap<String, String>,
    profile: Profile,
    git: bool,
) -> Result<PlanView, AppError> {
    let root = PathBuf::from(&path);
    let mut ids: Vec<&String> = people.keys().collect();
    ids.sort();
    let first = ids
        .first()
        .ok_or_else(|| AppError::new("adopt.no_people", "nenhuma pessoa em people/"))?;
    let mut config = new_config(first, &people[*first], profile, git)?;
    for (id, name) in &people {
        if !method::is_person_id(id) {
            return Err(AppError::new(
                "adopt.invalid_folder",
                format!("a pasta people/{id} não tem um id válido (minúsculas, números e hífen); renomeie-a antes"),
            )
            .with("id", id));
        }
        let name = if name.trim().is_empty() { id } else { name };
        config.people.insert(
            id.clone(),
            method::PersonSettings {
                name: name.trim().into(),
            },
        );
    }
    let p = plan::plan_adoption(&root, &config).map_err(AppError::internal)?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

#[tauri::command]
pub fn plan_add_person(
    session: State<SessionState>,
    id: String,
    name: String,
) -> Result<PlanView, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    let p = ops::plan_add_person(&root, &id, &name)?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

#[tauri::command]
pub fn plan_settings(
    session: State<SessionState>,
    profile: Profile,
    git: bool,
    language: String,
    country: String,
) -> Result<PlanView, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    let p = ops::plan_settings(&root, profile, git, &language, &country)?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

/// Upgrade plan for the open record (spec §4.6), kept as the pending plan.
#[tauri::command]
pub fn plan_upgrade(session: State<SessionState>) -> Result<PlanView, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    let p = ops::plan_upgrade(&root)?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

/// Applies the pending plan with the user's choices (path → choice).
#[tauri::command]
pub fn apply_plan(
    app: AppHandle,
    session: State<SessionState>,
    choices: HashMap<String, Choice>,
    identity: Option<Identity>,
) -> Result<Report, AppError> {
    writable(&session)?;
    let (root, mut p) = session
        .lock()
        .unwrap()
        .pending
        .take()
        .ok_or_else(|| AppError::new("plan.none_pending", "nenhuma alteração pendente"))?;
    ops::set_choices(&mut p, &choices);
    let validator = ops::bundled_validator();
    log::info!("apply plan: {:?}", p.kind);
    let report = ops::apply_plan(&root, &p, validator.as_deref(), identity.as_ref())?;
    set_root(&app, &session, &root);
    remember(&app, &root);
    Ok(report)
}

#[tauri::command]
pub fn cancel_plan(session: State<SessionState>) {
    session.lock().unwrap().pending = None;
}

#[tauri::command]
pub fn open_record(
    app: AppHandle,
    session: State<SessionState>,
    path: String,
) -> Result<RecordInfo, AppError> {
    let root = PathBuf::from(&path);
    if !root.join(".health/config.toml").is_file() {
        return Err(AppError::new(
            "record.not_installed",
            "esta pasta não é um registro instalado",
        ));
    }
    let mut info = ops::record_info(&root)?;
    if !info.read_only {
        match ops::refresh_validator(&root, ops::bundled_validator().as_deref()) {
            Ok(true) => log::info!("validator copied on open"),
            Ok(false) => {}
            Err(e) => log::warn!("validator not copied: {e}"),
        }
        info = ops::record_info(&root)?;
    }
    log::info!("record opened (read_only = {})", info.read_only);
    set_root(&app, &session, &root);
    remember(&app, &root);
    Ok(with_backup(&app, &root, info))
}

/// Installs and opens the demo record; it is not added to the recent list.
#[tauri::command]
pub fn open_demo(
    app: AppHandle,
    session: State<SessionState>,
    language: String,
) -> Result<RecordInfo, AppError> {
    let validator = ops::bundled_validator();
    let root = demo::create(&std::env::temp_dir(), validator.as_deref(), &language)?;
    let info = match ops::record_info(&root) {
        Ok(i) => i,
        Err(e) => {
            let _ = demo::remove(&std::env::temp_dir(), &root);
            return Err(e);
        }
    };
    log::info!("demo opened");
    set_root(&app, &session, &root);
    session.lock().unwrap().demo = true;
    Ok(demo_view(info))
}

#[tauri::command]
pub fn record_info(app: AppHandle, session: State<SessionState>) -> Result<RecordInfo, AppError> {
    let root = root(&session)?;
    let info = ops::record_info(&root)?;
    if session.lock().unwrap().demo {
        return Ok(demo_view(info));
    }
    Ok(with_backup(&app, &root, info))
}

/// Key of a record in `AppState::last_backup` and `AppState::onboarding`.
fn backup_key(root: &Path) -> String {
    root.canonicalize()
        .unwrap_or_else(|_| root.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

/// Fills the per-record parts of the app state (last backup, onboarding).
fn with_backup(app: &AppHandle, root: &Path, mut info: RecordInfo) -> RecordInfo {
    if let Ok(dir) = config_dir(app) {
        let mut state = AppState::load(&dir);
        let key = backup_key(root);
        info.last_backup = state.last_backup.get(&key).copied();
        info.onboarding = state.onboarding.remove(&key).unwrap_or_default();
    }
    info
}

/// Sets a person's onboarding choices; `None` keeps the stored value.
#[tauri::command]
pub fn set_onboarding(
    app: AppHandle,
    session: State<SessionState>,
    person: String,
    agent_done: Option<bool>,
    dismissed: Option<bool>,
) -> Result<OnboardingState, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    let dir = config_dir(&app)?;
    let mut state = AppState::load(&dir);
    let entry = state
        .onboarding
        .entry(backup_key(&root))
        .or_default()
        .entry(person)
        .or_default();
    if let Some(v) = agent_done {
        entry.agent_done = v;
    }
    if let Some(v) = dismissed {
        entry.dismissed = v;
    }
    let out = *entry;
    state.save(&dir).map_err(AppError::internal)?;
    Ok(out)
}

#[derive(Serialize)]
pub struct BackupResult {
    path: String,
    files: u64,
    bytes: u64,
    /// The zip went to a OneDrive/Dropbox/Google Drive/iCloud folder.
    sync_warning: bool,
}

/// Zips the open record to a place the user picks in a native save dialog
/// opened here, so the webview never supplies the destination (roadmap
/// phase 1 spec §4.3). `today` (YYYY-MM-DD, local) only names the default
/// file. Cancel gives `None`.
#[tauri::command]
pub async fn backup_record(
    app: AppHandle,
    session: State<'_, SessionState>,
    today: String,
) -> Result<Option<BackupResult>, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    tauri::async_runtime::spawn_blocking(move || run_backup(&app, &root, &today))
        .await
        .map_err(AppError::internal)?
}

/// Restores a backup `.zip` into a new folder and returns its path; the UI
/// then opens it. Both paths come from native dialogs opened here, titled by
/// the UI's catalog. Cancel in either gives `None`.
#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    zip_title: String,
    folder_title: String,
) -> Result<Option<String>, AppError> {
    tauri::async_runtime::spawn_blocking(move || run_restore(&app, &zip_title, &folder_title))
        .await
        .map_err(AppError::internal)?
}

fn run_restore(
    app: &AppHandle,
    zip_title: &str,
    folder_title: &str,
) -> Result<Option<String>, AppError> {
    use tauri_plugin_dialog::DialogExt;
    let dialog = |title: &str| {
        let mut d = app.dialog().file().set_title(title);
        if let Ok(docs) = app.path().document_dir() {
            d = d.set_directory(docs);
        }
        if let Some(w) = app.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        d
    };
    let Some(zip) = dialog(zip_title)
        .add_filter("Zip", &["zip"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let Some(parent) = dialog(folder_title).blocking_pick_folder() else {
        return Ok(None);
    };
    let zip = zip.into_path().map_err(AppError::internal)?;
    let parent = parent.into_path().map_err(AppError::internal)?;
    let root = backup::restore_zip(&zip, &parent)
        .inspect_err(|e| log::warn!("restore failed: {}", e.code))?;
    log::info!("backup restored");
    // `restore_zip` canonicalizes; `\\?\` paths confuse the UI and git.
    let name = root.file_name().unwrap_or_default();
    Ok(Some(parent.join(name).to_string_lossy().into_owned()))
}

fn run_backup(app: &AppHandle, root: &Path, today: &str) -> Result<Option<BackupResult>, AppError> {
    use tauri_plugin_dialog::DialogExt;
    let name = root
        .file_name()
        .map_or_else(|| "registro".into(), |n| n.to_string_lossy().into_owned());
    let date = if today.len() == 10 && today.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        today
    } else {
        "copia"
    };
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("Zip", &["zip"])
        .set_file_name(format!("{name}-backup-{date}.zip"));
    if let Ok(docs) = app.path().document_dir() {
        dialog = dialog.set_directory(docs);
    }
    if let Some(w) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&w);
    }
    let Some(dest) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let dest = dest.into_path().map_err(AppError::internal)?;
    backup::check_destination(root, &dest)?;
    let stats = backup::write_zip(root, &dest).inspect_err(|_| log::warn!("backup failed"))?;
    log::info!(
        "backup written: {} files, {:.1} MB",
        stats.files,
        stats.bytes as f64 / 1e6
    );
    let dir = config_dir(app)?;
    let mut s = AppState::load(&dir);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    s.last_backup.insert(backup_key(root), now);
    if let Err(e) = s.save(&dir) {
        log::warn!("saving app state: {e}");
    }
    Ok(Some(BackupResult {
        sync_warning: ops::is_sync_folder(&dest),
        path: dest.to_string_lossy().into_owned(),
        files: stats.files,
        bytes: stats.bytes,
    }))
}

#[tauri::command]
pub fn close_record(session: State<SessionState>) {
    let mut s = session.lock().unwrap();
    let root = s.root.take();
    s.pending = None;
    // Stop the watch before deleting the folder it watches.
    s.watcher = None;
    if std::mem::take(&mut s.demo)
        && let Some(root) = root
    {
        match demo::remove(&std::env::temp_dir(), &root) {
            Ok(()) => log::info!("demo closed and removed"),
            Err(e) => log::warn!("demo folder not removed: {e}"),
        }
    }
}

/// Every dashboard view of one person (spec §4.7). `today` is the user's local
/// date, sent by the UI.
#[tauri::command]
pub fn load_person(
    session: State<SessionState>,
    id: String,
    today: String,
) -> Result<PersonData, AppError> {
    dashboard::load_person(&root(&session)?, &id, &dashboard::local_or_utc(today))
}

/// Largest Markdown file the viewer reads.
const MAX_DOCUMENT: u64 = 5_000_000;

/// A Markdown file of the record, split into frontmatter facts and body.
#[tauri::command]
pub fn read_document(session: State<SessionState>, path: String) -> Result<Document, AppError> {
    let root = root(&session)?;
    if !path.ends_with(".md") {
        return Err(AppError::new(
            "doc.not_markdown",
            "só documentos Markdown (.md) abrem no app",
        ));
    }
    let full = confine::resolve(&root, &path)?;
    let meta = std::fs::metadata(&full).map_err(|_| not_found(&path))?;
    if !meta.is_file() || meta.len() > MAX_DOCUMENT {
        return Err(
            AppError::new("doc.cannot_open", format!("não foi possível abrir {path}"))
                .with("path", &path),
        );
    }
    let text = std::fs::read_to_string(&full).map_err(AppError::internal)?;
    Ok(dashboard::document(&path, &text))
}

/// Searches the selected person's Markdown and CSV files (roadmap phase 4
/// spec §4.1), off the main thread.
#[tauri::command]
pub async fn search(
    session: State<'_, SessionState>,
    person: String,
    query: String,
) -> Result<search::SearchResult, AppError> {
    let root = root(&session)?;
    tauri::async_runtime::spawn_blocking(move || search::search(&root, &person, &query))
        .await
        .map_err(AppError::internal)?
}

/// Opens a file of the record (an attachment) in the system's default app.
#[tauri::command]
pub fn open_attachment(
    app: AppHandle,
    session: State<SessionState>,
    path: String,
) -> Result<(), AppError> {
    let full = confine::resolve(&root(&session)?, &path)?;
    if !full.is_file() {
        return Err(not_found(&path));
    }
    app.opener()
        .open_path(full.to_string_lossy(), None::<&str>)
        .map_err(AppError::internal)
}

/// Opens a link from a document in the system browser (http, https, mailto).
#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), AppError> {
    let lower = url.to_ascii_lowercase();
    if !["https://", "http://", "mailto:"]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return Err(AppError::new("link.unsupported", "link não suportado"));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(AppError::internal)
}

#[tauri::command]
pub fn copy_to_inbox(
    session: State<SessionState>,
    paths: Vec<String>,
) -> Result<Vec<CopyResult>, AppError> {
    writable(&session)?;
    let root = root(&session)?;
    let sources: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let results = ops::copy_to_inbox(&root, &sources)?;
    let failed = results.iter().filter(|r| r.error.is_some()).count();
    log::info!("inbox copy: {} file(s), {failed} failed", results.len());
    Ok(results)
}

/// The short requests for `person`, in the record language.
#[tauri::command]
pub fn prompts(session: State<SessionState>, person: String) -> Result<Vec<Prompt>, AppError> {
    let root = root(&session)?;
    let config = plan::read_config(&root).map_err(AppError::internal)?;
    ops::prompts(&root, &config, &person)
}

/// Opens the record folder in the system file manager.
#[tauri::command]
pub fn open_folder(app: AppHandle, session: State<SessionState>) -> Result<(), AppError> {
    let root = root(&session)?;
    app.opener()
        .open_path(root.to_string_lossy(), None::<&str>)
        .map_err(AppError::internal)
}

/// Opens the app's log folder ("Sobre → abrir log").
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), AppError> {
    let dir = app.path().app_log_dir().map_err(AppError::internal)?;
    std::fs::create_dir_all(&dir).map_err(AppError::internal)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(AppError::internal)
}
