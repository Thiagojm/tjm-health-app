//! Operations: install, adoption, inbox copy, read-only guard, upgrade.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use hr_core::method::{Config, PersonSettings, Profile};
use hr_core::plan::{self, Choice};
use tjm_health_app_lib::ops::{self, FolderKind, Identity};

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let p = std::env::temp_dir().join(format!(
            "hr-app-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Temp(p)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn identity() -> Identity {
    Identity {
        name: "Teste".into(),
        email: "teste@example.invalid".into(),
    }
}

/// Any file stands in for the validator binary here: install only copies it.
fn fake_validator(t: &Temp) -> PathBuf {
    let p = t.0.join("fake-validator");
    fs::write(&p, b"binary").unwrap();
    p
}

fn git_log(root: &Path) -> String {
    let out = std::process::Command::new("git")
        .args(["log", "--format=%s"])
        .current_dir(root)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn git_status(root: &Path) -> String {
    let out = std::process::Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .current_dir(root)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn install_without_git() {
    let t = Temp::new("install-nogit");
    let root = t.0.join("Registro de Saúde");
    assert_eq!(ops::inspect(&root).unwrap().kind, FolderKind::Missing);
    let config = Config::new("ana", "Ana", Profile::Lay, false);
    let bin = fake_validator(&t);
    let report = ops::install(&root, &config, Some(&bin), None).unwrap();
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(fs::read(plan::validator_path(&root)).unwrap(), b"binary");
    assert!(!root.join(".git").exists());
    assert_eq!(
        ops::inspect(&root).unwrap().kind,
        FolderKind::Record {
            schema_version: hr_core::SCHEMA_VERSION,
            read_only: false
        }
    );
    // A second install is refused and nothing is deleted.
    assert!(ops::install(&root, &config, Some(&bin), None).is_err());
    assert!(root.join("AGENTS.md").is_file());
}

#[test]
fn install_with_git() {
    if !ops::git_available() {
        eprintln!("git not installed; skipped");
        return;
    }
    let t = Temp::new("install-git");
    let root = t.0.join("rec");
    let config = Config::new("ana", "Ana", Profile::HealthProfessional, true);
    let bin = fake_validator(&t);
    let report = ops::install(&root, &config, Some(&bin), Some(&identity())).unwrap();
    assert!(
        report.violations.is_empty() && report.warnings.is_empty(),
        "{report:?}"
    );
    assert_eq!(git_log(&root).trim(), "chore: initialize health record");
    // The binary is ignored, so the tree is clean after the commit.
    assert_eq!(git_status(&root), "");
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &to.join(e.file_name()));
        } else {
            fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}

fn prototype_copy(t: &Temp) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = t.0.join("proto");
    copy_tree(&repo.join("prototype"), &root);
    copy_tree(
        &repo.join("crates/hr-core/tests/fixtures/valid/people"),
        &root.join("people"),
    );
    root
}

#[test]
fn adopt_existing_git_repo_commits_only_app_files() {
    if !ops::git_available() {
        eprintln!("git not installed; skipped");
        return;
    }
    let t = Temp::new("adopt");
    let root = prototype_copy(&t);
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap()
    };
    git(&["init", "-q"]);
    git(&["config", "user.name", "Teste"]);
    git(&["config", "user.email", "teste@example.invalid"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "initial"]);
    // An unrelated uncommitted edit by the user must stay out of the app commit.
    fs::write(root.join("people/notes.txt"), "rascunho").unwrap();

    let FolderKind::Adoptable { people, git_repo } = ops::inspect(&root).unwrap().kind else {
        panic!("not adoptable");
    };
    assert!(git_repo);
    let mut config = Config::new(&people[0], "Fulano", Profile::Lay, true);
    for id in &people {
        config
            .people
            .insert(id.clone(), PersonSettings { name: id.clone() });
    }
    let violations_before = hr_core::validate(root.to_str().unwrap(), "").unwrap();
    let mut p = plan::plan_adoption(&root, &config).unwrap();
    ops::set_choices(
        &mut p,
        &HashMap::from([("README.md".to_string(), Choice::TakeNew)]),
    );
    let report = ops::apply_plan(&root, &p, Some(&fake_validator(&t)), None).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let violations_after: Vec<String> = violations_before.iter().map(|v| v.to_string()).collect();
    assert_eq!(report.violations, violations_after);
    assert!(report.backup.is_some());
    assert_eq!(
        git_log(&root),
        "chore: adopt health record method\ninitial\n"
    );
    let status = git_status(&root);
    // Left uncommitted: the user's note and the .new files for the agent.
    assert!(
        status.contains("people/notes.txt") && status.contains("CLAUDE.md.new"),
        "{status}"
    );
    assert!(
        !status.contains("AGENTS.md\n") && !status.contains(".health/config.toml"),
        "{status}"
    );
}

