//! Method upgrades between app versions (spec §4.6). A later build is
//! simulated by changing the generated files passed to `plan_upgrade_to`.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::TempDir;
use hr_core::method::{Config, Files, METHOD_VERSION, Profile, generate, write_new_record};
use hr_core::plan::{Action, Choice, Error, apply, manifest_deleted};
use hr_core::upgrade::{plan_upgrade, plan_upgrade_to, status};
use hr_core::{SCHEMA_VERSION, validate};

fn installed(t: &TempDir) -> (PathBuf, Config) {
    let root = t.path().join("record");
    let config = Config::new("ana", "Ana", Profile::Lay, false);
    write_new_record(&root, &config, None).unwrap();
    (root, config)
}

fn s(files: &Files, p: &str) -> String {
    String::from_utf8(files[p].clone()).unwrap()
}

/// Build N+1: a changed rule (first line of AGENTS.md), a template line
/// appended, and a reference row changed plus one added.
fn next(config: &Config) -> Files {
    let mut n = generate(config).unwrap();
    let agents = s(&n, "AGENTS.md").replacen('\n', " (v2)\n", 1);
    n.insert("AGENTS.md".into(), agents.into_bytes());
    let visit = s(&n, "templates/visit.md") + "\n## Novidade v2\n";
    n.insert("templates/visit.md".into(), visit.into_bytes());
    let analytes = s(&n, "reference/analytes.csv").replace(
        "hemoglobin,Hemoglobina,Hb|Hgb,",
        "hemoglobin,Hemoglobina,Hb|Hgb|HGB,",
    ) + "new_analyte,Novo,,mg/dL,other,\n";
    n.insert("reference/analytes.csv".into(), analytes.into_bytes());
    n
}

fn item<'a>(p: &'a hr_core::plan::Plan, path: &str) -> &'a hr_core::plan::Item {
    p.items.iter().find(|i| i.path == path).unwrap()
}

fn read(root: &Path, p: &str) -> String {
    fs::read_to_string(root.join(p)).unwrap()
}

#[test]
fn current_folder_needs_nothing() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let st = status(&root).unwrap();
    assert_eq!(st.from, METHOD_VERSION);
    assert!(!st.needed && !st.newer && !st.schema_outdated);
    assert!(plan_upgrade(&root).unwrap().is_noop());
}

#[test]
fn older_and_newer_versions() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let m = root.join(".health/method.toml");
    let text = read(&root, ".health/method.toml");
    let line = format!("method_version = \"{METHOD_VERSION}\"");
    fs::write(&m, text.replace(&line, "method_version = \"0.0.1\"")).unwrap();
    assert!(status(&root).unwrap().needed);
    fs::write(&m, text.replace(&line, "method_version = \"99.0.0\"")).unwrap();
    let st = status(&root).unwrap();
    assert!(st.newer && !st.needed);
}

/// Schema 1 → 2 (Phase 3 spec R4): a v1 folder whose managed files are
/// current is still offered the upgrade; applying it changes only
/// `.health/`, stamps v2, and the record stays valid.
#[test]
fn schema_v1_folder_is_upgraded_to_v2() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let m = root.join(".health/method.toml");
    let current = format!("schema_version = {SCHEMA_VERSION}");
    let text = read(&root, ".health/method.toml");
    assert!(text.contains(&current));
    fs::write(&m, text.replace(&current, "schema_version = 1")).unwrap();
    let r = root.to_str().unwrap();
    assert_eq!(hr_core::load(r, None).unwrap().schema_version, 1);

    let st = status(&root).unwrap();
    assert!(st.needed && !st.newer && st.schema_outdated);
    let p = plan_upgrade(&root).unwrap();
    assert!(p.is_noop() && p.is_automatic(), "only .health/ changes");
    let applied = apply(&root, &p, None).unwrap();
    assert!(applied.written.is_empty(), "{:?}", applied.written);
    assert_eq!(
        hr_core::load(r, None).unwrap().schema_version,
        SCHEMA_VERSION
    );
    assert_eq!(validate(r, "").unwrap(), vec![]);
    assert!(!status(&root).unwrap().needed);
}

