//! Method generation (spec §4.5) and the install it feeds.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::TempDir;
use hr_core::method::{
    Config, DEMO_PERSON_ID, LANGUAGES, LabelKind, MethodManifest, NumberFormat, Profile,
    demo_person, demo_person_name, generate, labels_en, scaffold_person, sha256_hex,
    write_files_under, write_new_record,
};
use hr_core::validate;

fn method_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../method")
}

/// The pt-BR cases (golden names without a prefix).
fn cases() -> Vec<(String, Config)> {
    cases_for("pt-BR")
}

/// Every profile × git case of `language`; English cases are prefixed `en-`.
fn cases_for(language: &str) -> Vec<(String, Config)> {
    let prefix = if language == "pt-BR" { "" } else { "en-" };
    let country = if language == "pt-BR" { "BR" } else { "US" };
    let mut out = vec![];
    for (pname, profile) in [
        ("lay", Profile::Lay),
        ("health-professional", Profile::HealthProfessional),
    ] {
        for git in [true, false] {
            let name = format!("{prefix}{pname}-{}", if git { "git" } else { "no-git" });
            let config = Config::new("ana", "Ana", profile, git).with_locale(language, country);
            out.push((name, config));
        }
    }
    out
}

/// AGENTS.md is the only managed file that depends on the profile and git
/// choices; it is compared with `tests/golden/<case>/AGENTS.md`. Set
/// `UPDATE_GOLDEN=1` to rewrite the golden files after a deliberate change.
#[test]
fn agents_md_golden() {
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    for (name, config) in cases().into_iter().chain(cases_for("en")) {
        let files = generate(&config).unwrap();
        let got = String::from_utf8(files["AGENTS.md"].clone()).unwrap();
        let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden")
            .join(&name)
            .join("AGENTS.md");
        if update {
            fs::create_dir_all(golden.parent().unwrap()).unwrap();
            fs::write(&golden, &got).unwrap();
        }
        let want = fs::read_to_string(&golden)
            .unwrap_or_else(|e| panic!("{name}: {e}; run with UPDATE_GOLDEN=1"));
        assert_eq!(got, want, "{name}: AGENTS.md differs from its golden file");
    }
}

#[test]
fn agents_md_choices() {
    let cs = cases();
    let text =
        |i: usize| String::from_utf8(generate(&cs[i].1).unwrap()["AGENTS.md"].clone()).unwrap();
    let (lay_git, lay_nogit, hp_git) = (text(0), text(1), text(2));
    assert!(lay_git.contains("Never suggest starting, stopping, or changing a medication"));
    assert!(!hp_git.contains("Never suggest starting"));
    assert!(hp_git.contains("The user is a health professional"));
    assert!(lay_git.contains("## Saving changes (git)") && !lay_git.contains("(no git)"));
    assert!(lay_nogit.contains("## Saving changes (no git)") && !lay_nogit.contains("commit."));
    assert!(lay_git.contains("`exams(ana): lab 2026-11-15 check-up`"));
    for t in [&lay_git, &lay_nogit, &hp_git] {
        assert!(t.contains("Converse with the user in Brazilian Portuguese (pt-BR)"));
        assert!(t.contains("People in this record: `ana` (Ana)."));
        assert!(
            t.contains("./.health/bin/hr-validate.exe") && t.contains("./.health/bin/hr-validate`")
        );
        assert!(t.contains("## Number format") && t.contains("`13,5` → `13.5`"));
        assert!(!t.contains("{{") && !t.contains("go run"));
    }
}

