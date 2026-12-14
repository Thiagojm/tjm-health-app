//! Schema v2 (Phase 3 spec §4.1): `priority = urgent`, analysis `kind`, and
//! AI actions sourced from `exams/`. Each rule applies only from
//! `schema_version = 2`; the v1 fixture (at 1) keeps the v1 rules.

mod common;

use common::*;
use hr_core::validate;

const ACTIONS: &str = "people/ana/actions.csv";
const ANALYSIS: &str = "people/ana/analyses/2026-06-20_check-up-review.md";
const AI_SOURCE: &str = ",ai,analyses/2026-06-20_check-up-review.md,hepatitis-b,";

/// The v1 fixture at the given schema version.
fn at(version: u32) -> TempDir {
    let t = copy_v1();
    t.write(
        ".health/method.toml",
        format!("schema_version = {version}\nmethod_version = \"0.1.0\"\n").as_bytes(),
    );
    t
}

fn messages(t: &TempDir) -> Vec<String> {
    validate(&t.root(), "")
        .unwrap()
        .iter()
        .map(|v| v.to_string())
        .collect()
}

#[test]
fn v1_fixture_is_valid_at_v2() {
    assert_eq!(messages(&at(2)), Vec::<String>::new());
}

#[test]
fn urgent_priority() {
    for (version, ok) in [(0, false), (1, false), (2, true)] {
        let t = at(version);
        t.replace_in(ACTIONS, ",exam,high,", ",exam,urgent,");
        let ms = messages(&t);
        assert_eq!(ms.is_empty(), ok, "v{version}: {ms:?}");
        if !ok {
            assert!(ms[0].contains("priority \"urgent\" must be high, medium or low"));
        }
    }
    let t = at(2);
    t.replace_in(ACTIONS, ",exam,high,", ",exam,critical,");
    assert!(messages(&t)[0].contains("priority \"critical\" must be urgent, high, medium or low"));
}

#[test]
fn analysis_kind() {
    let cases = [
        (None, 2, None),
        (Some("prevention"), 2, None),
        (Some("specific"), 2, None),
        (
            Some("other"),
            2,
            Some("kind \"other\" must be prevention or specific"),
        ),
        (
            Some("[prevention]"),
            2,
            Some("must be prevention or specific"),
        ),
        // At v1 `kind` is an unknown key, as before.
        (Some("other"), 1, None),
    ];
    for (kind, version, want) in cases {
        let t = at(version);
        if let Some(k) = kind {
            t.replace_in(
                ANALYSIS,
                "generated_by: agent\n",
                &format!("generated_by: agent\nkind: {k}\n"),
            );
        }
        let ms = messages(&t);
        match want {
            None => assert!(ms.is_empty(), "{kind:?} v{version}: {ms:?}"),
            Some(w) => assert!(
                ms.len() == 1 && ms[0].starts_with(ANALYSIS) && ms[0].contains(w),
                "{kind:?} v{version}: {ms:?}"
            ),
        }
    }
}

#[test]
fn ai_source_in_exams() {
    let exam = ",ai,exams/labs/2026-06-15_lab-controle.md,hepatitis-b,";
    let t = at(2);
    t.replace_in(ACTIONS, AI_SOURCE, exam);
    assert_eq!(messages(&t), Vec::<String>::new());

    let t = at(1);
    t.replace_in(ACTIONS, AI_SOURCE, exam);
    let ms = messages(&t);
    assert!(
        ms.len() == 1 && ms[0].contains("must point into analyses/ when origin is ai"),
        "{ms:?}"
    );

    for (version, bad) in [
        (2, ",ai,visits/2026-03-05_cardiologia.md,hepatitis-b,"),
        (
            2,
            ",ai,exams/../visits/2026-03-05_cardiologia.md,hepatitis-b,",
        ),
        (2, ",ai,exams/,hepatitis-b,"),
        (1, ",ai,visits/2026-03-05_cardiologia.md,hepatitis-b,"),
    ] {
        let t = at(version);
        t.replace_in(ACTIONS, AI_SOURCE, bad);
        let want = if version >= 2 {
            "must point into analyses/ or exams/ when origin is ai"
        } else {
            "must point into analyses/ when origin is ai"
        };
        assert!(
            messages(&t).iter().any(|m| m.contains(want)),
            "v{version} {bad}: {:?}",
            messages(&t)
        );
    }
}
