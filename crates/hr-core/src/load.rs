//! Reads a record folder into the model. Parsing is lenient: unusable files
//! and records are skipped and kept as issues, which the checks report.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::csv::{Read, Reader};
use crate::frontmatter;
use crate::model::{
    Action, Analyte, Event, LabResult, Measurement, Metric, Person, Problem, Record, Reference,
    Table, TimelineEntry,
};
use crate::paths;
use crate::primitives::{quote, valid_date};
use crate::validate::{Error, check};

/// Highest `schema_version` this build understands.
pub const SCHEMA_VERSION: u32 = 4;

/// File name and `type` of the health summary (health summary spec §4.1).
pub const HEALTH_SUMMARY: (&str, &str) = ("health-summary.md", "health-summary");

/// Event folder (relative to the person folder) and its required `type`.
pub const EVENT_DIRS: &[(&str, &str)] = &[
    ("exams/labs", "lab"),
    ("exams/imaging", "imaging"),
    ("exams/other", "other-exam"),
    ("visits", "visit"),
    ("analyses", "analysis"),
    ("questions", "question"),
];

/// Turns a root-relative slash path into an OS path with Go's lexical join.
pub(crate) fn fs_path(root: &str, rel: &str) -> String {
    paths::join(root, &[&paths::from_slash(rel)])
}

/// Go `os.ReadDir`: entries sorted by name, with `is_dir` from the entry type
/// (symlinks are not followed).
pub(crate) fn read_dir_sorted(dir: &str) -> std::io::Result<Vec<(String, bool)>> {
    let mut out: Vec<(String, bool)> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                e.file_type().is_ok_and(|t| t.is_dir()),
            )
        })
        .collect();
    out.sort();
    Ok(out)
}

/// Reads a CSV file the way the Go validator does: checks the header and
/// keeps the records with the header's field count. A missing file is an
/// issue only when `required` is true.
fn read_table<T>(
    root: &str,
    rel: &str,
    header: &[&str],
    required: bool,
    row: fn(usize, Vec<String>) -> T,
) -> Table<T> {
    let mut t = Table {
        path: rel.to_string(),
        issues: vec![],
        rows: vec![],
    };
    let fs_path = fs_path(root, rel);
    if Path::new(&fs_path).is_dir() {
        // Go opens a directory fine and fails on the first read.
        t.issues.push((
            1,
            format!("cannot read header: read {fs_path}: is a directory"),
        ));
        return t;
    }
    let data = match fs::read(&fs_path) {
        Ok(d) => d,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            if required {
                t.issues.push((0, "required file is missing".into()));
            }
            return t;
        }
        Err(e) => {
            t.issues
                .push((0, format!("cannot open: open {fs_path}: {e}")));
            return t;
        }
    };
    let mut r = Reader::new(&data);
    let mut got = match r.read() {
        Read::Eof => {
            t.issues.push((1, "cannot read header: EOF".into()));
            return t;
        }
        Read::Record { err: Some(e), .. } => {
            t.issues.push((1, format!("cannot read header: {e}")));
            return t;
        }
        Read::Record { fields, .. } => fields,
    };
    if let Some(first) = got.first_mut()
        && let Some(s) = first.strip_prefix('\u{feff}')
    {
        *first = s.to_string();
    }
    let want = header.join(",");
    if got.join(",") != want {
        t.issues
            .push((1, format!("header must be {}", quote(&want))));
        return t;
    }
    loop {
        match r.read() {
            Read::Eof => break,
            // Go reports at FieldPos(0), the record's start line. Go panics
            // when the error is in the first field; we report instead.
            Read::Record {
                start_line,
                err: Some(e),
                ..
            } => {
                t.issues.push((start_line, format!("CSV parse error: {e}")));
                break;
            }
            Read::Record {
                start_line, fields, ..
            } => {
                if fields.len() != header.len() {
                    t.issues.push((
                        start_line,
                        format!("expected {} fields, got {}", header.len(), fields.len()),
                    ));
                    continue;
                }
                t.rows.push(row(start_line, fields));
            }
        }
    }
    t
}

fn load_event(root: &str, path: String, name: String, folder_type: &'static str) -> Event {
    let mut ev = Event {
        path,
        name,
        folder_type,
        read_error: None,
        problems: vec![],
        frontmatter: None,
    };
    match fs::read(fs_path(root, &ev.path)) {
        Ok(data) => {
            let (fm, problems) = frontmatter::parse(&String::from_utf8_lossy(&data));
            ev.frontmatter = fm;
            ev.problems = problems;
        }
        Err(e) => ev.read_error = Some(e.to_string()),
    }
    ev
}

/// Parses `timeline.md` lines `- YYYY-MM-DD — type — title — [file](path)`.
/// Lines that do not start with a valid dated item are ignored.
fn parse_timeline(text: &str) -> Vec<TimelineEntry> {
    let mut out = vec![];
    for (i, line) in text.lines().enumerate() {
        let Some(item) = line.strip_prefix("- ") else {
            continue;
        };
        let mut parts: Vec<&str> = item.split(" — ").map(str::trim).collect();
        if parts.len() < 3 || !valid_date(parts[0]) {
            continue;
        }
        let link = parts
            .last()
            .filter(|_| parts.len() >= 4)
            .and_then(|p| p.strip_suffix(')'))
            .filter(|p| p.starts_with('['))
            .and_then(|p| p.split_once("]("))
            .map(|(_, target)| target.to_string());
        if link.is_some() {
            parts.pop();
        }
        out.push(TimelineEntry {
            line: i + 1,
            date: parts[0].to_string(),
            kind: parts[1].to_string(),
            title: parts[2..].join(" — "),
            link,
        });
    }
    out
}