#[test]
fn english_locale() {
    let cs = cases_for("en");
    let config = &cs[0].1;
    assert_eq!(config.record.number_format, NumberFormat::PointDecimal);
    let files = generate(config).unwrap();
    assert_eq!(files, generate(config).unwrap());
    let agents = String::from_utf8(files["AGENTS.md"].clone()).unwrap();
    assert!(agents.contains("Converse with the user in English (en)"));
    assert!(agents.contains("`6,420` → `6420`") && !agents.contains("`13,5`"));
    let src = |rel: &str| fs::read(method_dir().join(rel)).unwrap();
    assert_eq!(files["README.md"], src("locales/en/README.md"));
    assert_eq!(files[".health/docs/format.md"], src("locales/en/format.md"));
    assert_eq!(
        files["templates/imaging.md"],
        src("locales/en/templates/imaging.md")
    );
    // Same file set as pt-BR: only the language of the content differs.
    let pt = generate(&cases()[0].1).unwrap();
    assert!(files.keys().eq(pt.keys()));
    // The record language follows the config; the pt-BR config is untouched.
    assert_eq!(
        cases()[0].1.record.number_format,
        NumberFormat::CommaDecimal
    );
}

/// The English labels cover every shipped reference id and stay out of records.
#[test]
fn english_labels_cover_reference_and_are_ui_only() {
    let labels = labels_en();
    let ids = |file: &str| -> Vec<String> {
        fs::read_to_string(method_dir().join("reference").join(file))
            .unwrap()
            .lines()
            .skip(1)
            .filter(|l| !l.is_empty())
            .map(|l| l.split(',').next().unwrap().to_string())
            .collect()
    };
    let analytes = ids("analytes.csv");
    let metrics = ids("metrics.csv");
    for id in &analytes {
        assert!(
            labels.contains_key(&(LabelKind::Analyte, id.clone())),
            "{id}"
        );
    }
    for id in &metrics {
        assert!(
            labels.contains_key(&(LabelKind::Metric, id.clone())),
            "{id}"
        );
    }
    assert_eq!(labels.len(), analytes.len() + metrics.len());
    assert!(labels.values().all(|l| !l.is_empty()));
    assert_eq!(
        labels[&(LabelKind::Analyte, "hemoglobin".into())],
        "Hemoglobin"
    );
    for language in LANGUAGES {
        let (_, config) = &cases_for(language)[0];
        let files = generate(config).unwrap();
        assert!(!files.contains_key("reference/labels-en.csv"), "{language}");
    }
}

