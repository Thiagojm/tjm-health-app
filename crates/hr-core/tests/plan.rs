//! Change plans: adoption of a prototype folder and config changes (spec §4.6).

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::TempDir;
use hr_core::method::{Config, PersonSettings, Profile, write_new_record};
use hr_core::plan::{
    self, Action, Choice, Error, apply, plan_adoption, plan_config_change, read_config,
};
use hr_core::validate;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(
                    p.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(&p).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

/// A prototype-format folder: the prototype's method files plus the valid
/// fixture as `people/`.
fn prototype_copy(t: &TempDir) -> PathBuf {
    let root = t.path().join("record");
    let proto = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../prototype");
    copy_tree(&proto, &root);
    copy_tree(
        &common::valid_fixture().join("people"),
        &root.join("people"),
    );
    root
}

fn adopt_config(root: &Path) -> Config {
    let ids = plan::person_dirs(root).unwrap();
    let mut c = Config::new(&ids[0], "Fulano", Profile::HealthProfessional, true);
    for id in &ids {
        c.people
            .insert(id.clone(), PersonSettings { name: id.clone() });
    }
    c
}

#[test]
fn adoption_keeps_existing_files() {
    let t = TempDir::new();
    let root = prototype_copy(&t);
    let before = snapshot(&root);
    let r = root.to_str().unwrap();
    let violations_before = validate(r, "").unwrap();

    let config = adopt_config(&root);
    let p = plan_adoption(&root, &config).unwrap();
    // Nothing is written by planning.
    assert_eq!(snapshot(&root), before);
    let action = |path: &str| p.items.iter().find(|i| i.path == path).unwrap().action;
    assert_eq!(action("CLAUDE.md"), Action::Conflict);
    assert_eq!(action("AGENTS.md"), Action::Create);
    assert_eq!(action("reference/analytes.csv"), Action::Unchanged);
    assert!(!p.is_automatic());
    let person = plan::person_dirs(&root).unwrap()[0].clone();
    for f in [
        "problems.csv",
        "actions.csv",
        "analyses/.gitkeep",
        "questions/.gitkeep",
    ] {
        assert!(
            p.create_if_absent.contains(&format!("people/{person}/{f}")),
            "{f}"
        );
    }

    let applied = apply(&root, &p, None).unwrap();
    // Every pre-existing file is byte-identical (conflicts default to keep mine).
    let after = snapshot(&root);
    for (path, bytes) in &before {
        assert_eq!(after.get(path), Some(bytes), "{}", path.display());
    }
    assert!(applied.new_files.contains(&"CLAUDE.md.new".to_string()));
    assert!(applied.written.contains(&"AGENTS.md".to_string()));
    assert!(applied.backup.is_none(), "nothing was replaced");
    assert_eq!(validate(r, "").unwrap(), violations_before);
    assert_eq!(read_config(&root).unwrap(), config);
    assert_eq!(
        hr_core::load(r, None).unwrap().schema_version,
        hr_core::SCHEMA_VERSION
    );
}

#[test]
fn adoption_take_new_backs_up() {
    let t = TempDir::new();
    let root = prototype_copy(&t);
    let old = fs::read(root.join("CLAUDE.md")).unwrap();
    let mut p = plan_adoption(&root, &adopt_config(&root)).unwrap();
    for it in &mut p.items {
        if it.path == "CLAUDE.md" {
            it.choice = Choice::TakeNew;
        }
    }
    let applied = apply(&root, &p, None).unwrap();
    let backup = root.join(applied.backup.unwrap()).join("CLAUDE.md");
    assert_eq!(fs::read(backup).unwrap(), old);
    assert!(
        fs::read_to_string(root.join("CLAUDE.md"))
            .unwrap()
            .starts_with("@AGENTS.md")
    );
}

#[test]
fn adoption_appends_missing_reference_ids() {
    let t = TempDir::new();
    let root = prototype_copy(&t);
    let path = root.join("reference/analytes.csv");
    let full = fs::read_to_string(&path).unwrap();
    // Drop the last row and edit another: the edit is kept, the row is appended.
    let mut lines: Vec<&str> = full.lines().collect();
    let dropped = lines.pop().unwrap().to_string();
    lines[1] = "hemoglobin,Hemoglobina (minha),,g/dL,hemograma,718-7";
    let mine = lines.join("\n") + "\n";
    fs::write(&path, &mine).unwrap();
    let p = plan_adoption(&root, &adopt_config(&root)).unwrap();
    let it = p
        .items
        .iter()
        .find(|i| i.path == "reference/analytes.csv")
        .unwrap();
    assert_eq!(it.action, Action::AppendRows);
    assert_eq!(it.proposed, format!("{mine}{dropped}\n"));
}

fn installed(t: &TempDir) -> (PathBuf, Config) {
    let root = t.path().join("record");
    let config = Config::new("ana", "Ana", Profile::Lay, true);
    write_new_record(&root, &config, None).unwrap();
    (root, config)
}

#[test]
fn add_person_is_automatic() {
    let t = TempDir::new();
    let (root, mut config) = installed(&t);
    config
        .people
        .insert("bia".into(), PersonSettings { name: "Bia".into() });
    let p = plan_config_change(&root, &config).unwrap();
    assert!(p.is_automatic());
    let agents = p.items.iter().find(|i| i.path == "AGENTS.md").unwrap();
    assert_eq!(agents.action, Action::Replace);
    assert!(agents.proposed.contains("`bia` (Bia)"));
    assert!(
        p.create_if_absent
            .contains(&"people/bia/timeline.md".to_string())
    );
    let applied = apply(&root, &p, None).unwrap();
    assert!(applied.written.contains(&"AGENTS.md".to_string()));
    assert!(root.join("people/bia/exams/labs/lab-results.csv").is_file());
    assert_eq!(validate(root.to_str().unwrap(), "").unwrap(), vec![]);
    // The base follows, so the next plan is a no-op.
    assert!(plan_config_change(&root, &config).unwrap().is_noop());
}

#[test]
fn profile_change_merges_user_edits() {
    let t = TempDir::new();
    let (root, mut config) = installed(&t);
    let agents = root.join("AGENTS.md");
    let mut text = fs::read_to_string(&agents).unwrap();
    text.push_str("\n## Minhas regras\n\n- Sempre responder em tópicos.\n");
    fs::write(&agents, &text).unwrap();
    config.record.profile = Profile::HealthProfessional;
    let p = plan_config_change(&root, &config).unwrap();
    let it = p.items.iter().find(|i| i.path == "AGENTS.md").unwrap();
    assert_eq!(it.action, Action::Merge);
    assert!(it.proposed.contains("Minhas regras") && it.proposed.contains("health professional"));
    assert!(!p.is_automatic());
    assert!(it.diff().contains("+- The user is a health professional"));
    apply(&root, &p, None).unwrap();
    let now = fs::read_to_string(&agents).unwrap();
    assert!(now.contains("Minhas regras") && now.contains("health professional"));
}

#[test]
fn user_edit_kept_when_method_unchanged() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    fs::write(root.join("README.md"), "meu guia\n").unwrap();
    let p = plan_config_change(&root, &config).unwrap();
    let it = p.items.iter().find(|i| i.path == "README.md").unwrap();
    assert_eq!(it.action, Action::KeepUser);
    assert!(p.is_noop());
}

#[test]
fn deleted_file_is_offered_for_restore() {
    let t = TempDir::new();
    let (root, config) = installed(&t);
    fs::remove_file(root.join("templates/visit.md")).unwrap();
    let mut p = plan_config_change(&root, &config).unwrap();
    let it = p
        .items
        .iter_mut()
        .find(|i| i.path == "templates/visit.md")
        .unwrap();
    assert_eq!(it.action, Action::Restore);
    it.choice = Choice::KeepDeleted;
    apply(&root, &p, None).unwrap();
    assert!(!root.join("templates/visit.md").exists());
}

#[test]
fn stale_plan_is_refused() {
    let t = TempDir::new();
    let (root, mut config) = installed(&t);
    config.record.git = false;
    let p = plan_config_change(&root, &config).unwrap();
    fs::write(root.join("AGENTS.md"), "edited meanwhile\n").unwrap();
    assert!(matches!(apply(&root, &p, None), Err(Error::Stale(p)) if p == "AGENTS.md"));
    assert!(read_config(&root).unwrap().record.git);
}
