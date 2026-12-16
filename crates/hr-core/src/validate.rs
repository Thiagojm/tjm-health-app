//! The record validator. The prototype rules are a line-by-line port of the
//! prototype's Go validator (`tools/validate/main.go`, retired after a
//! byte-for-byte parity check on Windows and Linux): messages, their order
//! and their line numbers are unchanged.
//! The schema v1 rules (problems, actions, analyses) and the schema v2
//! additions (`urgent` priority, analysis `kind`, AI actions sourced from
//! exams) are Rust-only; a folder below v2 keeps the v1 rules.
//!
//! The checks run over the structures `load` builds, so the app and the CLI
//! share one parser.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;

use crate::load::{fs_path, load};
use crate::model::{Event, Person, Record, Table};
use crate::paths;
use crate::primitives::{is_number, quote, utc_date, valid_date};
use crate::violation::Violation;

const ID_PATTERN: &str = "^[a-z0-9_]+$";
const KEBAB_ID_PATTERN: &str = "^[a-z0-9-]+$";

/// Conditions that prevent validation from running at all (exit code 2).
#[derive(Debug)]
pub enum Error {
    ReadPeople {
        dir: String,
        err: std::io::Error,
    },
    PersonNotFound {
        person: String,
        dir: String,
    },
    /// `.health/method.toml` exists but cannot be read or parsed.
    Method {
        path: String,
        msg: String,
    },
    /// The folder was written by a newer app (R10).
    SchemaTooNew {
        found: u32,
        supported: u32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::ReadPeople { dir, err } => write!(f, "reading {dir}: {err}"),
            Error::PersonNotFound { person, dir } => {
                write!(f, "person {} not found under {dir}", quote(person))
            }
            Error::Method { path, msg } => write!(f, "reading {path}: {msg}"),
            Error::SchemaTooNew { found, supported } => write!(
                f,
                "schema_version {found} in .health/method.toml is newer than this \
                 validator supports ({supported}); update the app"
            ),
        }
    }
}

impl std::error::Error for Error {}

fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// `^[a-z0-9-]+$`: person folders, problem and action ids.
fn is_kebab_id(s: &str) -> bool {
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

/// `YYYY-MM` or `YYYY-MM-DD` with a valid calendar value.
fn valid_month_or_date(s: &str) -> bool {
    match s.len() {
        7 => valid_date(&format!("{s}-01")),
        _ => valid_date(s),
    }
}

/// `YYYY`, `YYYY-MM` or `YYYY-MM-DD` with a valid calendar value.
fn valid_partial_date(s: &str) -> bool {
    match s.len() {
        4 => valid_date(&format!("{s}-01-01")),
        _ => valid_month_or_date(s),
    }
}

/// True when the slash path names something inside the folder `dir/`.
fn points_into(dir: &str, src: &str) -> bool {
    let mut segs = src.split('/').filter(|s| !s.is_empty() && *s != ".");
    segs.next() == Some(dir) && segs.clone().next().is_some() && segs.all(|s| s != "..")
}

/// True when the slash path names something inside `analyses/`.
fn points_into_analyses(src: &str) -> bool {
    points_into("analyses", src)
}

fn file_exists(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|m| !m.is_dir())
}

/// Accumulates violations for one run. Paths are kept relative to the root
/// (slash-separated, as reported) and turned into OS paths with Go's
/// lexical join when the file system is touched.
struct Checker<'a> {
    root: &'a str,
    /// `schema_version` of the folder: the v2 rules apply from 2.
    schema: u32,
    vs: Vec<Violation>,
}