#[test]
fn generate_is_deterministic_and_complete() {
    let config = &cases()[0].1;
    let a = generate(config).unwrap();
    assert_eq!(a, generate(config).unwrap());
    let paths: Vec<&str> = a.keys().map(String::as_str).collect();
    for p in [
        ".gitattributes",
        ".gitignore",
        ".health/docs/format.md",
        "AGENTS.md",
        "CLAUDE.md",
        "README.md",
        "reference/analytes.csv",
        "reference/metrics.csv",
        "templates/analysis.md",
        "templates/lab.md",
        "templates/person/actions.csv",
        "templates/person/analyses/.gitkeep",
        "templates/person/questions/.gitkeep",
        "templates/question.md",
        "templates/person/problems.csv",
    ] {
        assert!(paths.contains(&p), "missing {p}");
    }
    assert_eq!(
        a["CLAUDE.md"],
        b"@AGENTS.md\n\nAll rules are in AGENTS.md.\n"
    );
    // Files copied verbatim from method/.
    let src = |rel: &str| fs::read(method_dir().join(rel)).unwrap();
    assert_eq!(a["README.md"], src("locales/pt-BR/README.md"));
    assert_eq!(a[".health/docs/format.md"], src("locales/pt-BR/format.md"));
    assert_eq!(a["reference/analytes.csv"], src("reference/analytes.csv"));
    assert_eq!(
        a["templates/visit.md"],
        src("locales/pt-BR/templates/visit.md")
    );
    assert_eq!(a[".gitignore"], src("root/gitignore"));
    // Every embedded template is installed.
    let n_templates = walk(&method_dir().join("locales/pt-BR/templates")).len();
    assert_eq!(
        paths.iter().filter(|p| p.starts_with("templates/")).count(),
        n_templates
    );
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[test]
fn number_format_selects_locale_block() {
    let mut config = cases()[0].1.clone();
    config.record.number_format = NumberFormat::PointDecimal;
    let t = String::from_utf8(generate(&config).unwrap()["AGENTS.md"].clone()).unwrap();
    assert!(t.contains("`6,420` → `6420`") && !t.contains("`13,5`"));
}

#[test]
fn unsupported_language_and_bad_person_id() {
    let mut config = cases()[0].1.clone();
    config.record.language = "xx".into();
    assert!(generate(&config).is_err());
    let config = cases()[0].1.clone();
    assert!(scaffold_person(&config, "Ana").is_err());
    assert!(scaffold_person(&config, "").is_err());
    let skel = scaffold_person(&config, "joao-pedro").unwrap();
    assert!(skel.contains_key("people/joao-pedro/problems.csv"));
    assert!(skel.contains_key("people/joao-pedro/exams/labs/lab-results.csv"));
    assert!(skel.keys().all(|k| k.starts_with("people/joao-pedro/")));
}

#[test]
fn config_and_manifest_round_trip() {
    let config = &cases()[1].1;
    let text = config.to_toml();
    assert!(
        text.contains("profile = \"lay\"") && text.contains("number_format = \"comma-decimal\"")
    );
    assert!(text.contains("[people.ana]") && text.contains("git = false"));
    assert_eq!(&Config::from_toml(&text).unwrap(), config);

    let files = generate(config).unwrap();
    let m = MethodManifest::new(&files);
    assert_eq!(m.files.len(), files.len());
    let agents = m.files.iter().find(|e| e.path == "AGENTS.md").unwrap();
    assert_eq!(agents.sha256, sha256_hex(&files["AGENTS.md"]));
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let back: MethodManifest = toml::from_str(&m.to_toml()).unwrap();
    assert_eq!(back, m);
}

/// Step 5 acceptance: a freshly scaffolded folder has 0 violations.
#[test]
fn new_record_validates_clean() {
    for (name, config) in cases().into_iter().chain(cases_for("en")) {
        let t = TempDir::new();
        let root = t.path().join("record");
        write_new_record(&root, &config, None).unwrap();
        let r = root.to_str().unwrap();
        assert_eq!(validate(r, "").unwrap(), vec![], "{name}");
        let rec = hr_core::load(r, None).unwrap();
        assert_eq!(rec.schema_version, hr_core::SCHEMA_VERSION);
        assert_eq!(rec.people.len(), 1);
        assert!(root.join("inbox").is_dir());
        assert!(root.join("people/ana/analyses/.gitkeep").is_file());
        assert!(root.join("people/ana/questions/.gitkeep").is_file());
        // .health/base mirrors the managed files.
        for (rel, bytes) in generate(&config).unwrap() {
            assert_eq!(fs::read(root.join(&rel)).unwrap(), bytes, "{rel}");
            assert_eq!(
                fs::read(root.join(".health/base").join(&rel)).unwrap(),
                bytes,
                "base {rel}"
            );
        }
        assert_eq!(
            Config::from_toml(&fs::read_to_string(root.join(".health/config.toml")).unwrap())
                .unwrap(),
            config
        );
        // A second install into the same folder is refused.
        assert!(write_new_record(&root, &config, None).is_err());
    }
}

/// The demo person, copied into a freshly generated record, validates clean
/// and has content for every screen; generation never installs `demo/`.
#[test]
fn demo_record_validates_clean() {
    for language in LANGUAGES {
        demo_validates(language);
    }
}

fn demo_validates(language: &str) {
    let country = if language == "pt-BR" { "BR" } else { "US" };
    let config = Config::new(
        DEMO_PERSON_ID,
        demo_person_name(language),
        Profile::Lay,
        false,
    )
    .with_locale(language, country);
    for (rel, _) in generate(&config).unwrap() {
        assert!(!rel.starts_with("demo/"), "{rel}");
    }
    let t = TempDir::new();
    let root = t.path().join("record");
    write_new_record(&root, &config, None).unwrap();
    let demo = demo_person(language).unwrap();
    assert!(demo.keys().all(|k| k.starts_with("people/demo/")));
    write_files_under(&root, &demo).unwrap();
    let r = root.to_str().unwrap();
    assert_eq!(validate(r, "").unwrap(), vec![], "{language}");

    let rec = hr_core::load(r, None).unwrap();
    let p = &rec.people[0];
    let lab_dates: std::collections::BTreeSet<&str> =
        p.lab_results.rows.iter().map(|r| r.date.as_str()).collect();
    assert!(lab_dates.len() >= 3);
    assert!(p.lab_results.rows.iter().any(|r| !r.flag.is_empty()));
    assert!(!p.measurements.rows.is_empty());
    let kinds = |t: &str| p.events.iter().filter(|e| e.folder_type == t).count();
    assert_eq!(kinds("imaging"), 3);
    assert!(kinds("visit") >= 1 && kinds("analysis") >= 1);
    // Phase 3 (spec §4.3): a stale prevention analysis (older than the newest
    // lab), a fresh specific one, and one open urgent action citing an exam.
    let newest_lab = lab_dates.iter().max().unwrap().to_string();
    let analysis = |kind: &str| {
        p.events
            .iter()
            .find(|e| e.folder_type == "analysis" && e.get("kind") == Some(kind))
            .map(|e| e.get("date").unwrap().to_string())
            .unwrap()
    };
    assert!(analysis("prevention") < newest_lab);
    assert!(analysis("specific") > newest_lab);
    let urgent: Vec<_> = p
        .actions
        .rows
        .iter()
        .filter(|a| a.priority == "urgent")
        .collect();
    assert_eq!(urgent.len(), 1);
    assert!(urgent[0].status == "open" && urgent[0].source.starts_with("exams/"));
    assert!(
        p.actions
            .rows
            .iter()
            .any(|a| a.status == "open" && a.due == "2026-01")
    );
    assert!(p.problems.rows.iter().any(|x| x.kind == "problem"));
    assert!(p.problems.rows.iter().any(|x| x.kind == "finding"));
    // Every person file differs from its skeleton (onboarding shows done).
    let skeleton = scaffold_person(&config, DEMO_PERSON_ID).unwrap();
    for n in 0..=7 {
        let key = skeleton
            .keys()
            .find(|k| k.starts_with(&format!("people/demo/0{n}-")))
            .unwrap();
        assert_ne!(demo.get(key), Some(&skeleton[key]), "{key}");
        assert!(demo.contains_key(key), "{key}");
    }
}

/// The install copies the validator, and running it from the folder root
/// (as the generated rules tell the agent to) reports 0 violations.
#[test]
fn installed_validator_runs_from_root() {
    let t = TempDir::new();
    let root = t.path().join("record");
    let bin = Path::new(env!("CARGO_BIN_EXE_hr-validate"));
    write_new_record(&root, &cases()[0].1, Some(bin)).unwrap();
    let installed = root
        .join(".health/bin")
        .join(hr_core::method::VALIDATOR_NAME);
    let out = std::process::Command::new(&installed)
        .current_dir(&root)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"0 violation(s)\n");
}

