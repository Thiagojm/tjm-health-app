//! The record validator, a line-by-line port of
//! `prototype/tools/validate/main.go`. Messages, their order and their line
//! numbers match the Go reference byte for byte (see `tests/parity.rs`).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::csv::{Read, Reader};
use crate::frontmatter;
use crate::paths;
use crate::primitives::{is_number, quote, valid_date};
use crate::violation::Violation;

const ANALYTES_HEADER: &[&str] = &[
    "id",
    "label_pt",
    "synonyms",
    "default_unit",
    "panel",
    "loinc",
];
const METRICS_HEADER: &[&str] = &["id", "label_pt", "default_unit"];
const LAB_RESULTS_HEADER: &[&str] = &[
    "date",
    "analyte_id",
    "analyte_label",
    "value",
    "unit",
    "ref_low",
    "ref_high",
    "ref_text",
    "flag",
    "value_converted",
    "unit_converted",
    "lab",
    "source_file",
    "notes",
];
const MEASUREMENTS_HEADER: &[&str] = &[
    "date", "metric", "value", "unit", "context", "source", "notes",
];

/// Event folder (relative to the person folder) and its required `type`.
const EVENT_DIRS: &[(&str, &str)] = &[
    ("exams/labs", "lab"),
    ("exams/imaging", "imaging"),
    ("exams/other", "other-exam"),
    ("visits", "visit"),
];

const ID_PATTERN: &str = "^[a-z0-9_]+$";

/// Conditions that prevent validation from running at all (Go exit code 2).
#[derive(Debug)]
pub enum Error {
    ReadPeople { dir: String, err: std::io::Error },
    PersonNotFound { person: String, dir: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::ReadPeople { dir, err } => write!(f, "reading {dir}: {err}"),
            Error::PersonNotFound { person, dir } => {
                write!(f, "person {} not found under {dir}", quote(person))
            }
        }
    }
}

impl std::error::Error for Error {}

fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn is_person_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

/// `^(\d{4}-\d{2}-\d{2})_[a-z0-9-]+\.md$`: returns the date part on a match.
fn event_name_date(name: &str) -> Option<&str> {
    let b = name.as_bytes();
    if b.len() < 15 || b[10] != b'_' || !name.ends_with(".md") {
        return None;
    }
    let date_ok = b[..10].iter().enumerate().all(|(i, c)| {
        if i == 4 || i == 7 {
            *c == b'-'
        } else {
            c.is_ascii_digit()
        }
    });
    let desc_ok = b[11..b.len() - 3]
        .iter()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-');
    (date_ok && desc_ok).then(|| &name[..10])
}

fn file_exists(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|m| !m.is_dir())
}

struct Row {
    line: usize,
    fields: Vec<String>,
}

/// Accumulates violations for one run. Paths are kept relative to the root
/// (slash-separated, as reported) and turned into OS paths with Go's
/// lexical join when the file system is touched.
struct Checker {
    root: String,
    vs: Vec<Violation>,
}

impl Checker {
    fn add(&mut self, rel: &str, line: usize, msg: impl Into<String>) {
        self.vs.push(Violation {
            path: rel.to_string(),
            line,
            msg: msg.into(),
        });
    }

    fn fs(&self, rel: &str) -> String {
        paths::join(&self.root, &[&paths::from_slash(rel)])
    }

