//! Schema v4 (health summary spec §4.1): the optional
//! `people/<id>/health-summary.md`, checked from `schema_version = 4`.

mod common;

use common::*;
use hr_core::validate;

const SUMMARY: &str = "people/ana/health-summary.md";

/// The v1 fixture at the given schema version.
fn at(version: u32) -> TempDir {
    let t = copy_v1();
    t.write(
        ".health/method.toml",
        format!("schema_version = {version}\nmethod_version = \"0.1.0\"\n").as_bytes(),
    );
    t
}

/// The fixture at `version` with a summary whose frontmatter is `fm`.
fn with_summary(version: u32, fm: &str) -> TempDir {
    let t = at(version);
    t.write(
        SUMMARY,
        format!("---\n{fm}---\n\n# Resumo de saúde — Ana\n").as_bytes(),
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

const VALID: &str = "type: health-summary\ntitle: Resumo de saúde — Ana\ndate: 2026-07-01\n";

#[test]
fn summary_is_optional() {
    assert_eq!(messages(&at(4)), Vec::<String>::new());
}

#[test]
fn valid_summary_passes() {
    assert_eq!(messages(&with_summary(4, VALID)), Vec::<String>::new());
}

#[test]
fn bad_summaries_fail_at_v4() {
    let cases = [
        (VALID.replace("health-summary\n", "analysis\n"), "must be"),
        (
            VALID.replace("title: Resumo de saúde — Ana\n", ""),
            "\"title\" is required",
        ),
        (
            VALID.replace("date: 2026-07-01\n", ""),
            "\"date\" is required",
        ),
        (VALID.replace("2026-07-01", "2026-13-01"), "invalid date"),
        (VALID.replace("2026-07-01", "2999-01-01"), "in the future"),
    ];
    for (fm, want) in cases {
        let ms = messages(&with_summary(4, &fm));
        assert!(
            ms.len() == 1 && ms[0].starts_with(SUMMARY) && ms[0].contains(want),
            "{want}: {ms:?}"
        );
    }
    let t = at(4);
    t.write(SUMMARY, "# Resumo sem frontmatter\n".as_bytes());
    let ms = messages(&t);
    assert!(
        ms.len() == 1 && ms[0].contains("missing YAML frontmatter"),
        "{ms:?}"
    );
}

#[test]
fn summary_is_ignored_before_v4() {
    let fm = VALID
        .replace("2026-07-01", "2999-01-01")
        .replace("health-summary\n", "x\n");
    assert_eq!(messages(&with_summary(3, &fm)), Vec::<String>::new());
}