#[test]
fn inbox_copy() {
    let t = Temp::new("inbox");
    let root = t.0.join("rec");
    ops::install(
        &root,
        &Config::new("ana", "Ana", Profile::Lay, false),
        None,
        None,
    )
    .unwrap();
    let src_dir = t.0.join("downloads");
    fs::create_dir_all(&src_dir).unwrap();
    let pdf = src_dir.join("laudo.pdf");
    fs::write(&pdf, b"%PDF-1.4 conteudo").unwrap();
    let noext = src_dir.join("LEIAME");
    fs::write(&noext, b"x").unwrap();

    let sources = vec![
        pdf.clone(),
        pdf.clone(),
        noext.clone(),
        noext.clone(),
        src_dir.clone(),
    ];
    let r = ops::copy_to_inbox(&root, &sources).unwrap();
    let names: Vec<Option<&str>> = r.iter().map(|c| c.name.as_deref()).collect();
    assert_eq!(
        names,
        [
            Some("laudo.pdf"),
            Some("laudo (2).pdf"),
            Some("LEIAME"),
            Some("LEIAME (2)"),
            None
        ]
    );
    assert!(r[4].error.is_some());
    // Sources are untouched; copies are identical.
    assert_eq!(fs::read(&pdf).unwrap(), b"%PDF-1.4 conteudo");
    assert_eq!(
        fs::read(root.join("inbox/laudo (2).pdf")).unwrap(),
        b"%PDF-1.4 conteudo"
    );
    // Hidden files and folders do not count as waiting files.
    fs::write(root.join("inbox/.oculto"), "x").unwrap();
    fs::create_dir_all(root.join("inbox/pasta")).unwrap();
    let info = ops::record_info(&root).unwrap();
    assert_eq!(
        info.inbox_files,
        ["LEIAME", "LEIAME (2)", "laudo (2).pdf", "laudo.pdf"]
    );
    assert_eq!(info.inbox_count, 4);
}

#[test]
fn newer_schema_is_read_only() {
    let t = Temp::new("readonly");
    let root = t.0.join("rec");
    ops::install(
        &root,
        &Config::new("ana", "Ana", Profile::Lay, false),
        None,
        None,
    )
    .unwrap();
    let m = root.join(".health/method.toml");
    let text = fs::read_to_string(&m).unwrap().replace(
        &format!("schema_version = {}", hr_core::SCHEMA_VERSION),
        "schema_version = 99",
    );
    fs::write(&m, text).unwrap();

    assert_eq!(
        ops::inspect(&root).unwrap().kind,
        FolderKind::Record {
            schema_version: 99,
            read_only: true
        }
    );
    let info = ops::record_info(&root).unwrap();
    assert!(info.read_only && info.read_only_reason.unwrap().contains("newer"));
    let src = t.0.join("a.pdf");
    fs::write(&src, b"x").unwrap();
    assert!(ops::copy_to_inbox(&root, &[src]).is_err());
    assert!(fs::read_dir(root.join("inbox")).unwrap().next().is_none());
    assert_eq!(
        ops::plan_add_person(&root, "bia", "Bia").unwrap_err().code,
        "record.read_only"
    );
    assert!(ops::plan_settings(&root, Profile::HealthProfessional, false, "pt-BR", "BR").is_err());
    let fake = fake_validator(&t);
    assert!(ops::refresh_validator(&root, Some(&fake)).is_err());
}

#[test]
fn add_person_and_settings() {
    let t = Temp::new("person");
    let root = t.0.join("rec");
    ops::install(
        &root,
        &Config::new("ana", "Ana", Profile::Lay, false),
        None,
        None,
    )
    .unwrap();
    let bad = ops::plan_add_person(&root, "Ana Maria", "x").unwrap_err();
    assert_eq!(
        (bad.code, bad.params["id"].as_str()),
        ("person.invalid_id", "Ana Maria")
    );
    let dup = ops::plan_add_person(&root, "ana", "Ana 2").unwrap_err();
    assert_eq!(
        (dup.code, dup.params["id"].as_str()),
        ("person.exists", "ana")
    );
    assert_eq!(dup.message, "já existe uma pessoa com o id \"ana\"");
    let p = ops::plan_add_person(&root, "bia", "Bia").unwrap();
    assert!(ops::view(&p).automatic);
    let report = ops::apply_plan(&root, &p, None, None).unwrap();
    assert!(report.violations.is_empty());
    let info = ops::record_info(&root).unwrap();
    let names: Vec<&str> = info.people.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Ana", "Bia"]);
    // Two people: the request says whose it is.
    let prompts = ops::prompts(&root, info.config.as_ref().unwrap(), "bia").unwrap();
    assert_eq!(prompts[2].text, "importe meus exames (Bia)");

    let p = ops::plan_settings(&root, Profile::HealthProfessional, false, "pt-BR", "BR").unwrap();
    let v = ops::view(&p);
    assert!(v.automatic && !v.noop);
    assert!(
        v.items
            .iter()
            .any(|i| i.path == "AGENTS.md" && i.diff_apply.contains("health professional"))
    );
    ops::apply_plan(&root, &p, None, None).unwrap();
    assert_eq!(
        plan::read_config(&root).unwrap().record.profile,
        Profile::HealthProfessional
    );
}