#[test]
fn schema_v2_folder_is_upgraded_to_v3() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let m = root.join(".health/method.toml");
    let current = format!("schema_version = {SCHEMA_VERSION}");
    let text = read(&root, ".health/method.toml");
    fs::write(&m, text.replace(&current, "schema_version = 2")).unwrap();
    // A v2 person has no questions/ folder.
    fs::remove_dir_all(root.join("people/ana/questions")).unwrap();
    let r = root.to_str().unwrap();

    let st = status(&root).unwrap();
    assert!(st.needed && st.schema_outdated);
    let p = plan_upgrade(&root).unwrap();
    assert!(p.is_automatic());
    assert_eq!(p.create_if_absent, vec!["people/ana/questions/.gitkeep"]);
    assert!(
        !p.items.iter().any(|i| i.writes()),
        "only .health/ and the skeleton file"
    );
    apply(&root, &p, None).unwrap();
    assert!(root.join("people/ana/questions/.gitkeep").is_file());
    assert_eq!(
        hr_core::load(r, None).unwrap().schema_version,
        SCHEMA_VERSION
    );
    assert_eq!(validate(r, "").unwrap(), vec![]);
    assert!(!status(&root).unwrap().needed);
}

/// 3 → 4 creates no person file (health summary spec R2).
#[test]
fn schema_v3_folder_is_upgraded_to_v4() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let m = root.join(".health/method.toml");
    let current = format!("schema_version = {SCHEMA_VERSION}");
    let text = read(&root, ".health/method.toml");
    fs::write(&m, text.replace(&current, "schema_version = 3")).unwrap();
    let r = root.to_str().unwrap();

    let st = status(&root).unwrap();
    assert!(st.needed && st.schema_outdated);
    let p = plan_upgrade(&root).unwrap();
    assert!(p.is_noop() && p.is_automatic(), "only .health/ changes");
    assert!(p.create_if_absent.is_empty(), "{:?}", p.create_if_absent);
    let applied = apply(&root, &p, None).unwrap();
    assert!(applied.written.is_empty(), "{:?}", applied.written);
    assert_eq!(hr_core::load(r, None).unwrap().schema_version, 4);
    assert_eq!(validate(r, "").unwrap(), vec![]);
    assert!(!status(&root).unwrap().needed);
}

#[test]
fn config_edited_outside_the_app_is_detected() {
    let t = TempDir::new();
    let (root, _) = installed(&t);
    let c = root.join(".health/config.toml");
    let text = read(&root, ".health/config.toml").replace("\"lay\"", "\"health-professional\"");
    fs::write(c, text).unwrap();
    assert!(status(&root).unwrap().needed);
}

#[test]
fn untouched_folder_is_automatic() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    assert!(p.is_automatic());
    // C = B ≠ N for every changed file, reference CSV included.
    for f in ["AGENTS.md", "templates/visit.md", "reference/analytes.csv"] {
        assert_eq!(item(&p, f).action, Action::Replace, "{f}");
    }
    assert_eq!(item(&p, "README.md").action, Action::Unchanged);
}

#[test]
fn every_table_row() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    // B = N ≠ C: README edited, method unchanged.
    fs::write(root.join("README.md"), "meu guia\n").unwrap();
    // All differ, clean merge: user appends to AGENTS.md, N changes line 1.
    let agents = read(&root, "AGENTS.md") + "\n## Minhas regras\n";
    fs::write(root.join("AGENTS.md"), &agents).unwrap();
    // All differ, conflict: both append to the end of the visit template.
    let visit = read(&root, "templates/visit.md") + "\n## Meu campo\n";
    fs::write(root.join("templates/visit.md"), &visit).unwrap();
    // C missing: the lab template deleted.
    fs::remove_file(root.join("templates/lab.md")).unwrap();
    // C = N: CLAUDE.md untouched and unchanged by N.
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    assert_eq!(item(&p, "README.md").action, Action::KeepUser);
    assert_eq!(item(&p, "CLAUDE.md").action, Action::Unchanged);
    let m = item(&p, "AGENTS.md");
    assert_eq!(m.action, Action::Merge);
    assert!(m.proposed.contains("(v2)") && m.proposed.contains("Minhas regras"));
    let c = item(&p, "templates/visit.md");
    assert_eq!((c.action, c.choice), (Action::Conflict, Choice::KeepMine));
    assert_eq!(item(&p, "templates/lab.md").action, Action::Restore);
    assert!(!p.is_automatic());
}

