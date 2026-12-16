//! Schema v3 (overview and questions spec §4.2): health questions saved in
//! `questions/`, and AI actions sourced from them from `schema_version = 3`.

mod common;

use common::*;
use hr_core::validate;

const ACTIONS: &str = "people/ana/actions.csv";
const QUESTION: &str = "people/ana/questions/2026-07-01_dor-de-cabeca.md";
const AI_SOURCE: &str = ",ai,analyses/2026-06-20_check-up-review.md,hepatitis-b,";
const Q_SOURCE: &str = ",ai,questions/2026-07-01_dor-de-cabeca.md,hepatitis-b,";

/// The v1 fixture at the given schema version, with one question file.
fn at(version: u32, typ: &str) -> TempDir {
    let t = copy_v1();
    t.write(
        ".health/method.toml",
        format!("schema_version = {version}\nmethod_version = \"0.1.0\"\n").as_bytes(),
    );
    t.write(
        QUESTION,
        format!(
            "---\ntype: {typ}\ndate: 2026-07-01\ntitle: Dor de cabeça\ngenerated_by: agent\n---\n\n# Dúvida — dor de cabeça\n"
        )
        .as_bytes(),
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
fn question_file_is_an_event_note() {
    assert_eq!(messages(&at(3, "question")), Vec::<String>::new());
    let ms = messages(&at(3, "analysis"));
    assert!(
        ms.len() == 1 && ms[0].starts_with(QUESTION) && ms[0].contains("question"),
        "{ms:?}"
    );
}

#[test]
fn ai_source_in_questions() {
    let t = at(3, "question");
    t.replace_in(ACTIONS, AI_SOURCE, Q_SOURCE);
    assert_eq!(messages(&t), Vec::<String>::new());

    let t = at(2, "question");
    t.replace_in(ACTIONS, AI_SOURCE, Q_SOURCE);
    let ms = messages(&t);
    assert!(
        ms.len() == 1 && ms[0].contains("must point into analyses/ or exams/ when origin is ai"),
        "{ms:?}"
    );

    let t = at(3, "question");
    t.replace_in(
        ACTIONS,
        AI_SOURCE,
        ",ai,visits/2026-03-05_cardiologia.md,hepatitis-b,",
    );
    assert!(
        messages(&t).iter().any(
            |m| m.contains("must point into analyses/, exams/ or questions/ when origin is ai")
        ),
        "{:?}",
        messages(&t)
    );
}
