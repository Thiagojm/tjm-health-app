//! Tauri commands. All file access goes through `ops`, which resolves paths
//! against the open record (spec §4.8). Errors are pt-BR strings for the UI.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use hr_core::method::{self, Config, Profile, Prompt};
use hr_core::plan::{self, Choice, Plan};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_log::log;
use tauri_plugin_opener::OpenerExt;

use crate::appstate::AppState;
use crate::dashboard::{self, Document, PersonData};
use crate::ops::{self, CopyResult, FolderInfo, Identity, PlanView, RecordInfo, Report};
use crate::{confine, watch};

/// The open record and the plan awaiting confirmation.
#[derive(Default)]
pub struct Session {
    root: Option<PathBuf>,
    pending: Option<(PathBuf, Plan)>,
    /// Live-reload watch of `root`; dropping it stops the watch.
    watcher: Option<watch::Watcher>,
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
    s.root = Some(root.to_path_buf());
    s.watcher = watcher;
}

pub type SessionState = Mutex<Session>;

pub(crate) fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

fn root(session: &State<SessionState>) -> Result<PathBuf, String> {
    session
        .lock()
        .unwrap()
        .root
        .clone()
        .ok_or_else(|| "nenhum registro aberto".into())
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
}

#[derive(Serialize)]
pub struct AppStateView {
    notices_accepted: bool,
    recent: Vec<Recent>,
    git_available: bool,
    app_version: String,
    update_check: bool,
}

#[tauri::command]
pub fn app_state(app: AppHandle) -> Result<AppStateView, String> {
    let s = AppState::load(&config_dir(&app)?);
    Ok(AppStateView {
        notices_accepted: s.notices_accepted,
        recent: s
            .recent
            .into_iter()
            .map(|p| Recent {
                exists: Path::new(&p).join(".health/config.toml").is_file(),
                path: p,
            })
            .collect(),
        git_available: ops::git_available(),
        app_version: app.package_info().version.to_string(),
        update_check: s.update_check,
    })
}