/// An English record (roadmap phase 4 R16): English method files, point
/// decimals, validates clean.
#[test]
fn install_english_record() {
    let t = Temp::new("install-en");
    let root = t.0.join("Health record");
    let config = Config::new("ana", "Ana", Profile::Lay, false).with_locale("en", "US");
    let report = ops::install(&root, &config, None, None).unwrap();
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    let read = |rel: &str| fs::read_to_string(root.join(rel)).unwrap();
    assert!(read("AGENTS.md").contains("Converse with the user in English (en)"));
    assert!(read("AGENTS.md").contains("`6,420` → `6420`"));
    assert!(read("templates/imaging.md").contains("## Conclusion"));
    assert_eq!(
        read("README.md"),
        include_str!("../../../method/locales/en/README.md")
    );
    let toml = read(".health/config.toml");
    assert!(toml.contains("language = \"en\"") && toml.contains("point-decimal"));
    let text = |config: &Config| ops::prompts(&root, config, "ana").unwrap()[2].text.clone();
    assert_eq!(text(&config), "import my exams");
    // A second person folder made by hand counts, though the config lacks it.
    fs::create_dir_all(root.join("people/bia")).unwrap();
    assert_eq!(text(&config), "import my exams (Ana)");
    assert_eq!(
        ops::check_locale("fr", "BR").unwrap_err().code,
        "app.bad_language"
    );
    assert_eq!(
        ops::check_locale("en", "XX").unwrap_err().code,
        "record.bad_country"
    );
}