    /// Reads a CSV file, checks its header and returns the data rows that have
    /// the right number of fields. Missing files are reported only when
    /// `required` is true.
    fn read_csv(&mut self, rel: &str, header: &[&str], required: bool) -> Vec<Row> {
        let fs_path = self.fs(rel);
        if Path::new(&fs_path).is_dir() {
            // Go opens a directory fine and fails on the first read.
            self.add(
                rel,
                1,
                format!("cannot read header: read {fs_path}: is a directory"),
            );
            return vec![];
        }
        let data = match fs::read(&fs_path) {
            Ok(d) => d,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if required {
                    self.add(rel, 0, "required file is missing");
                }
                return vec![];
            }
            Err(e) => {
                self.add(rel, 0, format!("cannot open: open {fs_path}: {e}"));
                return vec![];
            }
        };
        let mut r = Reader::new(&data);
        let mut got = match r.read() {
            Read::Eof => {
                self.add(rel, 1, "cannot read header: EOF");
                return vec![];
            }
            Read::Record { err: Some(e), .. } => {
                self.add(rel, 1, format!("cannot read header: {e}"));
                return vec![];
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
            self.add(rel, 1, format!("header must be {}", quote(&want)));
            return vec![];
        }
        let mut rows = vec![];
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
                    self.add(rel, start_line, format!("CSV parse error: {e}"));
                    return rows;
                }
                Read::Record {
                    start_line, fields, ..
                } => {
                    if fields.len() != header.len() {
                        self.add(
                            rel,
                            start_line,
                            format!("expected {} fields, got {}", header.len(), fields.len()),
                        );
                        continue;
                    }
                    rows.push(Row {
                        line: start_line,
                        fields,
                    });
                }
            }
        }
        rows
    }

    fn load_reference(&mut self, rel: &str, header: &[&str]) -> HashSet<String> {
        let mut ids = HashSet::new();
        for row in self.read_csv(rel, header, true) {
            let id = &row.fields[0];
            if !is_id(id) {
                self.add(
                    rel,
                    row.line,
                    format!("id {} must match {ID_PATTERN}", quote(id)),
                );
            } else if ids.contains(id) {
                self.add(rel, row.line, format!("duplicate id {}", quote(id)));
            }
            ids.insert(id.clone());
        }
        ids
    }

    fn check_lab_results(&mut self, pdir: &str, analytes: &HashSet<String>) {
        let path = format!("{pdir}/exams/labs/lab-results.csv");
        let pdir_fs = self.fs(pdir);
        let mut seen: HashMap<String, usize> = HashMap::new();
        for row in self.read_csv(&path, LAB_RESULTS_HEADER, false) {
            let f = &row.fields;
            let (date, aid, label, value) = (&f[0], &f[1], &f[2], &f[3]);
            let (ref_low, ref_high, flg) = (&f[5], &f[6], &f[8]);
            let (v_conv, u_conv, src, notes) = (&f[9], &f[10], &f[12], &f[13]);
            let ln = row.line;

            if !valid_date(date) {
                self.add(
                    &path,
                    ln,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(date)),
                );
            }
            if aid.is_empty() {
                self.add(&path, ln, "analyte_id is required");
            } else if !analytes.contains(aid) {
                self.add(
                    &path,
                    ln,
                    format!("analyte_id {} is not in reference/analytes.csv", quote(aid)),
                );
            }
            if label.is_empty() {
                self.add(&path, ln, "analyte_label is required");
            }
            if value.contains("(?)") {
                self.add(&path, ln, "value must not contain (?); resolve it or leave value empty with notes starting with (?)");
            } else if value.is_empty() && !notes.starts_with("(?)") {
                self.add(
                    &path,
                    ln,
                    "value is required (empty only when notes start with (?))",
                );
            }
            if !ref_low.is_empty() && !is_number(ref_low) {
                self.add(
                    &path,
                    ln,
                    format!("ref_low {} is not a number", quote(ref_low)),
                );
            }
            if !ref_high.is_empty() && !is_number(ref_high) {
                self.add(
                    &path,
                    ln,
                    format!("ref_high {} is not a number", quote(ref_high)),
                );
            }
            if !flg.is_empty() && flg != "H" && flg != "L" && flg != "A" {
                self.add(
                    &path,
                    ln,
                    format!("flag {} must be H, L, A or empty", quote(flg)),
                );
            }
            if v_conv.is_empty() != u_conv.is_empty() {
                self.add(
                    &path,
                    ln,
                    "value_converted and unit_converted must be both filled or both empty",
                );
            }
            if src.is_empty() {
                self.add(&path, ln, "source_file is required");
            } else {
                if !file_exists(&paths::join(&pdir_fs, &[&paths::from_slash(src)])) {
                    self.add(
                        &path,
                        ln,
                        format!("source_file {} does not exist", quote(src)),
                    );
                }
                if let Some(d) = event_name_date(&paths::base(src))
                    && valid_date(date)
                    && d != date
                {
                    self.add(
                        &path,
                        ln,
                        format!("date {date} differs from source_file date {d}"),
                    );
                }
            }
            let key = format!("{date}\0{aid}\0{src}");
            match seen.get(&key) {
                Some(first) => {
                    let first = *first;
                    self.add(
                        &path,
                        ln,
                        format!("duplicate (date, analyte_id, source_file); first at line {first}"),
                    );
                }
                None => {
                    seen.insert(key, ln);
                }
            }
        }
    }

    fn check_measurements(&mut self, pdir: &str, metrics: &HashSet<String>) {
        let path = format!("{pdir}/measurements.csv");
        let mut seen: HashMap<String, usize> = HashMap::new();
        for row in self.read_csv(&path, MEASUREMENTS_HEADER, false) {
            let f = &row.fields;
            let (date, metric, value, ctx) = (&f[0], &f[1], &f[2], &f[4]);
            let ln = row.line;
            if !valid_date(date) {
                self.add(
                    &path,
                    ln,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(date)),
                );
            }
            if metric.is_empty() {
                self.add(&path, ln, "metric is required");
            } else if !metrics.contains(metric) {
                self.add(
                    &path,
                    ln,
                    format!("metric {} is not in reference/metrics.csv", quote(metric)),
                );
            }
            if !is_number(value) {
                self.add(&path, ln, format!("value {} is not a number", quote(value)));
            }
            let key = format!("{date}\0{metric}\0{ctx}");
            match seen.get(&key) {
                Some(first) => {
                    let first = *first;
                    self.add(
                        &path,
                        ln,
                        format!("duplicate (date, metric, context); first at line {first}"),
                    );
                }
                None => {
                    seen.insert(key, ln);
                }
            }
        }
    }

    fn check_events(&mut self, pdir: &str) {
        for (dir, typ) in EVENT_DIRS {
            let rel_dir = format!("{pdir}/{dir}");
            let Ok(entries) = read_dir_sorted(&self.fs(&rel_dir)) else {
                continue; // folder is optional
            };
            for (name, is_dir) in entries {
                if is_dir || !name.ends_with(".md") {
                    continue;
                }
                self.check_event(pdir, &format!("{rel_dir}/{name}"), &name, typ);
            }
        }
    }

    fn check_event(&mut self, pdir: &str, path: &str, name: &str, want_type: &str) {
        let name_date = event_name_date(name);
        if name_date.is_none() {
            self.add(path, 0, "file name must match YYYY-MM-DD_<kebab-desc>.md");
        }
        let data = match fs::read(self.fs(path)) {
            Ok(d) => d,
            Err(e) => {
                self.add(path, 0, format!("cannot read: {e}"));
                return;
            }
        };
        let (fm, problems) = frontmatter::parse(&String::from_utf8_lossy(&data));
        for (line, msg) in problems {
            self.add(path, line, msg);
        }
        let Some(fm) = fm else { return };
        for key in ["type", "date", "title"] {
            match fm.get(key) {
                Some(f) if f.is_list || !f.value.trim().is_empty() => {}
                _ => self.add(
                    path,
                    1,
                    format!("frontmatter key {} is required", quote(key)),
                ),
            }
        }
        if let Some(f) = fm
            .get("type")
            .filter(|f| !f.value.is_empty() && f.value != want_type)
        {
            self.add(
                path,
                f.line,
                format!(
                    "type {} does not match folder (want {})",
                    quote(&f.value),
                    quote(want_type)
                ),
            );
        }
        if let Some(f) = fm.get("date").filter(|f| !f.value.is_empty()) {
            if !valid_date(&f.value) {
                self.add(
                    path,
                    f.line,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(&f.value)),
                );
            } else if let Some(d) = name_date.filter(|d| *d != f.value) {
                self.add(
                    path,
                    f.line,
                    format!("date {} differs from file name date {d}", f.value),
                );
            }
        }
        if let Some(f) = fm.get("attachments") {
            let items = if !f.is_list && !f.value.is_empty() {
                vec![f.value.clone()]
            } else {
                f.list.clone()
            };
            let pdir_fs = self.fs(pdir);
            for a in items {
                if !file_exists(&paths::join(&pdir_fs, &[&paths::from_slash(&a)])) {
                    self.add(
                        path,
                        f.line,
                        format!("attachment {} does not exist", quote(&a)),
                    );
                }
            }
        }
    }
}

