//! Parity harness: runs the Go reference validator and `hr-validate` on the
//! same trees and requires identical stdout and exit codes.
//!
//! Needs Go on PATH, so it is ignored by default:
//!     cargo test -p hr-core --test parity -- --ignored
//!
//! The Go binary is built with `go build` (not `go run`, which rewrites exit
//! codes). Stderr is not compared: it carries OS-specific error text.
//!
//! Known, intentional deviations are kept out of the corpus:
//! - a CSV parse error in the first field of a data row makes Go panic
//!   (`FieldPos(0)` on an empty record); Rust reports it at the record line;
//! - invalid UTF-8 bytes are replaced with U+FFFD before quoting, while Go
//!   quotes them as `\xNN`;
//! - a CSV path that is a directory, or unreadable, yields OS-specific text.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use common::*;

fn go_binary() -> &'static Path {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let out_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("go-validate");
        std::fs::create_dir_all(&out_dir).unwrap();
        let bin = out_dir.join(if cfg!(windows) {
            "validate.exe"
        } else {
            "validate"
        });
        let prototype = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../prototype");
        let status = Command::new("go")
            .args(["build", "-o"])
            .arg(&bin)
            .arg("./tools/validate")
            .current_dir(prototype)
            .status()
            .expect("go must be on PATH to run the parity harness");
        assert!(status.success(), "go build failed");
        bin
    })
}

fn run(bin: &Path, args: &[&str]) -> (String, Option<i32>) {
    let out = Command::new(bin).args(args).output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code(),
    )
}

/// Runs both validators with `args` and asserts identical stdout and exit code.
fn assert_same(name: &str, args: &[&str]) -> (String, Option<i32>) {
    let go = run(go_binary(), args);
    let rust = run(Path::new(env!("CARGO_BIN_EXE_hr-validate")), args);
    if rust != go {
        let (g, r): (Vec<&str>, Vec<&str>) = (go.0.lines().collect(), rust.0.lines().collect());
        let mut diff = String::new();
        for l in g.iter().filter(|l| !r.contains(l)) {
            diff.push_str(&format!("-go   {l}\n"));
        }
        for l in r.iter().filter(|l| !g.contains(l)) {
            diff.push_str(&format!("+rust {l}\n"));
        }
        panic!(
            "case {name:?}: Rust output differs from Go\nargs: {args:?}\nexit go={:?} rust={:?}\n{diff}--- go stdout\n{}--- rust stdout\n{}",
            go.1, rust.1, go.0, rust.0
        );
    }
    go
}

fn check_tree(name: &str, t: &TempDir) -> (String, Option<i32>) {
    let root = t.root();
    assert_same(name, &["-root", &root])
}

type Mutate = fn(&TempDir);