#[test]
fn reference_rows_merge_by_id() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let path = root.join("reference/analytes.csv");
    let text = read(&root, "reference/analytes.csv").replace(
        "hematocrit,Hematócrito,Ht|Hct,",
        "hematocrit,Hematócrito (meu),Ht|Hct,",
    ) + "my_analyte,Meu,,U/L,other,\n";
    fs::write(&path, text).unwrap();
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    let it = item(&p, "reference/analytes.csv");
    assert_eq!(it.action, Action::MergeRows);
    assert!(!it.needs_review());
    let merged = &it.proposed;
    assert!(
        merged.contains("hemoglobin,Hemoglobina,Hb|Hgb|HGB,"),
        "unchanged row takes new"
    );
    assert!(merged.contains("Hematócrito (meu)"), "user row kept");
    assert!(merged.contains("my_analyte,Meu"), "user id kept");
    assert!(
        merged.ends_with("new_analyte,Novo,,mg/dL,other,\n"),
        "new id appended"
    );
    apply(&root, &p, None).unwrap();
    assert_eq!(&read(&root, "reference/analytes.csv"), merged);
    assert_eq!(validate(root.to_str().unwrap(), "").unwrap(), vec![]);
}

#[test]
fn apply_happy_path() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let agents = read(&root, "AGENTS.md") + "\n## Minhas regras\n";
    fs::write(root.join("AGENTS.md"), &agents).unwrap();
    let visit = read(&root, "templates/visit.md") + "\n## Meu campo\n";
    fs::write(root.join("templates/visit.md"), &visit).unwrap();
    let n = next(&config);
    let p = plan_upgrade_to(&root, n.clone()).unwrap();
    let applied = apply(&root, &p, None).unwrap();
    // Merge written; conflict kept with N next to it; backups exist.
    assert!(read(&root, "AGENTS.md").contains("(v2)"));
    assert_eq!(read(&root, "templates/visit.md"), visit);
    assert_eq!(
        applied.new_files,
        vec!["templates/visit.md.new".to_string()]
    );
    assert_eq!(
        read(&root, "templates/visit.md.new"),
        s(&n, "templates/visit.md")
    );
    let backup = root.join(applied.backup.unwrap());
    assert_eq!(
        fs::read_to_string(backup.join("AGENTS.md")).unwrap(),
        agents
    );
    assert!(backup.join(".health/method.toml").is_file());
    // The base is N, so the same plan is now a no-op.
    assert_eq!(
        read(&root, ".health/base/templates/visit.md"),
        s(&n, "templates/visit.md")
    );
    assert!(plan_upgrade_to(&root, n).unwrap().is_noop());
}

#[test]
fn take_new_backs_up_mine() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let visit = read(&root, "templates/visit.md") + "\n## Meu campo\n";
    fs::write(root.join("templates/visit.md"), &visit).unwrap();
    let n = next(&config);
    let mut p = plan_upgrade_to(&root, n.clone()).unwrap();
    p.items
        .iter_mut()
        .find(|i| i.path == "templates/visit.md")
        .unwrap()
        .choice = Choice::TakeNew;
    let applied = apply(&root, &p, None).unwrap();
    assert_eq!(
        read(&root, "templates/visit.md"),
        s(&n, "templates/visit.md")
    );
    let backup = root.join(applied.backup.unwrap());
    assert_eq!(
        fs::read_to_string(backup.join("templates/visit.md")).unwrap(),
        visit
    );
}