/// pt-BR → en regenerates the managed files only; the people's files keep
/// their language (R17).
#[test]
fn settings_change_record_language() {
    let t = Temp::new("lang");
    let root = t.0.join("rec");
    ops::install(
        &root,
        &Config::new("ana", "Ana", Profile::Lay, false),
        None,
        None,
    )
    .unwrap();
    let person_before = fs::read(root.join("people/ana/01-personal-data.md")).unwrap();
    let p = ops::plan_settings(&root, Profile::Lay, false, "en", "US").unwrap();
    let v = ops::view(&p);
    assert!(!v.noop);
    assert!(v.items.iter().all(|i| !i.path.starts_with("people/")));
    assert!(v.items.iter().any(|i| i.path == "AGENTS.md"));
    assert!(v.items.iter().any(|i| i.path == "templates/imaging.md"));
    let skills = |root: &Path| -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(root.join(".agents/skills"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let before = skills(&root);
    assert_eq!(before.len(), 9);
    let report = ops::apply_plan(&root, &p, None, None).unwrap();
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    let config = plan::read_config(&root).unwrap();
    assert_eq!(
        (
            config.record.language.as_str(),
            config.record.country.as_str()
        ),
        ("en", "US")
    );
    assert_eq!(
        config.record.number_format,
        hr_core::method::NumberFormat::PointDecimal
    );
    assert_eq!(
        fs::read(root.join("people/ana/01-personal-data.md")).unwrap(),
        person_before
    );
    // The skills change in place: same folders, English requests.
    assert_eq!(skills(&root), before);
    let skill = fs::read_to_string(root.join(".agents/skills/import-exams/SKILL.md")).unwrap();
    assert!(skill.contains("import my exams") && !skill.contains("importe meus exames"));
    assert!(ops::plan_settings(&root, Profile::Lay, false, "xx", "US").is_err());
}

#[test]
fn sync_folders_are_flagged() {
    for p in [
        "C:/Users/a/OneDrive - Empresa/rec",
        "/home/a/Dropbox/rec",
        "G:/My Drive/rec",
        "/Users/a/Library/Mobile Documents/rec",
    ] {
        assert!(ops::is_sync_folder(Path::new(p)), "{p}");
    }
    assert!(!ops::is_sync_folder(Path::new("D:/Saude/rec")));
}

/// Installs a record, then makes it look written by method 0.0.1 whose
/// README differed from this build's (C = B ≠ N), with an unrelated
/// uncommitted edit that the upgrade commit must leave alone.
fn older_record(t: &Temp, git: bool) -> PathBuf {
    let root = t.0.join("rec");
    let id = git.then(identity);
    ops::install(
        &root,
        &Config::new("ana", "Ana", Profile::Lay, git),
        None,
        id.as_ref(),
    )
    .unwrap();
    for p in ["README.md", ".health/base/README.md"] {
        fs::write(root.join(p), "old readme\n").unwrap();
    }
    let m = root.join(".health/method.toml");
    let text = fs::read_to_string(&m).unwrap().replace(
        &format!("method_version = \"{}\"", hr_core::method::METHOD_VERSION),
        "method_version = \"0.0.1\"",
    );
    fs::write(&m, text).unwrap();
    if git {
        let out = std::process::Command::new("git")
            .args(["commit", "-qam", "older"])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(out.status.success());
    }
    fs::write(root.join("people/ana/timeline.md"), "# minha edição\n").unwrap();
    root
}

#[test]
fn upgrade_without_git() {
    let t = Temp::new("upgrade-nogit");
    let root = older_record(&t, false);
    let info = ops::record_info(&root).unwrap();
    let st = info.upgrade.unwrap();
    assert!(st.needed && st.from == "0.0.1");
    let p = ops::plan_upgrade(&root).unwrap();
    let v = ops::view(&p);
    assert!(v.automatic && !v.noop);
    let report = ops::apply_plan(&root, &p, None, None).unwrap();
    assert!(
        report.violations.is_empty() && report.warnings.is_empty(),
        "{report:?}"
    );
    assert!(report.backup.is_some());
    assert_ne!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "old readme\n"
    );
    assert!(!ops::record_info(&root).unwrap().upgrade.unwrap().needed);
}

#[test]
fn upgrade_with_git_commits_only_changed_paths() {
    if !ops::git_available() {
        eprintln!("git not installed; skipped");
        return;
    }
    let t = Temp::new("upgrade-git");
    let root = older_record(&t, true);
    let p = ops::plan_upgrade(&root).unwrap();
    let report = ops::apply_plan(&root, &p, None, Some(&identity())).unwrap();
    assert!(report.warnings.is_empty(), "{report:?}");
    assert_eq!(
        git_log(&root).lines().next().unwrap(),
        format!("chore: method 0.0.1 -> {}", hr_core::method::METHOD_VERSION)
    );
    // Only the user's own edit is left uncommitted.
    assert_eq!(git_status(&root).trim(), "M people/ana/timeline.md");
}

/// Simpler navigation spec R10: the method version is the app version, so a
/// release that forgets `hr-core` fails here.
#[test]
fn method_version_is_the_app_version() {
    let json = |text: &str| -> String {
        serde_json::from_str::<serde_json::Value>(text).unwrap()["version"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let v = hr_core::method::METHOD_VERSION;
    assert_eq!(json(include_str!("../tauri.conf.json")), v);
    assert_eq!(json(include_str!("../../package.json")), v);
    assert_eq!(env!("CARGO_PKG_VERSION"), v);
}

/// With git on, upgrading a record without skills commits exactly the
/// planned paths, the nine skills included.
#[test]
fn upgrade_with_git_commits_the_skills() {
    if !ops::git_available() {
        eprintln!("git not installed; skipped");
        return;
    }
    let t = Temp::new("upgrade-skills");
    let root = older_record(&t, true);
    fs::remove_dir_all(root.join(".agents")).unwrap();
    fs::remove_dir_all(root.join(".health/base/.agents")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    git(&["add", "-A", ".agents", ".health"]);
    git(&["commit", "-qm", "no skills"]);
    let p = ops::plan_upgrade(&root).unwrap();
    let report = ops::apply_plan(&root, &p, None, Some(&identity())).unwrap();
    assert!(report.warnings.is_empty(), "{report:?}");
    let changed = git(&["show", "--name-only", "--format=", "HEAD"]);
    let skills = changed
        .lines()
        .filter(|l| l.starts_with(".agents/skills/"))
        .count();
    assert_eq!(skills, 9, "{changed}");
    assert!(
        changed
            .lines()
            .all(|l| l.starts_with(".agents/") || l.starts_with(".health/") || l == "README.md"),
        "{changed}"
    );
}
