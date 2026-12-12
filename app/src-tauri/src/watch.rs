//! Live reload (spec §4.7 "Watching"): the record root is watched
//! recursively, events are debounced for 500 ms and reduced to the scope
//! the UI must reload.

use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};
use serde::Serialize;

/// The live watch; dropping it stops watching.
pub type Watcher = Debouncer<RecommendedWatcher>;

pub const DEBOUNCE: Duration = Duration::from_millis(500);

/// What changed: `all` for `reference/`, `.health/` and `inbox/`, otherwise
/// the person ids whose folders changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Change {
    pub all: bool,
    pub people: Vec<String>,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        !self.all && self.people.is_empty()
    }
}

/// Maps one changed path to the change scope; `None` when it is ignored.
pub fn classify(root: &Path, path: &Path) -> Option<Change> {
    let rel = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    let first = parts.first()?.as_str();
    match first {
        ".git" => None,
        ".health" if parts.get(1).is_some_and(|p| p == "backups" || p == "bin") => None,
        ".health" | "reference" | "inbox" => Some(Change {
            all: true,
            people: vec![],
        }),
        "people" => match parts.get(1) {
            Some(id) => Some(Change {
                all: false,
                people: vec![id.clone()],
            }),
            None => Some(Change {
                all: true,
                people: vec![],
            }),
        },
        _ => None,
    }
}

/// Merges the scopes of a batch of paths.
pub fn merge(root: &Path, paths: impl IntoIterator<Item = PathBuf>) -> Change {
    let mut out = Change::default();
    for p in paths {
        if let Some(c) = classify(root, &p) {
            out.all |= c.all;
            for id in c.people {
                if !out.people.contains(&id) {
                    out.people.push(id);
                }
            }
        }
    }
    out.people.sort();
    out
}

/// Watches `root` and calls `on_change` with each non-empty debounced batch.
/// Dropping the returned value stops the watch.
pub fn watch(root: &Path, on_change: impl Fn(Change) + Send + 'static) -> Result<Watcher, String> {
    // Paths reported by the OS are absolute; compare against the canonical root.
    let canon = dunce(root);
    let base = canon.clone();
    let mut debouncer = new_debouncer(DEBOUNCE, move |res: DebounceEventResult| {
        if let Ok(events) = res {
            let change = merge(&base, events.into_iter().map(|e| dunce(&e.path)));
            if !change.is_empty() {
                on_change(change);
            }
        }
    })
    .map_err(|e| e.to_string())?;
    debouncer
        .watcher()
        .watch(&canon, RecursiveMode::Recursive)
        .map_err(|e| e.to_string())?;
    Ok(debouncer)
}

/// Canonical path without the Windows `\\?\` prefix (falls back to the input).
fn dunce(p: &Path) -> PathBuf {
    let c = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let s = c.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes() {
        let r = Path::new("/r");
        let c = |p: &str| classify(r, &r.join(p));
        assert_eq!(c(".git/index"), None);
        assert_eq!(c(".health/backups/x/y"), None);
        assert_eq!(c("AGENTS.md"), None);
        assert!(c(".health/config.toml").unwrap().all);
        assert!(c("reference/analytes.csv").unwrap().all);
        assert!(c("inbox/a.pdf").unwrap().all);
        assert_eq!(c("people/ana/measurements.csv").unwrap().people, ["ana"]);
        let m = merge(
            r,
            [
                r.join("people/b/x"),
                r.join("people/a/y"),
                r.join("people/b/z"),
            ],
        );
        assert_eq!(m.people, ["a", "b"]);
        assert!(!m.all);
    }
}