/// Mutations of the valid fixture. Each must keep Go away from the known
/// deviations listed in the module docs.
fn corpus() -> Vec<(&'static str, Mutate)> {
    vec![
        ("valid", |_| {}),
        // --- the 25 cases of main_test.go ---
        ("lab bad date", |t| {
            t.replace_in(LAB_CSV, "2026-01-10,hemoglobin", "2026-13-10,hemoglobin")
        }),
        ("unknown analyte", |t| {
            t.replace_in(LAB_CSV, ",hemoglobin,", ",hemoglobina,")
        }),
        ("duplicate lab row", |t| {
            t.append_to(LAB_CSV, "2026-01-10,hemoglobin,Hb,13.6,g/dL,,,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n")
        }),
        ("missing source file", |t| {
            t.replace_in(
                LAB_CSV,
                "exams/labs/2026-01-10_lab-check-up.md,\n2026",
                "exams/labs/2026-01-10_lab-outro.md,\n2026",
            )
        }),
        ("uncertain value", |t| {
            t.replace_in(LAB_CSV, ",13.5,", ",13.5 (?),")
        }),
        ("empty value without note", |t| {
            t.replace_in(LAB_CSV, ",13.5,", ",,")
        }),
        ("invalid flag", |t| {
            t.replace_in(LAB_CSV, "desejável\",H,", "desejável\",ALTO,")
        }),
        ("converted pair", |t| {
            t.replace_in(LAB_CSV, ",3.67,mmol/L,", ",3.67,,")
        }),
        ("non-numeric ref", |t| {
            t.replace_in(LAB_CSV, ",12,16,", ",doze,16,")
        }),
        ("date differs from source", |t| {
            t.replace_in(LAB_CSV, "2026-01-10,hemoglobin", "2026-01-11,hemoglobin")
        }),
        ("wrong lab header", |t| {
            t.replace_in(LAB_CSV, "date,analyte_id,", "data,analyte_id,")
        }),
        ("wrong field count", |t| {
            t.append_to(LAB_CSV, "2026-01-10,hemoglobin\n")
        }),
        ("missing frontmatter key", |t| {
            t.replace_in(IMG_MD, "title: US abdome total\n", "")
        }),
        ("no frontmatter", |t| {
            t.replace_in(IMG_MD, "---\ntype: imaging", "type: imaging")
        }),
        ("date differs from filename", |t| {
            t.replace_in(IMG_MD, "date: 2026-02-01", "date: 2026-02-02")
        }),
        ("type differs from folder", |t| {
            t.replace_in(IMG_MD, "type: imaging", "type: lab")
        }),
        ("missing attachment", |t| {
            std::fs::remove_file(t.file("people/ana/attachments/2026-02-01_us-abdomen.pdf"))
                .unwrap()
        }),
        ("missing block-list attachment", |t| {
            t.replace_in(
                LAB_MD,
                "  - attachments/2026-01-10_lab-check-up.pdf",
                "  - attachments/nao-existe.pdf",
            )
        }),
        ("bad file name", |t| {
            let d = t.file("people/ana/exams/imaging");
            std::fs::rename(
                d.join("2026-02-01_us-abdomen.md"),
                d.join("2026-02-01_US Abdome.md"),
            )
            .unwrap();
        }),
        ("unknown metric", |t| {
            t.replace_in(MEAS_CSV, ",weight,", ",peso,")
        }),
        ("non-numeric measurement", |t| {
            t.replace_in(MEAS_CSV, ",61.2,", ",61,2,")
        }),
        ("text measurement", |t| {
            t.replace_in(MEAS_CSV, ",61.2,", ",sessenta,")
        }),
        ("duplicate measurement", |t| {
            t.append_to(MEAS_CSV, "2026-01-10,weight,61.0,kg,manhã,,\n")
        }),
        ("duplicate reference id", |t| {
            t.append_to("reference/analytes.csv", "ldl_c,Outro,,mg/dL,lipids,\n")
        }),
        ("bad reference id", |t| {
            t.append_to("reference/metrics.csv", "Peso-2,Peso,kg\n")
        }),
        // --- CSV reader ---
        ("crlf everywhere", |t| {
            for rel in [
                LAB_CSV,
                MEAS_CSV,
                LAB_MD,
                IMG_MD,
                "reference/analytes.csv",
                "reference/metrics.csv",
            ] {
                let s = std::fs::read_to_string(t.file(rel))
                    .unwrap()
                    .replace("\r\n", "\n")
                    .replace('\n', "\r\n");
                std::fs::write(t.file(rel), s).unwrap();
            }
        }),
        ("trailing cr at eof, no final newline", |t| {
            let s = std::fs::read_to_string(t.file(MEAS_CSV)).unwrap();
            std::fs::write(t.file(MEAS_CSV), format!("{}\r", s.trim_end())).unwrap();
        }),
        ("blank and whitespace lines", |t| {
            t.append_to(MEAS_CSV, "\n\n \n\t,\n")
        }),
        ("multiline quoted field shifts lines", |t| {
            t.replace_in(LAB_CSV, "\"<130 desejável\"", "\"<130\ndesejável\n\"");
            t.append_to(LAB_CSV, "bad-date,hemoglobin,Hb,1,g/dL,,,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n");
        }),
        ("bare quote in later field", |t| {
            t.append_to(
                MEAS_CSV,
                "2026-02-01,weight,6\"0,kg,,,\n2026-03-01,bogus,x,,,,\n",
            );
        }),
        ("extraneous quote in quoted field", |t| {
            t.append_to(MEAS_CSV, "2026-02-01,\"weight\"x,60,kg,,,\n")
        }),
        ("unterminated quote at eof", |t| {
            t.append_to(MEAS_CSV, "2026-02-01,weight,\"60,kg,,,\n")
        }),
        ("unterminated quote spanning lines", |t| {
            t.append_to(MEAS_CSV, "2026-02-01,weight,\"60\n,kg\n")
        }),
        ("doubled quotes", |t| {
            t.append_to(MEAS_CSV, "2026-02-01,weight,60,kg,\"a \"\"b\"\"\",,\n")
        }),
        ("empty csv", |t| {
            std::fs::write(t.file(MEAS_CSV), "").unwrap()
        }),
        ("header only", |t| {
            std::fs::write(t.file(LAB_CSV), "date,analyte_id,analyte_label,value,unit,ref_low,ref_high,ref_text,flag,value_converted,unit_converted,lab,source_file,notes\n").unwrap()
        }),
        ("header with quotes and bom", |t| {
            t.replace_in(
                MEAS_CSV,
                "date,metric,value",
                "\u{feff}\"date\",metric,\"value\"",
            )
        }),
        ("header with spaces", |t| {
            t.replace_in(MEAS_CSV, "date,metric,", "date, metric,")
        }),
        ("header too short", |t| {
            t.replace_in(MEAS_CSV, ",source,notes", ",source")
        }),
        ("too many fields", |t| {
            t.append_to(MEAS_CSV, "2026-02-01,weight,60,kg,,,,\n")
        }),
        // --- numbers and dates ---
        ("go float syntax", |t| {
            let mut s = String::new();
            for (i, v) in [
                "inf",
                "-Infinity",
                "NaN",
                "+nan",
                "1_000",
                "1__0",
                "0x1p-2",
                "0x1",
                "1e400",
                "1e-400",
                " 5",
                "5 ",
                ".5",
                "1.",
                "1e",
                "1,5",
                "٣",
                "00012",
                "infin",
                "0x_1p0",
            ]
            .iter()
            .enumerate()
            {
                s.push_str(&format!("2026-02-{:02},weight,\"{v}\",kg,c{i},,\n", i + 1));
            }
            t.append_to(MEAS_CSV, &s);
        }),
        ("reference bounds", |t| {
            t.replace_in(LAB_CSV, ",12,16,", ",1e999,-.5e-3,")
        }),
        ("calendar edge dates", |t| {
            t.append_to(MEAS_CSV, "2024-02-29,weight,1,kg,a,,\n2023-02-29,weight,1,kg,b,,\n+026-01-01,weight,1,kg,c,,\n2026-04-31,weight,1,kg,d,,\n2026-1-01,weight,1,kg,e,,\n0000-01-01,weight,1,kg,f,,\n2026-01-01 ,weight,1,kg,g,,\n");
        }),
        // --- lab rules ---
        ("all lab rules at once", |t| {
            t.append_to(LAB_CSV, ",,,,,a,b,,X,1,,,,\n2026-01-10,ldl_c,LDL,(?),mg/dL,,,,,,,,exams/labs/2026-01-10_lab-check-up.md,(?) dúvida\n2026-01-10,ldl_c,LDL,,mg/dL,,,,,,,,exams/labs/2026-01-10_lab-check-up.md,(?) dúvida\n");
        }),
        ("unresolved value with note", |t| {
            t.replace_in(LAB_CSV, "Hemoglobina,13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n", "Hemoglobina,,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,(?) ilegível no laudo\n")
        }),
        ("source_file path shapes", |t| {
            let mut s = String::new();
            for (i, src) in [
                "exams/labs/../labs/2026-01-10_lab-check-up.md",
                "./exams/labs/2026-01-10_lab-check-up.md",
                "/exams/labs/2026-01-10_lab-check-up.md",
                "exams//labs/2026-01-10_lab-check-up.md",
                "../ana/exams/labs/2026-01-10_lab-check-up.md",
                "exams/labs/",
                "exams/labs",
                "exams/labs/2026-01-09_other.md",
                "nope/2026-01-10_x.md/",
                "2026-01-11_lab.md",
            ]
            .iter()
            .enumerate()
            {
                s.push_str(&format!(
                    "2026-01-10,hemoglobin,H{i},1,g/dL,,,,,,,,{src},\n"
                ));
            }
            t.append_to(LAB_CSV, &s);
        }),
        ("quoting of odd values", |t| {
            t.append_to(
                MEAS_CSV,
                "2026-02-01,we\tig\u{1}ht,\"a\"\"b\\c~\u{7f}\u{a0}é\u{200b}😀\",kg,,,\n",
            )
        }),
        // --- events and frontmatter ---
        ("frontmatter oddities", |t| {
            t.write(
                "people/ana/visits/2026-04-01_odd.md",
                "---\ntype: \"visit\"\ndate: '2026-04-01'\n  indented: x\n- orphan\ntitle:\n  - a\n# comment\nno colon here\n- after-unsupported\ntags: [a, \"b\", , 'c']\ntitle: dup\nattachments: attachments/missing.pdf # note\nkey:value\n:\n---\nbody\n".as_bytes(),
            );
        }),
        ("frontmatter empty values", |t| {
            t.write(
                "people/ana/visits/2026-04-02_empty.md",
                b"---\ntype: \"\"\ndate: \" \"\ntitle: '  '\nattachments:\n  -\n  - \"\"\n---\n",
            );
        }),
        ("frontmatter unclosed", |t| {
            t.write(
                "people/ana/visits/2026-04-03_open.md",
                b"---\ntype: visit\ndate: 2026-04-03\ntitle: x\n",
            )
        }),
        ("frontmatter closing with spaces and crlf", |t| {
            t.write(
                "people/ana/visits/2026-04-04_ok.md",
                b"\xef\xbb\xbf  ---  \r\ntype: visit\r\ndate: 2026-04-04\r\ntitle: ok\r\n  ---\r\n",
            )
        }),
        ("frontmatter wrong type and date", |t| {
            t.write("people/ana/exams/other/2026-04-05_ecg.md", b"---\ntype: ecg\ndate: 2026-04-06\ntitle: ECG\nattachments: [attachments/2026-02-01_us-abdomen.pdf, ../ana/attachments/2026-02-01_us-abdomen.pdf, attachments]\n---\n")
        }),
        ("frontmatter invalid date and missing keys", |t| {
            t.write(
                "people/ana/visits/2026-04-07_v.md",
                b"---\ndate: 07/04/2026\n---\n",
            )
        }),
        ("empty md file", |t| {
            t.write("people/ana/visits/2026-04-08_empty.md", b"")
        }),
        ("event file names", |t| {
            for name in [
                "2026-04-09_Visit.md",
                "notes.md",
                "2026-04-09_ok.MD",
                "2026-04-09_a.b.md",
                "2026-13-40_bad-date.md",
                "readme.txt",
            ] {
                t.write(
                    &format!("people/ana/visits/{name}"),
                    b"---\ntype: visit\ndate: 2026-04-09\ntitle: t\n---\n",
                );
            }
            std::fs::create_dir_all(t.file("people/ana/visits/2026-04-10_dir.md")).unwrap();
        }),
        // --- people and references ---
        ("several people sorted", |t| {
            for p in ["zeca", "Bia", "ana_2", "carl-1"] {
                t.write(
                    &format!("people/{p}/measurements.csv"),
                    b"date,metric,value,unit,context,source,notes\nbad,weight,x,,,,\n",
                );
            }
            t.write("people/not-a-dir", b"");
        }),
        ("unicode digits in event file names", |t| {
            for name in [
                "٢٠٢٦-04-11_arabic.md",
                "２０２６-04-11_wide.md",
                "2026-04-11_digits-٣.md",
            ] {
                t.write(
                    &format!("people/ana/visits/{name}"),
                    b"---\ntype: visit\ndate: 2026-04-11\ntitle: t\n---\n",
                );
            }
        }),
        ("missing people dir", |t| {
            std::fs::remove_dir_all(t.file("people")).unwrap()
        }),
        ("missing metrics reference", |t| {
            std::fs::remove_file(t.file("reference/metrics.csv")).unwrap()
        }),
        ("reference header mismatch", |t| {
            t.replace_in("reference/analytes.csv", ",loinc", ",LOINC")
        }),
        ("reference ids", |t| {
            t.append_to(
                "reference/analytes.csv",
                ",empty,,,,\nldl-c,x,,,,\nhemoglobin,y,,,,\nhemoglobin,z,,,,\n",
            )
        }),
        ("no people dir content", |t| {
            std::fs::remove_dir_all(t.file("people/ana")).unwrap();
        }),
    ]
}

