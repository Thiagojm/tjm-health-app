//! Tests ported one-to-one from the retired Go validator's `main_test.go`.

mod common;

use common::*;
use hr_core::validate;

#[test]
fn valid_tree() {
    let vs = validate(valid_fixture().to_str().unwrap(), "").unwrap();
    assert!(vs.is_empty(), "expected no violations, got {vs:?}");
}

#[test]
fn unresolved_value_allowed_with_note() {
    let t = copy_valid();
    t.replace_in(
        LAB_CSV,
        "Hemoglobina,13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n",
        "Hemoglobina,,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,(?) ilegível no laudo\n",
    );
    let vs = validate(&t.root(), "").unwrap();
    assert!(vs.is_empty(), "{vs:?}");
}

#[test]
fn broken_cases() {
    type Mutate = fn(&TempDir);
    let cases: Vec<(&str, Mutate, &str, &str)> = vec![
        (
            "lab bad date",
            |t| t.replace_in(LAB_CSV, "2026-01-10,hemoglobin", "2026-13-10,hemoglobin"),
            LAB_CSV,
            "invalid date",
        ),
        (
            "unknown analyte",
            |t| t.replace_in(LAB_CSV, ",hemoglobin,", ",hemoglobina,"),
            LAB_CSV,
            "not in reference/analytes.csv",
        ),
        (
            "duplicate lab row",
            |t| {
                t.append_to(LAB_CSV, "2026-01-10,hemoglobin,Hb,13.6,g/dL,,,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n")
            },
            LAB_CSV,
            "duplicate (date, analyte_id, source_file)",
        ),
        (
            "missing source file",
            |t| {
                t.replace_in(
                    LAB_CSV,
                    "13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md",
                    "13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-outro.md",
                )
            },
            LAB_CSV,
            "does not exist",
        ),
        (
            "uncertain value",
            |t| t.replace_in(LAB_CSV, ",13.5,", ",13.5 (?),"),
            LAB_CSV,
            "must not contain (?)",
        ),
        (
            "empty value without note",
            |t| t.replace_in(LAB_CSV, ",13.5,", ",,"),
            LAB_CSV,
            "value is required",
        ),
        (
            "invalid flag",
            |t| t.replace_in(LAB_CSV, "desejável\",H,", "desejável\",ALTO,"),
            LAB_CSV,
            "flag",
        ),
        (
            "converted pair",
            |t| t.replace_in(LAB_CSV, ",3.67,mmol/L,", ",3.67,,"),
            LAB_CSV,
            "both filled or both empty",
        ),
        (
            "non-numeric ref",
            |t| t.replace_in(LAB_CSV, ",12,16,", ",doze,16,"),
            LAB_CSV,
            "ref_low",
        ),
        (
            "date differs from source",
            |t| t.replace_in(LAB_CSV, "2026-01-10,hemoglobin", "2026-01-11,hemoglobin"),
            LAB_CSV,
            "differs from source_file date",
        ),
        (
            "wrong lab header",
            |t| t.replace_in(LAB_CSV, "date,analyte_id,", "data,analyte_id,"),
            LAB_CSV,
            "header must be",
        ),
        (
            "wrong field count",
            |t| t.append_to(LAB_CSV, "2026-01-10,hemoglobin\n"),
            LAB_CSV,
            "expected 14 fields",
        ),
        (
            "missing frontmatter key",
            |t| t.replace_in(IMG_MD, "title: US abdome total\n", ""),
            IMG_MD,
            "\"title\" is required",
        ),
        (
            "no frontmatter",
            |t| t.replace_in(IMG_MD, "---\ntype: imaging", "type: imaging"),
            IMG_MD,
            "missing YAML frontmatter",
        ),
        (
            "date differs from filename",
            |t| t.replace_in(IMG_MD, "date: 2026-02-01", "date: 2026-02-02"),
            IMG_MD,
            "differs from file name date",
        ),
        (
            "type differs from folder",
            |t| t.replace_in(IMG_MD, "type: imaging", "type: lab"),
            IMG_MD,
            "does not match folder",
        ),
        (
            "missing attachment",
            |t| {
                std::fs::remove_file(t.file("people/ana/attachments/2026-02-01_us-abdomen.pdf"))
                    .unwrap()
            },
            IMG_MD,
            "attachment",
        ),
        (
            "missing block-list attachment",
            |t| {
                t.replace_in(
                    LAB_MD,
                    "  - attachments/2026-01-10_lab-check-up.pdf",
                    "  - attachments/nao-existe.pdf",
                )
            },
            LAB_MD,
            "attachment",
        ),
        (
            "bad file name",
            |t| {
                let d = t.file("people/ana/exams/imaging");
                std::fs::rename(
                    d.join("2026-02-01_us-abdomen.md"),
                    d.join("2026-02-01_US Abdome.md"),
                )
                .unwrap();
            },
            "people/ana/exams/imaging/2026-02-01_US Abdome.md",
            "file name must match",
        ),
        (
            "unknown metric",
            |t| t.replace_in(MEAS_CSV, ",weight,", ",peso,"),
            MEAS_CSV,
            "not in reference/metrics.csv",
        ),
        (
            "non-numeric measurement",
            |t| t.replace_in(MEAS_CSV, ",61.2,", ",61,2,"),
            MEAS_CSV,
            "expected 7 fields",
        ),
        (
            "text measurement",
            |t| t.replace_in(MEAS_CSV, ",61.2,", ",sessenta,"),
            MEAS_CSV,
            "is not a number",
        ),
        (
            "duplicate measurement",
            |t| t.append_to(MEAS_CSV, "2026-01-10,weight,61.0,kg,manhã,,\n"),
            MEAS_CSV,
            "duplicate (date, metric, context)",
        ),
        (
            "duplicate reference id",
            |t| t.append_to("reference/analytes.csv", "ldl_c,Outro,,mg/dL,lipids,\n"),
            "reference/analytes.csv",
            "duplicate id",
        ),
        (
            "bad reference id",
            |t| t.append_to("reference/metrics.csv", "Peso-2,Peso,kg\n"),
            "reference/metrics.csv",
            "must match",
        ),
    ];
    assert_eq!(cases.len(), 25);
    for (name, mutate, path, want) in cases {
        let t = copy_valid();
        mutate(&t);
        let vs = validate(&t.root(), "").unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            vs.len(),
            1,
            "{name}: expected exactly 1 violation, got {vs:?}"
        );
        assert!(
            vs[0].path == path && vs[0].msg.contains(want),
            "{name}: got {}; want path {path} and message containing {want:?}",
            vs[0]
        );
    }
}

#[test]
fn utf8_bom_accepted() {
    let t = copy_valid();
    t.replace_in(MEAS_CSV, "date,metric,", "\u{feff}date,metric,");
    t.replace_in(IMG_MD, "---\ntype: imaging", "\u{feff}---\ntype: imaging");
    let vs = validate(&t.root(), "").unwrap();
    assert!(vs.is_empty(), "{vs:?}");
}

#[test]
fn person_filter() {
    let t = copy_valid();
    t.replace_in(MEAS_CSV, ",weight,", ",peso,");
    std::fs::create_dir_all(t.file("people/bia")).unwrap();
    let vs = validate(&t.root(), "bia").unwrap();
    assert!(vs.is_empty(), "filter to bia: {vs:?}");
    assert!(
        validate(&t.root(), "nobody").is_err(),
        "expected error for unknown person"
    );
}
