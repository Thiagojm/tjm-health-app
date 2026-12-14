//! Schema v1 (spec §4.3): problems, actions, analyses, `schema_version`.
//! The v1 fixture is the positive case for every rule; each rule also has a
//! negative case below.

mod common;

use common::*;
use hr_core::{Error, SCHEMA_VERSION, load, validate};

const PROBLEMS: &str = "people/ana/problems.csv";
const ACTIONS: &str = "people/ana/actions.csv";
const ANALYSIS: &str = "people/ana/analyses/2026-06-20_check-up-review.md";

#[test]
fn v1_fixture_is_valid() {
    let vs = validate(v1_fixture().to_str().unwrap(), "").unwrap();
    assert!(vs.is_empty(), "expected no violations, got {vs:?}");
}

#[test]
fn load_matches_validate() {
    for root in [valid_fixture(), v1_fixture()] {
        let root = root.to_str().unwrap();
        assert_eq!(
            load(root, None).unwrap().violations,
            validate(root, "").unwrap()
        );
    }
    // And on a broken tree, with violations in old and new files.
    let t = copy_v1();
    t.replace_in(LAB_CSV, ",hemoglobin,", ",hemoglobina,");
    t.replace_in(ACTIONS, ",exam,high,", ",exam,urgent,");
    let vs = validate(&t.root(), "").unwrap();
    assert_eq!(vs.len(), 2, "{vs:?}");
    assert_eq!(load(&t.root(), None).unwrap().violations, vs);
}

#[test]
fn model_contents() {
    let r = load(v1_fixture().to_str().unwrap(), None).unwrap();
    assert_eq!(r.schema_version, 1);
    assert_eq!(r.inbox_count, 1);
    assert_eq!(r.reference.analytes.rows.len(), 5);
    assert_eq!(r.reference.metrics.rows.len(), 2);
    let ana = &r.people[0];
    assert_eq!((ana.id.as_str(), r.people.len()), ("ana", 1));
    assert_eq!(ana.lab_results.rows.len(), 7);
    assert_eq!(ana.lab_results.rows[2].value, "<0.5");
    assert_eq!(ana.lab_results.rows[2].line, 4);
    assert_eq!(ana.measurements.rows.len(), 2);
    assert_eq!(ana.problems.rows.len(), 3);
    assert_eq!(ana.actions.rows.len(), 4);
    assert_eq!(ana.actions.rows[0].problem_id, "hepatitis-b");
    assert_eq!(ana.timeline.len(), 5);
    let types: Vec<&str> = ana.events.iter().map(|e| e.folder_type).collect();
    assert_eq!(types, ["lab", "lab", "imaging", "visit", "analysis"]);
    let analysis = &ana.events[4];
    assert_eq!(analysis.path, ANALYSIS);
    assert_eq!(analysis.get("title"), Some("Revisão dos exames de 2026"));
}

#[test]
fn rows_with_wrong_field_count_are_excluded() {
    let t = copy_v1();
    t.append_to(PROBLEMS, "short,row\n");
    let r = load(&t.root(), None).unwrap();
    assert_eq!(r.people[0].problems.rows.len(), 3);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(
        r.violations[0].to_string(),
        format!("{PROBLEMS}:5: expected 8 fields, got 2")
    );
}

#[test]
fn missing_v1_files_are_allowed() {
    // A prototype-format tree (no problems/actions/analyses) stays valid:
    // that is the Go fixture, checked by go_ported::valid_tree. Here: the v1
    // tree with the new files removed.
    let t = copy_v1();
    std::fs::remove_file(t.file(PROBLEMS)).unwrap();
    std::fs::remove_file(t.file(ACTIONS)).unwrap();
    std::fs::remove_dir_all(t.file("people/ana/analyses")).unwrap();
    assert!(validate(&t.root(), "").unwrap().is_empty());
}