impl Checker<'_> {
    fn add(&mut self, rel: &str, line: usize, msg: impl Into<String>) {
        self.vs.push(Violation {
            path: rel.to_string(),
            line,
            msg: msg.into(),
        });
    }

    /// Reports what made a CSV file or its records unusable.
    fn table_issues<T>(&mut self, t: &Table<T>) {
        for (line, msg) in &t.issues {
            self.add(&t.path, *line, msg.clone());
        }
    }

    /// Does `rel` (relative to the person folder) name an existing file?
    fn person_file_exists(&self, person: &Person, rel: &str) -> bool {
        file_exists(&paths::join(
            &fs_path(self.root, &person.path),
            &[&paths::from_slash(rel)],
        ))
    }

    fn reference_ids<T>(&mut self, t: &Table<T>, id: fn(&T) -> (usize, &str)) -> HashSet<String> {
        self.table_issues(t);
        let mut ids = HashSet::new();
        for row in &t.rows {
            let (line, id) = id(row);
            if !is_id(id) {
                self.add(
                    &t.path,
                    line,
                    format!("id {} must match {ID_PATTERN}", quote(id)),
                );
            } else if ids.contains(id) {
                self.add(&t.path, line, format!("duplicate id {}", quote(id)));
            }
            ids.insert(id.to_string());
        }
        ids
    }

    fn check_lab_results(&mut self, person: &Person, analytes: &HashSet<String>) {
        let t = &person.lab_results;
        let path = t.path.as_str();
        self.table_issues(t);
        let mut seen: HashMap<String, usize> = HashMap::new();
        for r in &t.rows {
            let ln = r.line;
            let date = &r.date;
            if !valid_date(date) {
                self.add(
                    path,
                    ln,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(date)),
                );
            }
            if r.analyte_id.is_empty() {
                self.add(path, ln, "analyte_id is required");
            } else if !analytes.contains(&r.analyte_id) {
                self.add(
                    path,
                    ln,
                    format!(
                        "analyte_id {} is not in reference/analytes.csv",
                        quote(&r.analyte_id)
                    ),
                );
            }
            if r.analyte_label.is_empty() {
                self.add(path, ln, "analyte_label is required");
            }
            if r.value.contains("(?)") {
                self.add(path, ln, "value must not contain (?); resolve it or leave value empty with notes starting with (?)");
            } else if r.value.is_empty() && !r.notes.starts_with("(?)") {
                self.add(
                    path,
                    ln,
                    "value is required (empty only when notes start with (?))",
                );
            }
            if !r.ref_low.is_empty() && !is_number(&r.ref_low) {
                self.add(
                    path,
                    ln,
                    format!("ref_low {} is not a number", quote(&r.ref_low)),
                );
            }
            if !r.ref_high.is_empty() && !is_number(&r.ref_high) {
                self.add(
                    path,
                    ln,
                    format!("ref_high {} is not a number", quote(&r.ref_high)),
                );
            }
            if !matches!(r.flag.as_str(), "" | "H" | "L" | "A") {
                self.add(
                    path,
                    ln,
                    format!("flag {} must be H, L, A or empty", quote(&r.flag)),
                );
            }
            if r.value_converted.is_empty() != r.unit_converted.is_empty() {
                self.add(
                    path,
                    ln,
                    "value_converted and unit_converted must be both filled or both empty",
                );
            }
            let src = &r.source_file;
            if src.is_empty() {
                self.add(path, ln, "source_file is required");
            } else {
                if !self.person_file_exists(person, src) {
                    self.add(
                        path,
                        ln,
                        format!("source_file {} does not exist", quote(src)),
                    );
                }
                if let Some(d) = event_name_date(&paths::base(src))
                    && valid_date(date)
                    && d != date
                {
                    self.add(
                        path,
                        ln,
                        format!("date {date} differs from source_file date {d}"),
                    );
                }
            }
            let key = format!("{date}\0{}\0{src}", r.analyte_id);
            match seen.get(&key) {
                Some(&first) => self.add(
                    path,
                    ln,
                    format!("duplicate (date, analyte_id, source_file); first at line {first}"),
                ),
                None => {
                    seen.insert(key, ln);
                }
            }
        }
    }

    fn check_measurements(&mut self, person: &Person, metrics: &HashSet<String>) {
        let t = &person.measurements;
        let path = t.path.as_str();
        self.table_issues(t);
        let mut seen: HashMap<String, usize> = HashMap::new();
        for r in &t.rows {
            let ln = r.line;
            if !valid_date(&r.date) {
                self.add(
                    path,
                    ln,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(&r.date)),
                );
            }
            if r.metric.is_empty() {
                self.add(path, ln, "metric is required");
            } else if !metrics.contains(&r.metric) {
                self.add(
                    path,
                    ln,
                    format!(
                        "metric {} is not in reference/metrics.csv",
                        quote(&r.metric)
                    ),
                );
            }
            if !is_number(&r.value) {
                self.add(
                    path,
                    ln,
                    format!("value {} is not a number", quote(&r.value)),
                );
            }
            let key = format!("{}\0{}\0{}", r.date, r.metric, r.context);
            match seen.get(&key) {
                Some(&first) => self.add(
                    path,
                    ln,
                    format!("duplicate (date, metric, context); first at line {first}"),
                ),
                None => {
                    seen.insert(key, ln);
                }
            }
        }
    }

    fn check_event(&mut self, person: &Person, ev: &Event) {
        let path = ev.path.as_str();
        let name_date = event_name_date(&ev.name);
        if name_date.is_none() {
            self.add(path, 0, "file name must match YYYY-MM-DD_<kebab-desc>.md");
        }
        if let Some(e) = &ev.read_error {
            self.add(path, 0, format!("cannot read: {e}"));
            return;
        }
        for (line, msg) in &ev.problems {
            self.add(path, *line, msg.clone());
        }
        let Some(fm) = &ev.frontmatter else { return };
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
            .filter(|f| !f.value.is_empty() && f.value != ev.folder_type)
        {
            self.add(
                path,
                f.line,
                format!(
                    "type {} does not match folder (want {})",
                    quote(&f.value),
                    quote(ev.folder_type)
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
                std::slice::from_ref(&f.value)
            } else {
                f.list.as_slice()
            };
            for a in items {
                if !self.person_file_exists(person, a) {
                    self.add(
                        path,
                        f.line,
                        format!("attachment {} does not exist", quote(a)),
                    );
                }
            }
        }
        if self.schema >= 2
            && ev.folder_type == "analysis"
            && let Some(f) = fm.get("kind")
            && (f.is_list || !matches!(f.value.as_str(), "prevention" | "specific"))
        {
            let v = if f.is_list { "[…]" } else { f.value.as_str() };
            self.add(
                path,
                f.line,
                format!("kind {} must be prevention or specific", quote(v)),
            );
        }
    }

    /// `health-summary.md` from schema v4 (health summary spec §4.1): `type`,
    /// `title` and a `date` that is valid and not in the future. One day of
    /// slack covers local dates ahead of UTC.
    fn check_health_summary(&mut self, ev: &Event) {
        let path = ev.path.as_str();
        if let Some(e) = &ev.read_error {
            self.add(path, 0, format!("cannot read: {e}"));
            return;
        }
        for (line, msg) in &ev.problems {
            self.add(path, *line, msg.clone());
        }
        let Some(fm) = &ev.frontmatter else { return };
        for key in ["type", "date", "title"] {
            match fm.get(key) {
                Some(f) if !f.is_list && !f.value.trim().is_empty() => {}
                _ => self.add(
                    path,
                    1,
                    format!("frontmatter key {} is required", quote(key)),
                ),
            }
        }
        if let Some(f) = fm
            .get("type")
            .filter(|f| !f.value.is_empty() && f.value != ev.folder_type)
        {
            self.add(
                path,
                f.line,
                format!("type {} must be {}", quote(&f.value), quote(ev.folder_type)),
            );
        }
        if let Some(f) = fm.get("date").filter(|f| !f.value.is_empty()) {
            if !valid_date(&f.value) {
                self.add(
                    path,
                    f.line,
                    format!("invalid date {} (want YYYY-MM-DD)", quote(&f.value)),
                );
            } else if f.value > utc_date(1) {
                self.add(path, f.line, format!("date {} is in the future", f.value));
            }
        }
    }

    /// Reports a missing, malformed or duplicate kebab-case id; records the
    /// first line of each valid id in `seen`.
    fn kebab_id(&mut self, path: &str, line: usize, id: &str, seen: &mut HashMap<String, usize>) {
        if id.is_empty() {
            self.add(path, line, "id is required");
        } else if !is_kebab_id(id) {
            self.add(
                path,
                line,
                format!("id {} must match {KEBAB_ID_PATTERN}", quote(id)),
            );
        } else if let Some(&first) = seen.get(id) {
            self.add(
                path,
                line,
                format!("duplicate id {}; first at line {first}", quote(id)),
            );
        } else {
            seen.insert(id.to_string(), line);
        }
    }

    fn check_problems(&mut self, person: &Person) -> HashSet<String> {
        let t = &person.problems;
        let path = t.path.as_str();
        self.table_issues(t);
        let mut seen = HashMap::new();
        for r in &t.rows {
            let ln = r.line;
            self.kebab_id(path, ln, &r.id, &mut seen);
            if r.title.is_empty() {
                self.add(path, ln, "title is required");
            }
            if !matches!(r.kind.as_str(), "problem" | "finding") {
                self.add(
                    path,
                    ln,
                    format!("kind {} must be problem or finding", quote(&r.kind)),
                );
            }
            if !matches!(r.status.as_str(), "active" | "monitoring" | "resolved") {
                self.add(
                    path,
                    ln,
                    format!(
                        "status {} must be active, monitoring or resolved",
                        quote(&r.status)
                    ),
                );
            }
            for (col, v) in [("since", &r.since), ("resolved", &r.resolved)] {
                if !v.is_empty() && !valid_partial_date(v) {
                    self.add(
                        path,
                        ln,
                        format!(
                            "invalid {col} {} (want YYYY, YYYY-MM or YYYY-MM-DD)",
                            quote(v)
                        ),
                    );
                }
            }
            if r.status == "resolved" && r.resolved.is_empty() {
                self.add(path, ln, "resolved is required when status is resolved");
            } else if r.status != "resolved" && !r.resolved.is_empty() {
                self.add(path, ln, "resolved must be empty unless status is resolved");
            }
            if !r.source.is_empty() && !self.person_file_exists(person, &r.source) {
                self.add(
                    path,
                    ln,
                    format!("source {} does not exist", quote(&r.source)),
                );
            }
        }
        seen.into_keys().collect()
    }

    fn check_actions(&mut self, person: &Person, problem_ids: &HashSet<String>) {
        let t = &person.actions;
        let path = t.path.as_str();
        self.table_issues(t);
        let mut seen = HashMap::new();
        for r in &t.rows {
            let ln = r.line;
            self.kebab_id(path, ln, &r.id, &mut seen);
            if !valid_date(&r.created) {
                self.add(
                    path,
                    ln,
                    format!("invalid created {} (want YYYY-MM-DD)", quote(&r.created)),
                );
            }
            if r.action.is_empty() {
                self.add(path, ln, "action is required");
            }
            let priorities: &[&str] = if self.schema >= 2 {
                &["urgent", "high", "medium", "low"]
            } else {
                &["high", "medium", "low"]
            };
            let enums: [(&str, &str, &[&str]); 4] = [
                (
                    "category",
                    &r.category,
                    &[
                        "screening",
                        "exam",
                        "visit",
                        "medication",
                        "lifestyle",
                        "other",
                    ],
                ),
                ("priority", &r.priority, priorities),
                ("status", &r.status, &["open", "done", "dismissed"]),
                ("origin", &r.origin, &["ai", "user", "clinician"]),
            ];
            for (col, v, allowed) in enums {
                if !allowed.contains(&v) {
                    let (last, init) = allowed.split_last().expect("non-empty");
                    self.add(
                        path,
                        ln,
                        format!("{col} {} must be {} or {last}", quote(v), init.join(", ")),
                    );
                }
            }
            if !r.due.is_empty() && !valid_month_or_date(&r.due) {
                self.add(
                    path,
                    ln,
                    format!("invalid due {} (want YYYY-MM or YYYY-MM-DD)", quote(&r.due)),
                );
            }
            if r.source.is_empty() {
                if r.origin == "ai" {
                    self.add(path, ln, "source is required when origin is ai");
                }
            } else {
                if !self.person_file_exists(person, &r.source) {
                    self.add(
                        path,
                        ln,
                        format!("source {} does not exist", quote(&r.source)),
                    );
                }
                let (v2, v3) = (self.schema >= 2, self.schema >= 3);
                let allowed = points_into_analyses(&r.source)
                    || (v2 && points_into("exams", &r.source))
                    || (v3 && points_into("questions", &r.source));
                if r.origin == "ai" && !allowed {
                    let dirs = if v3 {
                        "analyses/, exams/ or questions/"
                    } else if v2 {
                        "analyses/ or exams/"
                    } else {
                        "analyses/"
                    };
                    self.add(
                        path,
                        ln,
                        format!(
                            "source {} must point into {dirs} when origin is ai",
                            quote(&r.source)
                        ),
                    );
                }
            }
            if !r.problem_id.is_empty() && !problem_ids.contains(&r.problem_id) {
                self.add(
                    path,
                    ln,
                    format!("problem_id {} is not in problems.csv", quote(&r.problem_id)),
                );
            }
        }
    }
}