#[test]
fn kept_deletion_is_recorded_and_not_offered_again() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    fs::remove_file(root.join("templates/lab.md")).unwrap();
    let mut p = plan_upgrade_to(&root, next(&config)).unwrap();
    p.items
        .iter_mut()
        .find(|i| i.path == "templates/lab.md")
        .unwrap()
        .choice = Choice::KeepDeleted;
    apply(&root, &p, None).unwrap();
    assert!(!root.join("templates/lab.md").exists());
    assert_eq!(
        manifest_deleted(&root),
        vec!["templates/lab.md".to_string()]
    );
    let again = plan_upgrade_to(&root, next(&config)).unwrap();
    assert_eq!(item(&again, "templates/lab.md").action, Action::Deleted);
    assert!(again.is_automatic());
    // Restored by hand: it leaves the deleted list on the next apply.
    fs::write(root.join("templates/lab.md"), "meu\n").unwrap();
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    apply(&root, &p, None).unwrap();
    assert!(manifest_deleted(&root).is_empty());
}

#[test]
fn validator_is_always_replaced() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let old = root.join(".health/bin/fake-old");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    let bin = t.path().join("validator-v2");
    fs::write(&bin, b"v2").unwrap();
    let dest = hr_core::plan::validator_path(&root);
    fs::write(&dest, b"v1-edited").unwrap();
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    apply(&root, &p, Some(&bin)).unwrap();
    assert_eq!(fs::read(dest).unwrap(), b"v2");
}

#[test]
fn changed_file_after_preview_aborts() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let p = plan_upgrade_to(&root, next(&config)).unwrap();
    fs::write(root.join("templates/visit.md"), "editado no meio\n").unwrap();
    let before = read(&root, "AGENTS.md");
    assert!(matches!(apply(&root, &p, None), Err(Error::Stale(f)) if f == "templates/visit.md"));
    assert_eq!(read(&root, "AGENTS.md"), before, "nothing written");
    assert!(!root.join(".health/backups").exists());
}

#[test]
fn interrupted_apply_recovers_on_next_plan() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    let agents = read(&root, "AGENTS.md") + "\n## Minhas regras\n";
    fs::write(root.join("AGENTS.md"), &agents).unwrap();
    let n = next(&config);
    // Simulate a kill after the writes and before the manifest: keep the
    // old base and method.toml.
    let base = root.join(".health/base");
    let saved = t.path().join("saved-base");
    fs::rename(&base, &saved).unwrap();
    fs::create_dir_all(&base).unwrap();
    let method = read(&root, ".health/method.toml");
    common_copy(&saved, &base);
    let p = plan_upgrade_to(&root, n.clone()).unwrap();
    apply(&root, &p, None).unwrap();
    let written = read(&root, "AGENTS.md");
    fs::remove_dir_all(&base).unwrap();
    fs::rename(&saved, &base).unwrap();
    fs::write(root.join(".health/method.toml"), &method).unwrap();
    // Reopening plans again: every written file is already N or merged, so
    // the plan needs no review and applying it changes no user file.
    let again = plan_upgrade_to(&root, n.clone()).unwrap();
    assert!(
        again.is_automatic(),
        "{:?}",
        again
            .items
            .iter()
            .filter(|i| i.needs_review())
            .map(|i| &i.path)
            .collect::<Vec<_>>()
    );
    apply(&root, &again, None).unwrap();
    assert_eq!(read(&root, "AGENTS.md"), written);
    assert!(plan_upgrade_to(&root, n).unwrap().is_noop());
}