#[tauri::command]
pub fn accept_notices(app: AppHandle) -> Result<(), String> {
    let dir = config_dir(&app)?;
    let mut s = AppState::load(&dir);
    s.notices_accepted = true;
    s.save(&dir).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn inspect_folder(path: String) -> Result<FolderInfo, String> {
    ops::inspect(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn suggest_id(name: String) -> String {
    method::person_id_from_name(&name)
}

#[tauri::command]
pub fn git_identity_missing(path: String) -> bool {
    !ops::git_has_identity(Path::new(&path))
}

fn new_config(id: &str, name: &str, profile: Profile, git: bool) -> Result<Config, String> {
    if !method::is_person_id(id) {
        return Err(format!(
            "id inválido \"{id}\": use letras minúsculas, números e hífen"
        ));
    }
    if name.trim().is_empty() {
        return Err("informe o nome".into());
    }
    Ok(Config::new(id, name.trim(), profile, git))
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
    identity: Option<Identity>,
) -> Result<Report, String> {
    let root = PathBuf::from(&path);
    let config = new_config(&person_id, &person_name, profile, git)?;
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
) -> Result<PlanView, String> {
    let root = PathBuf::from(&path);
    let mut ids: Vec<&String> = people.keys().collect();
    ids.sort();
    let first = ids.first().ok_or("nenhuma pessoa em people/")?;
    let mut config = new_config(first, &people[*first], profile, git)?;
    for (id, name) in &people {
        if !method::is_person_id(id) {
            return Err(format!(
                "a pasta people/{id} não tem um id válido (minúsculas, números e hífen); renomeie-a antes"
            ));
        }
        let name = if name.trim().is_empty() { id } else { name };
        config.people.insert(
            id.clone(),
            method::PersonSettings {
                name: name.trim().into(),
            },
        );
    }
    let p = plan::plan_adoption(&root, &config).map_err(|e| e.to_string())?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

#[tauri::command]
pub fn plan_add_person(
    session: State<SessionState>,
    id: String,
    name: String,
) -> Result<PlanView, String> {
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
) -> Result<PlanView, String> {
    let root = root(&session)?;
    let p = ops::plan_settings(&root, profile, git)?;
    let v = ops::view(&p);
    session.lock().unwrap().pending = Some((root, p));
    Ok(v)
}

/// Upgrade plan for the open record (spec §4.6), kept as the pending plan.
#[tauri::command]
pub fn plan_upgrade(session: State<SessionState>) -> Result<PlanView, String> {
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
) -> Result<Report, String> {
    let (root, mut p) = session
        .lock()
        .unwrap()
        .pending
        .take()
        .ok_or("nenhuma alteração pendente")?;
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
) -> Result<RecordInfo, String> {
    let root = PathBuf::from(&path);
    if !root.join(".health/config.toml").is_file() {
        return Err("esta pasta não é um registro instalado".into());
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
    Ok(info)
}

#[tauri::command]
pub fn record_info(session: State<SessionState>) -> Result<RecordInfo, String> {
    ops::record_info(&root(&session)?)
}

#[tauri::command]
pub fn close_record(session: State<SessionState>) {
    let mut s = session.lock().unwrap();
    s.root = None;
    s.pending = None;
    s.watcher = None;
}

/// Every dashboard view of one person (spec §4.7).
#[tauri::command]
pub fn load_person(session: State<SessionState>, id: String) -> Result<PersonData, String> {
    dashboard::load_person(&root(&session)?, &id, &dashboard::today())
}

/// Largest Markdown file the viewer reads.
const MAX_DOCUMENT: u64 = 5_000_000;

/// A Markdown file of the record, split into frontmatter facts and body.
#[tauri::command]
pub fn read_document(session: State<SessionState>, path: String) -> Result<Document, String> {
    let root = root(&session)?;
    if !path.ends_with(".md") {
        return Err("só documentos Markdown (.md) abrem no app".into());
    }
    let full = confine::resolve(&root, &path)?;
    let meta = std::fs::metadata(&full).map_err(|_| format!("arquivo não encontrado: {path}"))?;
    if !meta.is_file() || meta.len() > MAX_DOCUMENT {
        return Err(format!("não foi possível abrir {path}"));
    }
    let text = std::fs::read_to_string(&full).map_err(|e| e.to_string())?;
    Ok(dashboard::document(&path, &text))
}

/// Opens a file of the record (an attachment) in the system's default app.
#[tauri::command]
pub fn open_attachment(
    app: AppHandle,
    session: State<SessionState>,
    path: String,
) -> Result<(), String> {
    let full = confine::resolve(&root(&session)?, &path)?;
    if !full.is_file() {
        return Err(format!("arquivo não encontrado: {path}"));
    }
    app.opener()
        .open_path(full.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Opens a link from a document in the system browser (http, https, mailto).
#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    let lower = url.to_ascii_lowercase();
    if !["https://", "http://", "mailto:"]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return Err("link não suportado".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_to_inbox(
    session: State<SessionState>,
    paths: Vec<String>,
) -> Result<Vec<CopyResult>, String> {
    let root = root(&session)?;
    let sources: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let results = ops::copy_to_inbox(&root, &sources)?;
    let failed = results.iter().filter(|r| r.error.is_some()).count();
    log::info!("inbox copy: {} file(s), {failed} failed", results.len());
    Ok(results)
}

#[tauri::command]
pub fn prompts(session: State<SessionState>, person: String) -> Result<Vec<Prompt>, String> {
    let root = root(&session)?;
    let config = plan::read_config(&root).map_err(|e| e.to_string())?;
    ops::prompts(&config, &person)
}

/// Opens the record folder in the system file manager.
#[tauri::command]
pub fn open_folder(app: AppHandle, session: State<SessionState>) -> Result<(), String> {
    let root = root(&session)?;
    app.opener()
        .open_path(root.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Opens the app's log folder ("Sobre → abrir log").
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}
