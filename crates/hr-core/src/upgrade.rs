//! Method upgrades between app versions (spec §4.6): when a folder's
//! `method_version` is older than this build's, its `schema_version` is
//! below this build's, or its managed files no longer match what its config
//! generates, a three-way plan is offered.

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::SCHEMA_VERSION;
use crate::method::{Files, METHOD_VERSION, MethodManifest, generate};
use crate::plan::{self, Error, Plan, PlanKind, read_config};

/// Compares `major.minor.patch` versions; a pre-release suffix (`-x`) sorts
/// before the release, and missing parts count as 0.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> (Vec<u64>, bool) {
        let (core, pre) = match v.split_once('-') {
            Some((c, _)) => (c, true),
            None => (v, false),
        };
        let mut n: Vec<u64> = core
            .split('.')
            .map(|p| p.trim().parse().unwrap_or(0))
            .collect();
        n.resize(3, 0);
        (n, pre)
    }
    let (na, pa) = parts(a);
    let (nb, pb) = parts(b);
    na.cmp(&nb).then(pb.cmp(&pa))
}

/// What opening a folder found about its method version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// `method_version` of the folder.
    pub from: String,
    /// This build's method version.
    pub to: String,
    /// An upgrade (or config regeneration) plan should be offered.
    pub needed: bool,
    /// The folder was written by a newer app: nothing is offered.
    pub newer: bool,
    /// The folder's `schema_version` is below this build's: applying the
    /// plan migrates the data format (Phase 3 spec §4.1).
    pub schema_outdated: bool,
}

/// Upgrade status of an installed folder (one with `.health/method.toml`
/// and `.health/config.toml`).
pub fn status(root: &Path) -> Result<Status, Error> {
    let text = fs::read_to_string(root.join(".health/method.toml"))?;
    let manifest: MethodManifest = toml::from_str(&text)
        .map_err(|e| Error::Config(format!("method.toml: {}", e.message())))?;
    let from = manifest.method_version;
    let order = compare_versions(&from, METHOD_VERSION);
    let newer = order == Ordering::Greater;
    // Applying any upgrade plan stamps this build's `schema_version` into
    // `method.toml`, which is the whole schema 1 → 2 migration.
    let schema_outdated = !newer && manifest.schema_version < SCHEMA_VERSION;
    let needed = !newer && (order == Ordering::Less || schema_outdated || base_outdated(root)?);
    Ok(Status {
        from,
        to: METHOD_VERSION.into(),
        needed,
        newer,
        schema_outdated,
    })
}

/// Whether `.health/base/` differs from what the config generates now (for
/// example, `config.toml` was edited outside the app).
fn base_outdated(root: &Path) -> Result<bool, Error> {
    let new = generate(&read_config(root)?)?;
    for (path, n) in &new {
        match fs::read(root.join(".health/base").join(path)) {
            Ok(b) if &b == n => {}
            _ => return Ok(true),
        }
    }
    Ok(false)
}

/// The upgrade plan to this build's method.
pub fn plan_upgrade(root: &Path) -> Result<Plan, Error> {
    let config = read_config(root)?;
    let new = generate(&config)?;
    plan_upgrade_to(root, new)
}

/// The upgrade plan to the managed files `new` (tests stand in for a later
/// build by changing generated files).
pub fn plan_upgrade_to(root: &Path, new: Files) -> Result<Plan, Error> {
    let config = read_config(root)?;
    plan::three_way(root, &config, new, PlanKind::Upgrade)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(compare_versions("0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("0.1.0", "0.2.0"), Ordering::Less);
        assert_eq!(compare_versions("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("1.0", "1.0.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.0.0-rc1", "1.0.0"), Ordering::Less);
    }
}
