//! Personal health record desktop app (spec docs/specs/2026-12-12-desktop-app-design.md).

pub mod appstate;
pub mod backup;
mod commands;
pub mod confine;
pub mod dashboard;
pub mod demo;
pub mod error;
pub mod ops;
pub mod search;
pub mod updater;
pub mod watch;

use tauri::Manager;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be first: a second launch focuses the existing window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(
            // Local log only: app events and relative paths, never clinical content.
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .target(Target::new(TargetKind::LogDir { file_name: None }))
                .target(Target::new(TargetKind::Stdout))
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .max_file_size(1_000_000)
                .rotation_strategy(RotationStrategy::KeepSome(3))
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|_| {
            // Demo folders left by a crash (roadmap phase 2 spec §4.4). The
            // single-instance plugin has already exited a second launch.
            let n = demo::cleanup(&std::env::temp_dir());
            if n > 0 {
                tauri_plugin_log::log::info!("removed {n} leftover demo folder(s)");
            }
            Ok(())
        })
        .manage(commands::SessionState::default())
        .manage(updater::Pending::default())
        .invoke_handler(tauri::generate_handler![
            commands::app_state,
            commands::forget_recent,
            commands::accept_notices,
            commands::inspect_folder,
            commands::suggest_id,
            commands::git_identity_missing,
            commands::install_record,
            commands::plan_adopt,
            commands::plan_add_person,
            commands::plan_settings,
            commands::plan_upgrade,
            commands::apply_plan,
            commands::cancel_plan,
            commands::open_record,
            commands::open_demo,
            commands::record_info,
            commands::backup_record,
            commands::close_record,
            commands::copy_to_inbox,
            commands::prompts,
            commands::mark_prompt_seen,
            commands::set_onboarding,
            commands::open_folder,
            commands::open_log_dir,
            commands::load_person,
            commands::read_document,
            commands::search,
            commands::open_attachment,
            commands::open_external,
            updater::update_check,
            updater::update_install,
            updater::set_update_check,
            commands::set_ui_language,
            commands::set_ui_theme,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