/// Runs every rule over a loaded record. Violations are sorted by path, then
/// line, keeping discovery order within ties.
pub(crate) fn check(record: &Record) -> Vec<Violation> {
    let mut c = Checker {
        root: &record.root,
        schema: record.schema_version,
        vs: vec![],
    };
    let analytes = c.reference_ids(&record.reference.analytes, |r| (r.line, &r.id));
    let metrics = c.reference_ids(&record.reference.metrics, |r| (r.line, &r.id));
    for person in &record.people {
        if !is_kebab_id(&person.id) {
            c.add(
                &person.path,
                0,
                "person id must be lowercase ASCII kebab-case",
            );
        }
        c.check_lab_results(person, &analytes);
        c.check_measurements(person, &metrics);
        for ev in &person.events {
            c.check_event(person, ev);
        }
        if c.schema >= 4
            && let Some(ev) = &person.health_summary
        {
            c.check_health_summary(ev);
        }
        let problem_ids = c.check_problems(person);
        c.check_actions(person, &problem_ids);
    }
    c.vs.sort_by(|a, b| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
    c.vs
}

/// Checks the tree under `root`. `person` restricts the check to one
/// `people/<id>` folder when non-empty.
pub fn validate(root: &str, person: &str) -> Result<Vec<Violation>, Error> {
    let person = (!person.is_empty()).then_some(person);
    Ok(load(root, person)?.violations)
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
        assert!(is_kebab_id("ana-maria") && !is_kebab_id("ana_maria") && !is_kebab_id("Ana"));
    }

    #[test]
    fn partial_dates() {
        for ok in ["2019", "2019-02", "2024-02-29"] {
            assert!(valid_partial_date(ok), "{ok}");
        }
        for bad in ["19", "2019-13", "2019-2", "2023-02-29", "2019-02-1", "abcd"] {
            assert!(!valid_partial_date(bad), "{bad}");
        }
        assert!(valid_month_or_date("2027-03") && !valid_month_or_date("2027"));
    }

    #[test]
    fn analyses_paths() {
        assert!(points_into_analyses("analyses/2026-12-12_review.md"));
        assert!(points_into_analyses("./analyses/x.md"));
        assert!(!points_into_analyses("analyses/"));
        assert!(!points_into_analyses("analyses/../visits/x.md"));
        assert!(!points_into_analyses("visits/x.md"));
    }
}