/// Go `os.ReadDir`: entries sorted by name, with `is_dir` from the entry type
/// (symlinks are not followed).
fn read_dir_sorted(dir: &str) -> std::io::Result<Vec<(String, bool)>> {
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

/// Checks the tree under `root`. `person` restricts the check to one
/// `people/<id>` folder when non-empty. Violations are sorted by path, then
/// line, keeping discovery order within ties.
pub fn validate(root: &str, person: &str) -> Result<Vec<Violation>, Error> {
    let mut c = Checker {
        root: root.to_string(),
        vs: vec![],
    };
    let analytes = c.load_reference("reference/analytes.csv", ANALYTES_HEADER);
    let metrics = c.load_reference("reference/metrics.csv", METRICS_HEADER);

    let people_dir = c.fs("people");
    let entries = match read_dir_sorted(&people_dir) {
        Ok(entries) => entries,
        Err(err) => {
            return Err(Error::ReadPeople {
                dir: people_dir,
                err,
            });
        }
    };
    let mut found = false;
    for (name, is_dir) in entries {
        if !is_dir || (!person.is_empty() && name != person) {
            continue;
        }
        found = true;
        let pdir = format!("people/{name}");
        if !is_person_id(&name) {
            c.add(&pdir, 0, "person id must be lowercase ASCII kebab-case");
        }
        c.check_lab_results(&pdir, &analytes);
        c.check_measurements(&pdir, &metrics);
        c.check_events(&pdir);
    }
    if !person.is_empty() && !found {
        return Err(Error::PersonNotFound {
            person: person.to_string(),
            dir: people_dir,
        });
    }
    c.vs.sort_by(|a, b| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
    Ok(c.vs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names() {
        assert_eq!(
            event_name_date("2026-01-10_lab-check-up.md"),
            Some("2026-01-10")
        );
        assert_eq!(event_name_date("2026-01-10_a.md"), Some("2026-01-10"));
        assert_eq!(event_name_date("2026-01-10_.md"), None);
        assert_eq!(event_name_date("2026-01-10_Lab.md"), None);
        assert_eq!(event_name_date("2026-01-10-lab.md"), None);
        assert_eq!(event_name_date("2026-01-10_a.b.md"), None);
        assert_eq!(event_name_date("2026-1-100_ab.md"), None);
    }

    #[test]
    fn id_patterns() {
        assert!(is_id("ldl_c") && !is_id("LDL") && !is_id("") && !is_id("a-b"));
        assert!(is_person_id("ana-maria") && !is_person_id("ana_maria") && !is_person_id("Ana"));
    }
}