#[test]
fn broken_cases() {
    type Mutate = fn(&TempDir);
    let cases: Vec<(&str, Mutate, &str, &str)> = vec![
        // problems.csv
        (
            "problems header",
            |t| t.replace_in(PROBLEMS, "id,title,kind", "id,name,kind"),
            PROBLEMS,
            ":1: header must be",
        ),
        (
            "problem id missing",
            |t| t.replace_in(PROBLEMS, "anemia,Anemia", ",Anemia"),
            PROBLEMS,
            ":2: id is required",
        ),
        (
            "problem id pattern",
            |t| t.replace_in(PROBLEMS, "anemia,Anemia", "Anemia_1,Anemia"),
            PROBLEMS,
            "id \"Anemia_1\" must match ^[a-z0-9-]+$",
        ),
        (
            "problem id duplicate",
            |t| t.replace_in(PROBLEMS, "appendicitis,", "anemia,"),
            PROBLEMS,
            ":4: duplicate id \"anemia\"; first at line 2",
        ),
        (
            "problem title",
            |t| t.replace_in(PROBLEMS, "anemia,Anemia leve,", "anemia,,"),
            PROBLEMS,
            "title is required",
        ),
        (
            "problem kind",
            |t| t.replace_in(PROBLEMS, ",problem,active,", ",disease,active,"),
            PROBLEMS,
            "kind \"disease\" must be problem or finding",
        ),
        (
            "problem status",
            |t| t.replace_in(PROBLEMS, ",problem,active,", ",problem,open,"),
            PROBLEMS,
            "status \"open\" must be active, monitoring or resolved",
        ),
        (
            "problem since",
            |t| t.replace_in(PROBLEMS, ",active,2026-06,", ",active,2026-13,"),
            PROBLEMS,
            "invalid since \"2026-13\" (want YYYY, YYYY-MM or YYYY-MM-DD)",
        ),
        (
            "problem resolved date",
            |t| t.replace_in(PROBLEMS, ",resolved,2010,2010,", ",resolved,2010,10/2010,"),
            PROBLEMS,
            "invalid resolved \"10/2010\"",
        ),
        (
            "problem resolved required",
            |t| t.replace_in(PROBLEMS, ",resolved,2010,2010,", ",resolved,2010,,"),
            PROBLEMS,
            ":4: resolved is required when status is resolved",
        ),
        (
            "problem resolved not allowed",
            |t| t.replace_in(PROBLEMS, ",active,2026-06,,", ",active,2026-06,2026-07,"),
            PROBLEMS,
            ":2: resolved must be empty unless status is resolved",
        ),
        (
            "problem source",
            |t| {
                t.replace_in(
                    PROBLEMS,
                    "exams/labs/2026-06-15_lab-controle.md",
                    "exams/labs/2026-06-16_x.md",
                )
            },
            PROBLEMS,
            "source \"exams/labs/2026-06-16_x.md\" does not exist",
        ),
        // actions.csv
        (
            "actions header",
            |t| t.replace_in(ACTIONS, "problem_id,notes", "problem,notes"),
            ACTIONS,
            ":1: header must be",
        ),
        (
            "action id pattern",
            |t| t.replace_in(ACTIONS, "walk,", "walk now,"),
            ACTIONS,
            "id \"walk now\" must match",
        ),
        (
            "action id duplicate",
            |t| t.replace_in(ACTIONS, "walk,", "iron-studies,"),
            ACTIONS,
            ":5: duplicate id \"iron-studies\"; first at line 3",
        ),
        (
            "action created",
            |t| t.replace_in(ACTIONS, "walk,2026-01-10,", "walk,2026-01,"),
            ACTIONS,
            "invalid created \"2026-01\" (want YYYY-MM-DD)",
        ),
        (
            "action text",
            |t| t.replace_in(ACTIONS, ",Caminhar 150 min por semana,", ",,"),
            ACTIONS,
            "action is required",
        ),
        (
            "action category",
            |t| t.replace_in(ACTIONS, ",lifestyle,", ",habit,"),
            ACTIONS,
            "category \"habit\" must be screening, exam, visit, medication, lifestyle or other",
        ),
        (
            "action priority",
            |t| t.replace_in(ACTIONS, ",exam,high,", ",exam,urgent,"),
            ACTIONS,
            "priority \"urgent\" must be high, medium or low",
        ),
        (
            "action due year only",
            |t| t.replace_in(ACTIONS, ",high,2026-07,", ",high,2026,"),
            ACTIONS,
            "invalid due \"2026\" (want YYYY-MM or YYYY-MM-DD)",
        ),
        (
            "action due invalid",
            |t| t.replace_in(ACTIONS, ",2026-07-15,", ",2026-07-32,"),
            ACTIONS,
            "invalid due \"2026-07-32\"",
        ),
        (
            "action status",
            |t| t.replace_in(ACTIONS, ",done,", ",closed,"),
            ACTIONS,
            "status \"closed\" must be open, done or dismissed",
        ),
        (
            "action origin",
            |t| t.replace_in(ACTIONS, ",done,clinician,", ",done,doctor,"),
            ACTIONS,
            "origin \"doctor\" must be ai, user or clinician",
        ),
        (
            "action ai source required",
            |t| {
                t.replace_in(
                    ACTIONS,
                    ",open,ai,analyses/2026-06-20_check-up-review.md,anemia,",
                    ",open,ai,,anemia,",
                )
            },
            ACTIONS,
            ":3: source is required when origin is ai",
        ),
        (
            "action ai source outside analyses",
            |t| {
                t.replace_in(
                    ACTIONS,
                    ",open,ai,analyses/2026-06-20_check-up-review.md,anemia,",
                    ",open,ai,visits/2026-03-05_cardiologia.md,anemia,",
                )
            },
            ACTIONS,
            ":3: source \"visits/2026-03-05_cardiologia.md\" must point into analyses/ when origin is ai",
        ),
        (
            "action source missing",
            |t| {
                t.replace_in(
                    ACTIONS,
                    "visits/2026-03-05_cardiologia.md",
                    "visits/2026-03-06_x.md",
                )
            },
            ACTIONS,
            "source \"visits/2026-03-06_x.md\" does not exist",
        ),
        (
            "action problem_id",
            |t| t.replace_in(ACTIONS, ",hepatitis-b,", ",hepatitis-c,"),
            ACTIONS,
            "problem_id \"hepatitis-c\" is not in problems.csv",
        ),
        // analyses/
        (
            "analysis type",
            |t| t.replace_in(ANALYSIS, "type: analysis", "type: visit"),
            ANALYSIS,
            "type \"visit\" does not match folder (want \"analysis\")",
        ),
        (
            "analysis date",
            |t| t.replace_in(ANALYSIS, "date: 2026-06-20", "date: 2026-06-21"),
            ANALYSIS,
            "differs from file name date",
        ),
        (
            "analysis title",
            |t| t.replace_in(ANALYSIS, "title: Revisão dos exames de 2026\n", ""),
            ANALYSIS,
            "frontmatter key \"title\" is required",
        ),
        (
            "analysis file name",
            |t| {
                std::fs::rename(t.file(ANALYSIS), t.file("people/ana/analyses/revisao.md"))
                    .unwrap();
            },
            "people/ana/analyses/revisao.md",
            "file name must match",
        ),
    ];
    for (name, mutate, path, want) in cases {
        let t = copy_v1();
        mutate(&t);
        let vs = validate(&t.root(), "").unwrap();
        assert!(
            vs.iter()
                .any(|v| v.path == path && v.to_string().contains(want)),
            "{name}: want {path} containing {want:?}, got {vs:#?}"
        );
    }
}

#[test]
fn schema_version() {
    let t = copy_v1();
    t.write(
        ".health/method.toml",
        format!("schema_version = {}\n", SCHEMA_VERSION + 1).as_bytes(),
    );
    let err = validate(&t.root(), "").unwrap_err();
    assert!(
        matches!(
            err,
            Error::SchemaTooNew { found, supported }
                if found == SCHEMA_VERSION + 1 && supported == SCHEMA_VERSION
        ),
        "{err}"
    );
    assert!(
        err.to_string()
            .contains("newer than this validator supports")
    );

    t.write(".health/method.toml", b"schema_version = \"x\"\n");
    assert!(matches!(
        validate(&t.root(), "").unwrap_err(),
        Error::Method { .. }
    ));

    std::fs::remove_file(t.file(".health/method.toml")).unwrap();
    assert_eq!(load(&t.root(), None).unwrap().schema_version, 0);
}

#[test]
fn cli_exits_2_on_newer_schema() {
    let t = copy_v1();
    t.write(".health/method.toml", b"schema_version = 99\n");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_hr-validate"))
        .args(["-root", &t.root()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("validate: schema_version 99"), "{err}");
}