#[test]
#[ignore = "needs Go on PATH; run with --ignored"]
fn corpus_matches_go() {
    let cases = corpus();
    let mut names = std::collections::HashSet::new();
    for (name, mutate) in &cases {
        assert!(names.insert(*name), "duplicate case name {name}");
        let t = copy_valid();
        mutate(&t);
        check_tree(name, &t);
    }
    eprintln!("{} parity cases matched", cases.len());
}

#[test]
#[ignore = "needs Go on PATH; run with --ignored"]
fn cli_matches_go() {
    let t = copy_valid();
    t.replace_in(MEAS_CSV, ",weight,", ",peso,");
    std::fs::create_dir_all(t.file("people/bia")).unwrap();
    let root = t.root();
    let eq = format!("-root={root}");
    let eq2 = format!("--root={root}");
    let missing = t.file("does-not-exist").to_str().unwrap().to_string();
    let file_root = t.file(MEAS_CSV).to_str().unwrap().to_string();
    let cases: Vec<Vec<&str>> = vec![
        vec!["-root", &root],
        vec!["--root", &root],
        vec![&eq],
        vec![&eq2],
        vec!["-root", &root, "-person", "bia"],
        vec!["-root", &root, "--person=ana"],
        vec!["-root", &root, "-person", "nobody"],
        vec!["-root", &root, "-person", ""],
        vec!["-root", &root, "extra", "-person", "bia"],
        vec!["-root", &root, "--", "-person", "bia"],
        vec!["-root", &missing],
        vec!["-root", &file_root],
        vec!["-root"],
        vec!["-root", &root, "-unknown"],
        vec!["---root", &root],
        vec!["-h"],
        vec!["-help"],
    ];
    for args in &cases {
        assert_same(&args.join(" "), args);
    }
}

#[test]
#[ignore = "needs Go on PATH; run with --ignored"]
fn cli_default_root_is_cwd() {
    let t = copy_valid();
    t.replace_in(MEAS_CSV, ",weight,", ",peso,");
    let go = Command::new(go_binary())
        .current_dir(t.path())
        .output()
        .unwrap();
    let rust = Command::new(env!("CARGO_BIN_EXE_hr-validate"))
        .current_dir(t.path())
        .output()
        .unwrap();
    assert_eq!(rust.stdout, go.stdout);
    assert_eq!(rust.status.code(), go.status.code());
    assert_eq!(go.status.code(), Some(1));
}