fn load_person(root: &str, id: &str) -> Person {
    let path = format!("people/{id}");
    let mut events = vec![];
    for (dir, typ) in EVENT_DIRS {
        let rel_dir = format!("{path}/{dir}");
        let Ok(entries) = read_dir_sorted(&fs_path(root, &rel_dir)) else {
            continue; // folder is optional
        };
        for (name, is_dir) in entries {
            if is_dir || !name.ends_with(".md") {
                continue;
            }
            events.push(load_event(root, format!("{rel_dir}/{name}"), name, typ));
        }
    }
    let timeline = fs::read(fs_path(root, &format!("{path}/timeline.md")))
        .map(|d| parse_timeline(&String::from_utf8_lossy(&d)))
        .unwrap_or_default();
    let (summary_name, summary_type) = HEALTH_SUMMARY;
    let summary_path = format!("{path}/{summary_name}");
    let health_summary = fs::metadata(fs_path(root, &summary_path))
        .is_ok_and(|m| m.is_file())
        .then(|| load_event(root, summary_path, summary_name.to_string(), summary_type));
    Person {
        id: id.to_string(),
        lab_results: read_table(
            root,
            &format!("{path}/exams/labs/lab-results.csv"),
            LabResult::HEADER,
            false,
            LabResult::from_fields,
        ),
        measurements: read_table(
            root,
            &format!("{path}/measurements.csv"),
            Measurement::HEADER,
            false,
            Measurement::from_fields,
        ),
        problems: read_table(
            root,
            &format!("{path}/problems.csv"),
            Problem::HEADER,
            false,
            Problem::from_fields,
        ),
        actions: read_table(
            root,
            &format!("{path}/actions.csv"),
            Action::HEADER,
            false,
            Action::from_fields,
        ),
        events,
        timeline,
        health_summary,
        path,
    }
}

#[derive(Deserialize)]
struct MethodVersion {
    schema_version: u32,
}

/// `schema_version` from `.health/method.toml`; 0 when the file is absent.
/// `schema_version` from `.health/method.toml` (0 when absent).
pub fn read_schema_version(root: &str) -> Result<u32, Error> {
    let rel = ".health/method.toml";
    let text = match fs::read_to_string(fs_path(root, rel)) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(0),
        Err(e) => {
            return Err(Error::Method {
                path: rel.into(),
                msg: e.to_string(),
            });
        }
    };
    let v: MethodVersion = toml::from_str(&text).map_err(|e| Error::Method {
        path: rel.into(),
        msg: e.message().to_string(),
    })?;
    if v.schema_version > SCHEMA_VERSION {
        return Err(Error::SchemaTooNew {
            found: v.schema_version,
            supported: SCHEMA_VERSION,
        });
    }
    Ok(v.schema_version)
}

fn inbox_files(root: &str) -> Vec<String> {
    read_dir_sorted(&fs_path(root, "inbox"))
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, is_dir)| !is_dir && !name.starts_with('.'))
        .map(|(name, _)| name)
        .collect()
}

/// Loads the record under `root` and checks it. `person` restricts loading
/// to one `people/<id>` folder.
pub fn load(root: &str, person: Option<&str>) -> Result<Record, Error> {
    let schema_version = read_schema_version(root)?;
    let reference = Reference {
        analytes: read_table(
            root,
            "reference/analytes.csv",
            Analyte::HEADER,
            true,
            Analyte::from_fields,
        ),
        metrics: read_table(
            root,
            "reference/metrics.csv",
            Metric::HEADER,
            true,
            Metric::from_fields,
        ),
    };
    let people_dir = fs_path(root, "people");
    let entries = read_dir_sorted(&people_dir).map_err(|err| Error::ReadPeople {
        dir: people_dir.clone(),
        err,
    })?;
    let people: Vec<Person> = entries
        .into_iter()
        .filter(|(name, is_dir)| *is_dir && person.is_none_or(|p| p == name))
        .map(|(name, _)| load_person(root, &name))
        .collect();
    if let Some(p) = person
        && people.is_empty()
    {
        return Err(Error::PersonNotFound {
            person: p.to_string(),
            dir: people_dir,
        });
    }
    let inbox_files = inbox_files(root);
    let mut record = Record {
        root: root.to_string(),
        schema_version,
        reference,
        people,
        inbox_count: inbox_files.len(),
        inbox_files,
        violations: vec![],
    };
    record.violations = check(&record);
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_lines() {
        let t = parse_timeline(
            "# Linha do tempo\n\n- 2026-01-10 — lab — Check-up — [lab](exams/labs/2026-01-10_lab.md)\n\
             - 2026-02-01 — visit — Cardio — retorno\n- 2026-13-01 — lab — x\n- texto\n",
        );
        assert_eq!(t.len(), 2);
        assert_eq!(
            t[0],
            TimelineEntry {
                line: 3,
                date: "2026-01-10".into(),
                kind: "lab".into(),
                title: "Check-up".into(),
                link: Some("exams/labs/2026-01-10_lab.md".into()),
            }
        );
        assert_eq!(t[1].title, "Cardio — retorno");
        assert_eq!(t[1].link, None);
    }
}
