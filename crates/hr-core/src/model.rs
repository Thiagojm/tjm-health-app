//! The parsed record: what `load` returns and what the checks and the
//! dashboard read. Rows keep their CSV text as is; nothing is converted.

use crate::frontmatter::Frontmatter;
use crate::violation::Violation;

/// Declares a CSV row type whose fields are the header columns, in order.
macro_rules! csv_row {
    ($(#[$m:meta])* $name:ident { $($field:ident),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            /// Line where the record starts (1-based, header is line 1).
            pub line: usize,
            $(pub $field: String,)+
        }

        impl $name {
            pub const HEADER: &'static [&'static str] = &[$(stringify!($field)),+];

            pub(crate) fn from_fields(line: usize, fields: Vec<String>) -> Self {
                let mut it = fields.into_iter();
                $name { line, $($field: it.next().unwrap_or_default(),)+ }
            }
        }
    };
}

#[rustfmt::skip]
csv_row!(
    /// A row of `reference/analytes.csv`.
    Analyte { id, label_pt, synonyms, default_unit, panel, loinc }
);
#[rustfmt::skip]
csv_row!(
    /// A row of `reference/metrics.csv`.
    Metric { id, label_pt, default_unit }
);
#[rustfmt::skip]
csv_row!(
    /// A row of `people/<id>/exams/labs/lab-results.csv`.
    LabResult {
        date, analyte_id, analyte_label, value, unit, ref_low, ref_high, ref_text, flag,
        value_converted, unit_converted, lab, source_file, notes,
    }
);
#[rustfmt::skip]
csv_row!(
    /// A row of `people/<id>/measurements.csv`.
    Measurement { date, metric, value, unit, context, source, notes }
);
#[rustfmt::skip]
csv_row!(
    /// A row of `people/<id>/problems.csv` (schema v1).
    Problem { id, title, kind, status, since, resolved, source, notes }
);
#[rustfmt::skip]
csv_row!(
    /// A row of `people/<id>/actions.csv` (schema v1).
    Action { id, created, action, category, priority, due, status, origin, source, problem_id, notes }
);

/// One CSV file. `rows` holds only the records with the header's field
/// count; everything that made the file or a record unusable is in `issues`
/// as (line, message), in reading order.
#[derive(Debug, Clone)]
pub struct Table<T> {
    /// Path relative to the record root, slash-separated.
    pub path: String,
    pub issues: Vec<(usize, String)>,
    pub rows: Vec<T>,
}

#[derive(Debug, Clone)]
pub struct Reference {
    pub analytes: Table<Analyte>,
    pub metrics: Table<Metric>,
}

/// An event note (`exams/**`, `visits/`, `analyses/`).
#[derive(Debug, Clone)]
pub struct Event {
    /// Path relative to the record root, slash-separated.
    pub path: String,
    /// File name.
    pub name: String,
    /// The `type` its folder requires.
    pub folder_type: &'static str,
    /// Set when the file could not be read; nothing else is then known.
    pub read_error: Option<String>,
    /// Frontmatter problems as (line, message).
    pub problems: Vec<(usize, String)>,
    /// `None` when the file has no usable frontmatter.
    pub frontmatter: Option<Frontmatter>,
}

impl Event {
    /// A scalar frontmatter value, when present.
    pub fn get(&self, key: &str) -> Option<&str> {
        let f = self.frontmatter.as_ref()?.get(key)?;
        (!f.is_list).then_some(f.value.as_str())
    }
}

/// A `timeline.md` line `- YYYY-MM-DD — type — title — [file](path)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineEntry {
    pub line: usize,
    pub date: String,
    pub kind: String,
    pub title: String,
    /// Link target relative to the person folder, when the line has one.
    pub link: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Person {
    /// Folder name under `people/`.
    pub id: String,
    /// `people/<id>`.
    pub path: String,
    pub lab_results: Table<LabResult>,
    pub measurements: Table<Measurement>,
    pub events: Vec<Event>,
    pub problems: Table<Problem>,
    pub actions: Table<Action>,
    pub timeline: Vec<TimelineEntry>,
    /// `health-summary.md`, when present (checked from schema v4).
    pub health_summary: Option<Event>,
}

#[derive(Debug, Clone)]
pub struct Record {
    pub root: String,
    /// From `.health/method.toml`; 0 when the folder has none (prototype format).
    pub schema_version: u32,
    pub reference: Reference,
    pub people: Vec<Person>,
    /// Names of the files directly under `inbox/`, sorted (dot files excluded).
    pub inbox_files: Vec<String>,
    pub inbox_count: usize,
    /// All violations, sorted as the CLI prints them.
    pub violations: Vec<Violation>,
}