#[test]
fn gitignore_excludes_local_only_paths() {
    let files = generate(&cases()[0].1).unwrap();
    let gi = String::from_utf8(files[".gitignore"].clone()).unwrap();
    for line in ["inbox/", ".health/backups/", ".health/bin/"] {
        assert!(gi.lines().any(|l| l == line), "missing {line}");
    }
}

#[test]
fn prompts_are_filled_in() {
    let ps = hr_core::method::prompts("pt-BR", "joao", "João").unwrap();
    let keys: Vec<&str> = ps.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "interview",
            "import_inbox",
            "analysis",
            "question",
            "interview_resume",
            "record_visit",
            "record_measurements",
            "prepare_visit",
            "health_summary",
            "recommend_prevention",
            "recommend_specific",
            "fix_validation",
            "interview_personal",
            "interview_history",
            "interview_family",
            "interview_medications",
            "interview_habits",
        ]
    );
    let groups: Vec<&str> = ps.iter().map(|p| p.group.as_str()).collect();
    assert_eq!(
        groups,
        [
            "start",
            "start",
            "start",
            "routine",
            "routine",
            "routine",
            "routine",
            "routine",
            "routine",
            "routine",
            "routine",
            "maintenance",
            "interview",
            "interview",
            "interview",
            "interview",
            "interview",
        ]
    );
    for p in &ps {
        assert!(
            p.text.contains("João (people/joao/)") && !p.text.contains("{{"),
            "{}",
            p.key
        );
        assert!(!p.label.is_empty() && !p.when.is_empty() && !p.expect.is_empty());
        assert!(!p.sections.is_empty(), "{}", p.key);
        assert!(p.before.as_deref() != Some(""), "{}", p.key);
        assert_eq!(p.hash.len(), 16);
    }
    assert!(hr_core::method::prompts("xx", "a", "A").is_err());
    // The English catalog mirrors pt-BR: same keys, groups, order, sections,
    // and the same optional `before` fields (R13).
    let en = hr_core::method::prompts("en", "joao", "João").unwrap();
    assert_eq!(en.len(), ps.len());
    for (e, p) in en.iter().zip(&ps) {
        assert_eq!(
            (&e.key, &e.group, &e.sections, e.before.is_some()),
            (&p.key, &p.group, &p.sections, p.before.is_some())
        );
        assert!(e.text.contains("João (people/joao/)") && !e.text.contains("{{"));
        assert_ne!(e.hash, p.hash, "{}", e.key);
    }
}

