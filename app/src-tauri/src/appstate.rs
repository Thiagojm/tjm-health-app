//! App-level state kept in the OS config directory (not in any record).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

const FILE: &str = "state.json";
const MAX_RECENT: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// The notices of spec §4.9 were accepted.
    pub notices_accepted: bool,
    /// Recently opened record folders, most recent first.
    pub recent: Vec<String>,
    /// Check GitHub for updates at startup (at most once per 24 h).
    pub update_check: bool,
    /// Unix time of the last update check.
    pub last_update_check: Option<u64>,
    /// Unix time of the last backup, by canonical record root.
    pub last_backup: BTreeMap<String, u64>,
    /// Onboarding choices by canonical record root, then by person id.
    pub onboarding: BTreeMap<String, BTreeMap<String, OnboardingState>>,
    /// UI language chosen in Settings (`pt-BR` or `en`); `None` follows the
    /// OS language (roadmap phase 4 spec R9).
    pub ui_language: Option<String>,
    /// Color theme chosen in Settings (`light` or `dark`); `None` follows the
    /// OS setting (visual redesign spec R13).
    pub ui_theme: Option<String>,
}

/// What the user set on a person's onboarding checklist (roadmap phase 2
/// spec §4.2); the rest of the progress is read from the files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnboardingState {
    /// "Abrir esta pasta no agente" was ticked.
    pub agent_done: bool,
    /// "Dispensar" was chosen: the checklist no longer opens by itself.
    pub dismissed: bool,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            notices_accepted: false,
            recent: vec![],
            update_check: true,
            last_update_check: None,
            last_backup: BTreeMap::new(),
            onboarding: BTreeMap::new(),
            ui_language: None,
            ui_theme: None,
        }
    }
}

impl AppState {
    /// Reads the state from `dir`; a missing or unreadable file gives defaults.
    pub fn load(dir: &Path) -> AppState {
        fs::read_to_string(dir.join(FILE))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let tmp = dir.join(format!("{FILE}.tmp"));
        fs::write(
            &tmp,
            serde_json::to_string_pretty(self).expect("serializes"),
        )?;
        fs::rename(tmp, dir.join(FILE))
    }

    pub fn add_recent(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(MAX_RECENT);
    }

    /// Drops `path` from the recent list (visual redesign spec R18); the
    /// record itself is not touched.
    pub fn remove_recent(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_recent() {
        let dir = std::env::temp_dir().join(format!("hr-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(AppState::load(&dir), AppState::default());
        let mut s = AppState::default();
        for i in 0..12 {
            s.add_recent(&format!("p{i}"));
        }
        s.add_recent("p5");
        assert_eq!(s.recent.len(), MAX_RECENT);
        assert_eq!(s.recent[0], "p5");
        assert_eq!(s.recent.iter().filter(|p| *p == "p5").count(), 1);
        s.notices_accepted = true;
        s.last_backup.insert("D:\\r".into(), 1_700_000_000);
        s.onboarding.entry("D:\\r".into()).or_default().insert(
            "ana".into(),
            OnboardingState {
                agent_done: true,
                dismissed: false,
            },
        );
        s.ui_language = Some("en".into());
        s.ui_theme = Some("dark".into());
        s.save(&dir).unwrap();
        assert_eq!(AppState::load(&dir), s);
        fs::write(dir.join(FILE), "not json").unwrap();
        assert_eq!(AppState::load(&dir), AppState::default());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn remove_recent_keeps_the_others_in_order() {
        let mut s = AppState::default();
        for p in ["a", "b", "c"] {
            s.add_recent(p);
        }
        s.remove_recent("b");
        assert_eq!(s.recent, ["c", "a"]);
        s.remove_recent("unknown");
        assert_eq!(s.recent, ["c", "a"]);
    }

    #[test]
    fn v0_1_1_state_loads_without_backups() {
        let old = r#"{"notices_accepted":true,"recent":["D:\\r"],"update_check":false,"last_update_check":5}"#;
        let s: AppState = serde_json::from_str(old).unwrap();
        assert!(s.notices_accepted && !s.update_check);
        assert_eq!(s.recent, ["D:\\r"]);
        assert!(s.last_backup.is_empty() && s.onboarding.is_empty());
        assert_eq!(s.ui_language, None);
        assert_eq!(s.ui_theme, None);
    }

    /// Up to v0.6.0 the state held the hash of each copied prompt.
    #[test]
    fn v0_6_0_state_with_seen_prompts_loads() {
        let old = r#"{"notices_accepted":true,"recent":["D:\\r"],"seen_prompts":{"analysis":"0123456789abcdef"},"ui_language":"en"}"#;
        let s: AppState = serde_json::from_str(old).unwrap();
        assert!(s.notices_accepted);
        assert_eq!(s.recent, ["D:\\r"]);
        assert_eq!(s.ui_language.as_deref(), Some("en"));
    }
}