fn common_copy(from: &Path, to: &Path) {
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            fs::create_dir_all(&dest).unwrap();
            common_copy(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

// ---------------------------------------- from app 0.6.0 (method 0.1.0)

const SKILLS: usize = 9;

/// A record as app 0.6.0 left it: `AGENTS.md` and `README.md` of that
/// version, method stamp 0.1.0, no skills on disk or in the base.
fn record_v0_6_0(t: &TempDir) -> PathBuf {
    let (root, _) = installed(t);
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/method-v0.6.0");
    for f in ["AGENTS.md", "README.md"] {
        for to in [root.join(f), root.join(".health/base").join(f)] {
            fs::copy(old.join(f), to).unwrap();
        }
    }
    fs::remove_dir_all(root.join(".agents")).unwrap();
    fs::remove_dir_all(root.join(".health/base/.agents")).unwrap();
    let text = read(&root, ".health/method.toml");
    let mut m: hr_core::method::MethodManifest = toml::from_str(&text).unwrap();
    m.method_version = "0.1.0".into();
    m.app_version = "0.1.0".into();
    m.files.retain(|e| !e.path.starts_with(".agents/"));
    fs::write(root.join(".health/method.toml"), m.to_toml()).unwrap();
    root
}

#[test]
fn v0_6_0_record_receives_the_skills() {
    let t = TempDir::new();
    let root = record_v0_6_0(&t);
    let st = status(&root).unwrap();
    assert!(st.needed && !st.schema_outdated);
    assert_eq!(
        (st.from.as_str(), st.to.as_str()),
        ("0.1.0", METHOD_VERSION)
    );
    assert_ne!(st.from, st.to);
    // A skill of the user's own, next to the managed ones.
    let mine = root.join(".agents/skills/mine/SKILL.md");
    fs::create_dir_all(mine.parent().unwrap()).unwrap();
    fs::write(&mine, "minha\n").unwrap();

    let p = plan_upgrade(&root).unwrap();
    assert!(p.is_automatic());
    let created: Vec<&str> = p
        .items
        .iter()
        .filter(|i| i.action == Action::Create)
        .map(|i| i.path.as_str())
        .collect();
    assert_eq!(created.len(), SKILLS, "{created:?}");
    assert!(created.iter().all(|c| c.starts_with(".agents/skills/")));
    assert_eq!(item(&p, "AGENTS.md").action, Action::Replace);
    assert_eq!(item(&p, "README.md").action, Action::Replace);
    apply(&root, &p, None).unwrap();
    assert!(read(&root, "AGENTS.md").contains("## Tasks"));
    assert!(root.join(".agents/skills/next-step/SKILL.md").is_file());
    assert_eq!(fs::read_to_string(&mine).unwrap(), "minha\n");
    assert_eq!(validate(root.to_str().unwrap(), "").unwrap(), vec![]);
    assert!(!status(&root).unwrap().needed);
}

#[test]
fn v0_6_0_record_keeps_user_edits() {
    let t = TempDir::new();
    let root = record_v0_6_0(&t);
    // Rules appended at the end merge with the new text.
    let old = read(&root, "AGENTS.md");
    let appended = old.clone() + "\n## Minhas regras\n\n- Fale devagar.\n";
    fs::write(root.join("AGENTS.md"), &appended).unwrap();
    // A different file already sits at a skill's path.
    let taken = ".agents/skills/interview/SKILL.md";
    fs::create_dir_all(root.join(taken).parent().unwrap()).unwrap();
    fs::write(root.join(taken), "minha entrevista\n").unwrap();
    let p = plan_upgrade(&root).unwrap();
    let a = item(&p, "AGENTS.md");
    assert_eq!(a.action, Action::Merge);
    assert!(a.proposed.contains("## Tasks") && a.proposed.ends_with("- Fale devagar.\n"));
    let c = item(&p, taken);
    assert_eq!((c.action, c.choice), (Action::Conflict, Choice::KeepMine));
    let applied = apply(&root, &p, None).unwrap();
    assert_eq!(read(&root, taken), "minha entrevista\n");
    assert_eq!(applied.new_files, vec![format!("{taken}.new")]);
    assert_eq!(validate(root.to_str().unwrap(), "").unwrap(), vec![]);
}

#[test]
fn v0_6_0_edit_inside_a_moved_section_conflicts() {
    let t = TempDir::new();
    let root = record_v0_6_0(&t);
    let old = read(&root, "AGENTS.md");
    let line = "Ask a few questions at a time.";
    assert!(old.contains(line));
    let edited = old.replace(line, "Ask one question at a time.");
    fs::write(root.join("AGENTS.md"), &edited).unwrap();
    let p = plan_upgrade(&root).unwrap();
    let a = item(&p, "AGENTS.md");
    assert_eq!((a.action, a.choice), (Action::Conflict, Choice::KeepMine));
    let applied = apply(&root, &p, None).unwrap();
    assert_eq!(read(&root, "AGENTS.md"), edited);
    assert!(applied.new_files.contains(&"AGENTS.md.new".to_string()));
    assert_eq!(validate(root.to_str().unwrap(), "").unwrap(), vec![]);
}