#[test]
fn prompt_hash_ignores_person_and_tracks_wording() {
    let a = hr_core::method::prompts("pt-BR", "joao", "João").unwrap();
    let b = hr_core::method::prompts("pt-BR", "ana", "Ana").unwrap();
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.hash, y.hash, "{}", x.key);
    }
    use hr_core::method::prompt_hash;
    let h = prompt_hash("Análise", "Faça uma análise de {{name}}.");
    assert_eq!(h, prompt_hash("Análise", "Faça uma análise de {{name}}."));
    assert_ne!(
        h,
        prompt_hash("Análise", "Faça uma análise completa de {{name}}.")
    );
    assert_ne!(
        h,
        prompt_hash("Análise nova", "Faça uma análise de {{name}}.")
    );
}

/// Every section a prompt relies on exists as a heading in every generated
/// `AGENTS.md` variant, and the prompt's text names it (R13).
#[test]
fn prompt_sections_exist_in_agents_md() {
    for language in LANGUAGES {
        let ps = hr_core::method::prompts(language, "ana", "Ana").unwrap();
        for (name, config) in cases_for(language) {
            let agents =
                String::from_utf8(generate(&config).unwrap()["AGENTS.md"].clone()).unwrap();
            for p in &ps {
                for s in &p.sections {
                    let heading = format!("## {s}");
                    assert!(
                        agents
                            .lines()
                            .any(|l| l == heading || l.starts_with(&format!("{heading} "))),
                        "{name}: prompt {} needs the section {s}",
                        p.key
                    );
                    assert!(p.text.contains(s.as_str()), "{}: text must name {s}", p.key);
                }
            }
        }
    }
}

#[test]
fn person_ids() {
    use hr_core::method::{is_person_id, person_id_from_name};
    assert_eq!(person_id_from_name("João Pedro"), "joao-pedro");
    assert_eq!(person_id_from_name("  Ana  Maria! "), "ana-maria");
    assert!(is_person_id("ana-2") && !is_person_id("Ana") && !is_person_id("a_b"));
}
