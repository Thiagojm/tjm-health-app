//! Update check against the static `latest.json` on GitHub Releases (spec
//! §4.7, R19). On by default, at most once per 24 h at startup, and it can be
//! turned off; with it off the app makes no network request (R16). A failed
//! check is logged locally and never shown as an error, except when the user
//! asked for it with "Verificar agora".

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_log::log;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::appstate::AppState;
use crate::commands::config_dir;
use crate::error::AppError;

const DAY: u64 = 24 * 60 * 60;
pub const RELEASES_URL: &str = "https://github.com/Thiagojm/tjm-health-app/releases/latest";

/// The update found by the last check, kept until the user installs it.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: Option<String>,
    /// False for installs the updater cannot replace (a `.deb`): the UI
    /// shows a link to the release page instead.
    pub can_install: bool,
    pub releases_url: &'static str,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Whether the startup check should run now.
pub fn due(state: &AppState, now: u64) -> bool {
    state.update_check
        && state
            .last_update_check
            .is_none_or(|t| now.saturating_sub(t) >= DAY || t > now)
}

/// The updater replaces only the Windows installer and the AppImage.
fn can_install() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

#[tauri::command]
pub async fn update_check(
    app: AppHandle,
    pending: State<'_, Pending>,
    manual: bool,
) -> Result<Option<UpdateInfo>, AppError> {
    let dir = config_dir(&app)?;
    let mut state = AppState::load(&dir);
    if !manual && !due(&state, now()) {
        return Ok(None);
    }
    state.last_update_check = Some(now());
    if let Err(e) = state.save(&dir) {
        log::warn!("update check: could not save the check time: {e}");
    }
    let result = match app.updater() {
        Ok(u) => u.check().await.map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    match result {
        Ok(Some(update)) => {
            log::info!("update check: version {} available", update.version);
            let info = UpdateInfo {
                version: update.version.clone(),
                notes: update.body.clone(),
                can_install: can_install(),
                releases_url: RELEASES_URL,
            };
            *pending.0.lock().unwrap() = Some(update);
            Ok(Some(info))
        }
        Ok(None) => {
            log::info!("update check: up to date");
            Ok(None)
        }
        Err(e) => {
            log::warn!("update check failed: {e}");
            if manual {
                Err(AppError::new(
                    "update.check_failed",
                    format!("Não foi possível verificar atualizações: {e}"),
                )
                .with("error", e))
            } else {
                Ok(None)
            }
        }
    }
}

/// Downloads, verifies the signature of, and installs the pending update,
/// then restarts. On Windows the installer closes the app itself.
#[tauri::command]
pub async fn update_install(app: AppHandle, pending: State<'_, Pending>) -> Result<(), AppError> {
    let update = pending
        .0
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| AppError::new("update.none_pending", "nenhuma atualização pendente"))?;
    log::info!("update: installing {}", update.version);
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            log::warn!("update install failed: {e}");
            AppError::new("update.failed", format!("A atualização falhou: {e}")).with("error", e)
        })?;
    app.restart();
}

#[tauri::command]
pub fn set_update_check(app: AppHandle, enabled: bool) -> Result<(), AppError> {
    let dir = config_dir(&app)?;
    let mut state = AppState::load(&dir);
    state.update_check = enabled;
    state.save(&dir).map_err(AppError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_respects_toggle_and_interval() {
        let mut s = AppState::default();
        assert!(due(&s, 1_000_000));
        s.last_update_check = Some(1_000_000);
        assert!(!due(&s, 1_000_000 + DAY - 1));
        assert!(due(&s, 1_000_000 + DAY));
        // A clock set back does not block checks forever.
        assert!(due(&s, 999_000));
        s.update_check = false;
        assert!(!due(&s, 1_000_000 + 2 * DAY));
    }
}
