//! Read-only dashboard data (spec §4.7). Everything is rebuilt from the
//! files on each call; the series-building rules live here so they are
//! unit-tested in Rust.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use hr_core::method::{self, LabelKind};
use hr_core::model::{self, Event, LabResult, Person};
use hr_core::{plan, primitives};
use serde::Serialize;

use crate::error::AppError;

// ------------------------------------------------------------------ overview

#[derive(Debug, Clone, Serialize)]
pub struct ActionView {
    pub id: String,
    pub action: String,
    pub category: String,
    pub priority: String,
    pub due: String,
    pub overdue: bool,
    pub origin: String,
    /// Root-relative path of `source`, when set.
    pub source: Option<String>,
    pub problem_id: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProblemView {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub since: String,
    pub source: Option<String>,
    pub notes: String,
}

/// An entry of the timeline: an event file, or a `timeline.md` line.
#[derive(Debug, Clone, Serialize)]
pub struct TimelineItem {
    pub date: String,
    pub kind: String,
    pub title: String,
    /// Root-relative Markdown document, when there is one.
    pub path: Option<String>,
    /// Root-relative attachments listed in the frontmatter.
    pub attachments: Vec<String>,
    /// True for lines read from `timeline.md` only.
    pub from_timeline: bool,
    /// Frontmatter `kind` of an analysis (`prevention`, `specific`), when set.
    pub analysis_kind: Option<String>,
}

// ----------------------------------------------------------------------- labs

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Point {
    pub date: String,
    pub value: f64,
    /// `<`, `<=`, `>` or `>=` when the recorded value is a bound.
    pub comparator: Option<String>,
    pub flag: String,
    /// Reference bounds of this row, in the main unit; `None` when absent or
    /// when the value comes from `value_converted` (bounds are not converted).
    pub ref_low: Option<f64>,
    pub ref_high: Option<f64>,
    pub converted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabRow {
    pub date: String,
    pub label: String,
    pub value: String,
    pub unit: String,
    pub reference: String,
    pub flag: String,
    pub lab: String,
    pub source: Option<String>,
    pub notes: String,
    /// Why the row is not in the chart, if it is not: `qualitative` or
    /// `unit` (the UI shows the text).
    pub off_chart: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnalyteSeries {
    pub id: String,
    pub label: String,
    /// English label of a shipped analyte id, for the English UI (Phase 4C).
    pub label_en: Option<String>,
    /// Other names from the reference table, for the labs filter.
    pub synonyms: Vec<String>,
    pub unit: String,
    pub points: Vec<Point>,
    pub rows: Vec<LabRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panel {
    pub panel: String,
    pub analytes: Vec<AnalyteSeries>,
}

// --------------------------------------------------------------- measurements

#[derive(Debug, Clone, Serialize)]
pub struct MetricLine {
    pub metric: String,
    pub label: String,
    pub label_en: Option<String>,
    pub points: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MeasurementRow {
    pub date: String,
    pub metric: String,
    pub metric_en: Option<String>,
    pub value: String,
    pub unit: String,
    pub context: String,
    pub source: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricChart {
    pub id: String,
    pub label: String,
    pub label_en: Option<String>,
    pub unit: String,
    pub lines: Vec<MetricLine>,
    pub rows: Vec<MeasurementRow>,
}

// --------------------------------------------------------------------- person

#[derive(Debug, Clone, Serialize)]
pub struct PersonData {
    pub id: String,
    pub actions: Vec<ActionView>,
    pub problems: Vec<ProblemView>,
    /// Analyses, newest first.
    pub analyses: Vec<TimelineItem>,
    /// Health questions (`questions/`), newest first.
    pub questions: Vec<TimelineItem>,
    pub timeline: Vec<TimelineItem>,
    pub labs: Vec<Panel>,
    pub measurements: Vec<MetricChart>,
    pub violations: Vec<String>,
    pub onboarding: Onboarding,
    pub imaging: Vec<ImagingItem>,
}

/// The local date sent by the UI, or the UTC date when it is not a valid
/// `YYYY-MM-DD` (due dates are compared by slicing it).
pub fn local_or_utc(today: String) -> String {
    if primitives::valid_date(&today) {
        today
    } else {
        primitives::utc_date(0)
    }
}

/// Loads one person and builds every dashboard view.
pub fn load_person(root: &Path, id: &str, today: &str) -> Result<PersonData, AppError> {
    let root_s = root.to_string_lossy();
    let record = hr_core::load(&root_s, Some(id))?;
    let person = record.people.first().ok_or_else(|| {
        AppError::new("person.not_found", format!("pessoa não encontrada: {id}")).with("id", id)
    })?;
    let (analyses, timeline) = timeline(person);
    let questions = event_files(&timeline, "question");
    let language = plan::read_config(root)
        .map(|c| c.record.language)
        .unwrap_or_else(|_| "pt-BR".into());
    Ok(PersonData {
        id: person.id.clone(),
        actions: open_actions(person, today),
        problems: current_problems(person),
        analyses,
        questions,
        timeline,
        labs: lab_panels(&record.reference.analytes.rows, person),
        measurements: measurement_charts(&record.reference.metrics.rows, person),
        violations: record.violations.iter().map(|v| v.to_string()).collect(),
        onboarding: onboarding(root, person),
        imaging: imaging(root, person, &language),
    })
}

// -------------------------------------------------------------------- imaging

/// Conclusion headings, the record language's first (roadmap phase 4 R18).
/// The other one is the fallback: after a record language change, the
/// reports written before it keep their language (R17).
fn conclusion_headings(language: &str) -> [&'static str; 2] {
    if language == "en" {
        ["Conclusion", "Conclusão"]
    } else {
        ["Conclusão", "Conclusion"]
    }
}
/// Longest conclusion excerpt, in characters.
const EXCERPT_MAX: usize = 300;

/// One imaging report for the "Imagem" tab (roadmap phase 2 spec §4.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImagingItem {
    pub date: String,
    pub title: String,
    /// Root-relative report.
    pub path: String,
    /// Root-relative attachments listed in the frontmatter.
    pub attachments: Vec<String>,
    /// File stem after `YYYY-MM-DD_`, lower-cased (`us-abdomen`).
    pub exam: String,
    /// One-paragraph excerpt of the conclusion; empty when there is none.
    pub conclusion: String,
    /// Path of the newest earlier report of the same exam.
    pub previous: Option<String>,
}

/// `2026-03-10_US-Abdomen.md` → `us-abdomen`.
fn exam_slug(name: &str) -> String {
    let stem = name.strip_suffix(".md").unwrap_or(name);
    let stem = match stem.split_once('_') {
        Some((date, rest)) if hr_core::primitives::valid_date(date) => rest,
        _ => stem,
    };
    stem.to_lowercase()
}

/// A Markdown heading line's text, when `line` is one.
fn heading_text(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let rest = t.trim_start_matches('#');
    (rest.len() < t.len() && (rest.is_empty() || rest.starts_with(' '))).then(|| rest.trim())
}

/// Drops `*` and `_` emphasis markers; underscores inside words stay.
fn strip_emphasis(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == '*' {
            continue;
        }
        if c == '_' {
            let word = |j: Option<usize>| {
                j.and_then(|j| chars.get(j))
                    .is_some_and(|c| c.is_alphanumeric())
            };
            if !(word(i.checked_sub(1)) && word(Some(i + 1))) {
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// The text under the `heading` section of a Markdown body, as one
/// paragraph of at most `EXCERPT_MAX` characters cut on a word boundary.
fn conclusion(body: &str, heading: &str) -> String {
    let mut lines = body.lines();
    if !lines
        .by_ref()
        .any(|l| heading_text(l).is_some_and(|h| h.eq_ignore_ascii_case(heading)))
    {
        return String::new();
    }
    let text: Vec<String> = lines
        .take_while(|l| heading_text(l).is_none())
        .map(|l| {
            let l = l.trim_start();
            let l = l.trim_start_matches(['>', ' ']);
            strip_emphasis(l)
        })
        .collect();
    let text = text
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() || text == "—" || text == "-" {
        return String::new();
    }
    if text.chars().count() <= EXCERPT_MAX {
        return text;
    }
    let cut: String = text.chars().take(EXCERPT_MAX).collect();
    let cut = match cut.rfind(' ') {
        Some(i) if i > 0 => &cut[..i],
        _ => cut.as_str(),
    };
    format!("{}…", cut.trim_end_matches([',', ';', ':', '.', ' ']))
}

/// Reports under `exams/imaging/`, newest first (same date: by path).
pub fn imaging(root: &Path, person: &Person, language: &str) -> Vec<ImagingItem> {
    let headings = conclusion_headings(language);
    let mut items: Vec<ImagingItem> = person
        .events
        .iter()
        .filter(|e| e.folder_type == "imaging")
        .map(|e| {
            let t = event_item(person, e);
            let body = std::fs::read_to_string(root.join(&e.path))
                .map(|text| {
                    let body = body_after_frontmatter(&text);
                    headings
                        .iter()
                        .map(|h| conclusion(body, h))
                        .find(|c| !c.is_empty())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            ImagingItem {
                date: t.date,
                title: t.title,
                path: e.path.clone(),
                attachments: t.attachments,
                exam: exam_slug(&e.name),
                conclusion: body,
                previous: None,
            }
        })
        .collect();
    items.sort_by(|a, b| (&b.date, &b.path).cmp(&(&a.date, &a.path)));
    for i in 0..items.len() {
        items[i].previous = items[i + 1..]
            .iter()
            .find(|o| o.exam == items[i].exam)
            .map(|o| o.path.clone());
    }
    items
}

// ----------------------------------------------------------------- onboarding

/// Interview blocks of the onboarding checklist (roadmap phase 2 spec §4.2):
/// block key → the person files that block fills. The keys only identify
/// progress; one request covers the whole interview.
pub const INTERVIEW_BLOCKS: [(&str, &[&str]); 5] = [
    ("interview_personal", &["01-personal-data.md"]),
    ("interview_history", &["02-past-history.md"]),
    ("interview_family", &["03-family-history.md"]),
    (
        "interview_medications",
        &["04-medications.md", "05-allergies-vaccines.md"],
    ),
    ("interview_habits", &["06-habits.md", "07-measurements.md"]),
];

/// Onboarding progress read from the files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Onboarding {
    /// Interview block key → every file of the block differs from its skeleton.
    pub blocks: BTreeMap<String, bool>,
    /// `lab-results.csv` has a row, or a document exists under `exams/`.
    pub has_exams: bool,
    /// A file exists in `analyses/`.
    pub has_analysis: bool,
}

/// Line endings and trailing whitespace do not count as an edit.
fn normalized(text: &str) -> String {
    text.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

/// A person file counts as filled when it differs from `templates/person/`;
/// without a template (an adopted folder) it must exist and not be empty.
fn filled(root: &Path, person: &Person, file: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join(&person.path).join(file)) else {
        return false;
    };
    match std::fs::read_to_string(root.join("templates/person").join(file)) {
        Ok(skeleton) => normalized(&text) != normalized(&skeleton),
        Err(_) => !text.trim().is_empty(),
    }
}

pub fn onboarding(root: &Path, person: &Person) -> Onboarding {
    let exams = format!("{}/exams/", person.path);
    let has_analysis = std::fs::read_dir(root.join(&person.path).join("analyses"))
        .map(|dir| {
            dir.flatten()
                .any(|e| !e.file_name().to_string_lossy().starts_with('.'))
        })
        .unwrap_or(false);
    Onboarding {
        blocks: INTERVIEW_BLOCKS
            .iter()
            .map(|(key, files)| {
                let done = files.iter().all(|f| filled(root, person, f));
                (key.to_string(), done)
            })
            .collect(),
        has_exams: !person.lab_results.rows.is_empty()
            || person.events.iter().any(|e| e.path.starts_with(&exams)),
        has_analysis,
    }
}

fn in_person(person: &Person, rel: &str) -> Option<String> {
    let rel = rel.trim();
    (!rel.is_empty()).then(|| format!("{}/{}", person.path, rel))
}

fn priority_rank(p: &str) -> u8 {
    match p {
        "urgent" => 0,
        "high" => 1,
        "medium" => 2,
        "low" => 3,
        _ => 4,
    }
}

/// A `due` of `YYYY-MM` is overdue once that month has passed.
pub fn is_overdue(due: &str, today: &str) -> bool {
    match due.len() {
        7 => due < &today[..7],
        10 => due < today,
        _ => false,
    }
}

/// Open actions: overdue first, then priority (urgent first), then due date
/// (empty last) — roadmap phase 3 spec §4.3.
pub fn open_actions(person: &Person, today: &str) -> Vec<ActionView> {
    let mut v: Vec<ActionView> = person
        .actions
        .rows
        .iter()
        .filter(|a| a.status == "open")
        .map(|a| ActionView {
            id: a.id.clone(),
            action: a.action.clone(),
            category: a.category.clone(),
            priority: a.priority.clone(),
            due: a.due.clone(),
            overdue: is_overdue(&a.due, today),
            origin: a.origin.clone(),
            source: in_person(person, &a.source),
            problem_id: a.problem_id.clone(),
            notes: a.notes.clone(),
        })
        .collect();
    v.sort_by(|a, b| {
        b.overdue
            .cmp(&a.overdue)
            .then_with(|| priority_rank(&a.priority).cmp(&priority_rank(&b.priority)))
            .then_with(|| a.due.is_empty().cmp(&b.due.is_empty()))
            .then_with(|| a.due.cmp(&b.due))
    });
    v
}

fn current_problems(person: &Person) -> Vec<ProblemView> {
    person
        .problems
        .rows
        .iter()
        .filter(|p| p.status == "active" || p.status == "monitoring")
        .map(|p| ProblemView {
            id: p.id.clone(),
            title: p.title.clone(),
            kind: p.kind.clone(),
            status: p.status.clone(),
            since: p.since.clone(),
            source: in_person(person, &p.source),
            notes: p.notes.clone(),
        })
        .collect()
}

fn event_item(person: &Person, e: &Event) -> TimelineItem {
    let attachments = e
        .frontmatter
        .as_ref()
        .and_then(|f| f.get("attachments"))
        .map(|f| {
            if f.is_list {
                f.list.clone()
            } else {
                vec![f.value.clone()]
            }
        })
        .unwrap_or_default()
        .into_iter()
        .filter_map(|a| in_person(person, &a))
        .collect();
    TimelineItem {
        date: e.get("date").unwrap_or_default().to_string(),
        kind: e.get("type").unwrap_or(e.folder_type).to_string(),
        title: e.get("title").unwrap_or(&e.name).to_string(),
        path: Some(e.path.clone()),
        attachments,
        from_timeline: false,
        analysis_kind: (e.folder_type == "analysis")
            .then(|| e.get("kind"))
            .flatten()
            .filter(|k| !k.is_empty())
            .map(str::to_string),
    }
}

/// (analyses newest first, full timeline newest first). `timeline.md` lines
/// whose link points to a listed event file are dropped as duplicates.
pub fn timeline(person: &Person) -> (Vec<TimelineItem>, Vec<TimelineItem>) {
    let mut items: Vec<TimelineItem> = person
        .events
        .iter()
        .map(|e| event_item(person, e))
        .collect();
    let known: HashSet<String> = items.iter().filter_map(|i| i.path.clone()).collect();
    for t in &person.timeline {
        let path = t.link.as_deref().and_then(|l| in_person(person, l));
        if path.as_ref().is_some_and(|p| known.contains(p)) {
            continue;
        }
        items.push(TimelineItem {
            date: t.date.clone(),
            kind: t.kind.clone(),
            title: t.title.clone(),
            path: path.filter(|p| p.ends_with(".md")),
            attachments: vec![],
            from_timeline: true,
            analysis_kind: None,
        });
    }
    items.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
    let analyses = event_files(&items, "analysis");
    (analyses, items)
}

/// The timeline items of one kind that are event files (not `timeline.md`
/// lines), in timeline order.
pub fn event_files(items: &[TimelineItem], kind: &str) -> Vec<TimelineItem> {
    items
        .iter()
        .filter(|i| i.kind == kind && !i.from_timeline)
        .cloned()
        .collect()
}

// ----------------------------------------------------------------- lab series

/// Parses a recorded value: a plain number, or a comparator and a number.
/// Anything else (qualitative text) is `None`.
pub fn parse_value(s: &str) -> Option<(Option<String>, f64)> {
    let s = s.trim();
    for op in ["<=", ">=", "≤", "≥", "<", ">"] {
        if let Some(rest) = s.strip_prefix(op) {
            let op = match op {
                "≤" => "<=",
                "≥" => ">=",
                o => o,
            };
            return number(rest.trim()).map(|n| (Some(op.to_string()), n));
        }
    }
    number(s).map(|n| (None, n))
}

fn number(s: &str) -> Option<f64> {
    if s.is_empty() || !hr_core::primitives::is_number(s) {
        return None;
    }
    s.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whether two units are the same, whatever the spelling of "microgram"
/// (`ug`, `mcg`, `µg` with either micro sign).
fn same_unit(a: &str, b: &str) -> bool {
    let rest = |u: &str| {
        (["ug", "mcg", "\u{b5}g", "\u{3bc}g"].iter())
            .find_map(|p| u.strip_prefix(p).map(str::to_string))
    };
    a == b || rest(a).is_some_and(|r| Some(r) == rest(b))
}

/// The analyte's main unit: `default_unit` if any row uses it, otherwise the
/// most frequent unit (first seen wins a tie).
pub fn main_unit(default_unit: &str, rows: &[&LabResult]) -> String {
    if !default_unit.is_empty() && rows.iter().any(|r| same_unit(&r.unit, default_unit)) {
        return default_unit.to_string();
    }
    let mut counts: Vec<(&str, usize)> = vec![];
    for r in rows.iter().filter(|r| !r.unit.is_empty()) {
        match counts.iter_mut().find(|(u, _)| same_unit(u, &r.unit)) {
            Some(c) => c.1 += 1,
            None => counts.push((&r.unit, 1)),
        }
    }
    let mut best: Option<(&str, usize)> = None;
    for c in counts {
        if best.is_none_or(|b| c.1 > b.1) {
            best = Some(c);
        }
    }
    best.map(|b| b.0.to_string()).unwrap_or_default()
}

fn reference_text(r: &LabResult) -> String {
    if !r.ref_text.is_empty() {
        return r.ref_text.clone();
    }
    match (r.ref_low.as_str(), r.ref_high.as_str()) {
        ("", "") => String::new(),
        (lo, "") => format!("≥ {lo}"),
        ("", hi) => format!("≤ {hi}"),
        (lo, hi) => format!("{lo}–{hi}"),
    }
}

/// Builds one analyte's series from its rows (§4.7 unit, comparator and
/// qualitative rules). Rows are sorted by date; the table keeps every row.
pub fn analyte_series(
    id: &str,
    label: &str,
    default_unit: &str,
    rows: &[&LabResult],
    person: &Person,
) -> AnalyteSeries {
    let mut rows: Vec<&LabResult> = rows.to_vec();
    rows.sort_by(|a, b| a.date.cmp(&b.date).then(a.line.cmp(&b.line)));
    let unit = main_unit(default_unit, &rows);
    let mut points = vec![];
    let mut table = vec![];
    for r in &rows {
        let mut off_chart = None;
        let parsed = parse_value(&r.value);
        if parsed.is_none() {
            off_chart = Some("qualitative".to_string());
        } else if same_unit(&r.unit, &unit)
            && let Some((comparator, value)) = parsed
        {
            points.push(Point {
                date: r.date.clone(),
                value,
                comparator,
                flag: r.flag.clone(),
                ref_low: number(&r.ref_low),
                ref_high: number(&r.ref_high),
                converted: false,
            });
        } else if same_unit(&r.unit_converted, &unit)
            && let Some((comparator, value)) = parse_value(&r.value_converted)
        {
            points.push(Point {
                date: r.date.clone(),
                value,
                comparator,
                flag: r.flag.clone(),
                ref_low: None,
                ref_high: None,
                converted: true,
            });
        } else {
            off_chart = Some("unit".to_string());
        }
        table.push(LabRow {
            date: r.date.clone(),
            label: r.analyte_label.clone(),
            value: r.value.clone(),
            unit: r.unit.clone(),
            reference: reference_text(r),
            flag: r.flag.clone(),
            lab: r.lab.clone(),
            source: in_person(person, &r.source_file),
            notes: r.notes.clone(),
            off_chart,
        });
    }
    AnalyteSeries {
        id: id.to_string(),
        label: label.to_string(),
        label_en: None,
        synonyms: vec![],
        unit,
        points,
        rows: table,
    }
}

/// Analytes grouped by the reference table's `panel`, in reference order;
/// analytes missing from the reference go to "outros".
pub fn lab_panels(reference: &[model::Analyte], person: &Person) -> Vec<Panel> {
    let mut by_analyte: BTreeMap<&str, Vec<&LabResult>> = BTreeMap::new();
    for r in &person.lab_results.rows {
        by_analyte.entry(r.analyte_id.as_str()).or_default().push(r);
    }
    let english = method::labels_en();
    let mut panels: Vec<Panel> = vec![];
    let mut push =
        |panel: &str, s: AnalyteSeries| match panels.iter_mut().find(|p| p.panel == panel) {
            Some(p) => p.analytes.push(s),
            None => panels.push(Panel {
                panel: panel.to_string(),
                analytes: vec![s],
            }),
        };
    for a in reference {
        if let Some(rows) = by_analyte.remove(a.id.as_str()) {
            let panel = if a.panel.is_empty() {
                "outros"
            } else {
                &a.panel
            };
            let mut series = analyte_series(&a.id, &a.label_pt, &a.default_unit, &rows, person);
            series.label_en = english.get(&(LabelKind::Analyte, a.id.clone())).cloned();
            series.synonyms = (a.synonyms.split('|').map(str::trim))
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect();
            push(panel, series);
        }
    }
    for (id, rows) in by_analyte {
        let label = rows[0].analyte_label.clone();
        push("outros", analyte_series(id, &label, "", &rows, person));
    }
    panels
}

// --------------------------------------------------------------- measurements

/// One chart per metric; `bp_systolic` and `bp_diastolic` share a chart.
pub fn measurement_charts(reference: &[model::Metric], person: &Person) -> Vec<MetricChart> {
    let labels: HashMap<&str, &model::Metric> =
        reference.iter().map(|m| (m.id.as_str(), m)).collect();
    let label = |id: &str| {
        labels
            .get(id)
            .map(|m| m.label_pt.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let english = method::labels_en();
    let label_en = |id: &str| english.get(&(LabelKind::Metric, id.to_string())).cloned();
    let mut charts: Vec<MetricChart> = vec![];
    let mut rows: Vec<&model::Measurement> = person.measurements.rows.iter().collect();
    rows.sort_by(|a, b| a.date.cmp(&b.date).then(a.line.cmp(&b.line)));
    for m in rows {
        let chart_id = if m.metric.starts_with("bp_") {
            "bp"
        } else {
            m.metric.as_str()
        };
        let idx = match charts.iter().position(|c| c.id == chart_id) {
            Some(i) => i,
            None => {
                charts.push(MetricChart {
                    id: chart_id.to_string(),
                    label: if chart_id == "bp" {
                        "Pressão arterial".into()
                    } else {
                        label(chart_id)
                    },
                    label_en: if chart_id == "bp" {
                        Some("Blood pressure".into())
                    } else {
                        label_en(chart_id)
                    },
                    unit: m.unit.clone(),
                    lines: vec![],
                    rows: vec![],
                });
                charts.len() - 1
            }
        };
        let chart = &mut charts[idx];
        if let Some(v) = number(&m.value) {
            let li = match chart.lines.iter().position(|l| l.metric == m.metric) {
                Some(i) => i,
                None => {
                    chart.lines.push(MetricLine {
                        metric: m.metric.clone(),
                        label: label(&m.metric),
                        label_en: label_en(&m.metric),
                        points: vec![],
                    });
                    chart.lines.len() - 1
                }
            };
            chart.lines[li].points.push((m.date.clone(), v));
        }
        chart.rows.push(MeasurementRow {
            date: m.date.clone(),
            metric: label(&m.metric),
            metric_en: label_en(&m.metric),
            value: m.value.clone(),
            unit: m.unit.clone(),
            context: m.context.clone(),
            source: m.source.clone(),
            notes: m.notes.clone(),
        });
    }
    charts
}

// ------------------------------------------------------------------ documents

#[derive(Debug, Clone, Serialize)]
pub struct Document {
    pub path: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub date: Option<String>,
    pub attachments: Vec<String>,
    /// Markdown body after the frontmatter.
    pub body: String,
}

/// Splits a Markdown file into frontmatter facts and body. `rel` is the
/// root-relative path; attachments are returned root-relative.
pub fn document(rel: &str, text: &str) -> Document {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (fm, _) = hr_core::frontmatter::parse(text);
    let body = body_after_frontmatter(text);
    let dir = rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    // Attachments are relative to the person folder (`people/<id>`).
    let person_dir: String = rel.split('/').take(2).collect::<Vec<_>>().join("/");
    let scalar = |k: &str| {
        fm.as_ref()
            .and_then(|f| f.get(k))
            .filter(|f| !f.is_list)
            .map(|f| f.value.clone())
    };
    let attachments = fm
        .as_ref()
        .and_then(|f| f.get("attachments"))
        .map(|f| {
            if f.is_list {
                f.list.clone()
            } else {
                vec![f.value.clone()]
            }
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|a| !a.trim().is_empty())
        .map(|a| {
            if rel.starts_with("people/") {
                format!("{person_dir}/{}", a.trim())
            } else {
                format!("{dir}/{}", a.trim())
            }
        })
        .collect();
    Document {
        path: rel.to_string(),
        kind: scalar("type"),
        title: scalar("title"),
        date: scalar("date"),
        attachments,
        body: body.to_string(),
    }
}

fn body_after_frontmatter(text: &str) -> &str {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return text;
    };
    if first.trim_end() != "---" {
        return text;
    }
    let mut offset = first.len();
    for l in lines {
        offset += l.len();
        if l.trim_end() == "---" {
            return &text[offset..];
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(date: &str, value: &str, unit: &str, conv: (&str, &str)) -> LabResult {
        LabResult {
            line: 2,
            date: date.into(),
            analyte_id: "a".into(),
            analyte_label: "A".into(),
            value: value.into(),
            unit: unit.into(),
            ref_low: "1".into(),
            ref_high: "".into(),
            ref_text: "".into(),
            flag: "".into(),
            value_converted: conv.0.into(),
            unit_converted: conv.1.into(),
            lab: "".into(),
            source_file: "exams/labs/x.md".into(),
            notes: "".into(),
        }
    }

    fn person() -> Person {
        fn t<T>(p: &str) -> model::Table<T> {
            model::Table {
                path: p.into(),
                issues: vec![],
                rows: vec![],
            }
        }
        Person {
            id: "ana".into(),
            path: "people/ana".into(),
            lab_results: t("l"),
            measurements: t("m"),
            events: vec![],
            problems: t("p"),
            actions: t("a"),
            timeline: vec![],
            health_summary: None,
        }
    }

    #[test]
    fn values() {
        assert_eq!(parse_value("13.5"), Some((None, 13.5)));
        assert_eq!(parse_value("<0.5"), Some((Some("<".into()), 0.5)));
        assert_eq!(parse_value("≥ 60"), Some((Some(">=".into()), 60.0)));
        assert_eq!(parse_value("Reagente"), None);
        assert_eq!(parse_value(""), None);
        assert_eq!(parse_value("13,5"), None);
    }

    #[test]
    fn unit_selection() {
        let a = row("2026-01-01", "1", "ng/mL", ("", ""));
        let b = row("2026-02-01", "2", "nmol/L", ("", ""));
        let c = row("2026-03-01", "3", "nmol/L", ("", ""));
        assert_eq!(main_unit("ng/mL", &[&a, &b, &c]), "ng/mL");
        assert_eq!(main_unit("ug/L", &[&a, &b, &c]), "nmol/L");
        assert_eq!(main_unit("", &[&a, &b]), "ng/mL");
        assert_eq!(main_unit("", &[]), "");
    }

    #[test]
    fn microgram_spellings_share_the_chart() {
        let rows = [
            row("2026-01-01", "90", "mcg/dL", ("", "")),
            row("2026-02-01", "95", "ug/dL", ("", "")),
            row("2026-03-01", "100", "\u{3bc}g/dL", ("", "")),
            row("2026-04-01", "1", "ug/mL", ("", "")),
            row("2026-05-01", "2", "mg/dL", ("", "")),
        ];
        let refs: Vec<&LabResult> = rows.iter().collect();
        let s = analyte_series("zinc", "Zinco", "\u{b5}g/dL", &refs, &person());
        assert_eq!(s.unit, "\u{b5}g/dL");
        assert_eq!(s.points.len(), 3);
        assert_eq!(s.points[1].ref_low, Some(1.0));
        assert!(!s.points[1].converted);
        assert_eq!(s.rows[1].unit, "ug/dL"); // verbatim
        assert_eq!(s.rows[3].off_chart.as_deref(), Some("unit"));
        assert_eq!(s.rows[4].off_chart.as_deref(), Some("unit"));
        assert_eq!(main_unit("", &refs[..2]), "mcg/dL");
    }

    #[test]
    fn series_rules() {
        let p = person();
        let rows = [
            row("2026-03-01", "62", "nmol/L", ("24.8", "ng/mL")),
            row("2026-01-01", "28", "ng/mL", ("", "")),
            row("2026-02-01", "<10", "ng/mL", ("", "")),
            row("2026-04-01", "Reagente", "", ("", "")),
            row("2026-05-01", "99", "mmol/L", ("", "")),
        ];
        let refs: Vec<&LabResult> = rows.iter().collect();
        let s = analyte_series("vitd", "Vitamina D", "ng/mL", &refs, &p);
        assert_eq!(s.unit, "ng/mL");
        let dates: Vec<&str> = s.points.iter().map(|p| p.date.as_str()).collect();
        assert_eq!(dates, ["2026-01-01", "2026-02-01", "2026-03-01"]);
        assert_eq!(s.points[0].ref_low, Some(1.0));
        assert_eq!(s.points[0].ref_high, None);
        assert_eq!(s.points[1].comparator.as_deref(), Some("<"));
        assert!(s.points[2].converted);
        assert_eq!(s.points[2].value, 24.8);
        assert_eq!(s.points[2].ref_low, None);
        assert_eq!(s.rows.len(), 5);
        assert_eq!(s.rows[3].off_chart.as_deref(), Some("qualitative"));
        assert_eq!(s.rows[4].off_chart.as_deref(), Some("unit"));
        assert_eq!(s.rows[0].reference, "≥ 1");
        assert_eq!(
            s.rows[0].source.as_deref(),
            Some("people/ana/exams/labs/x.md")
        );
    }

    #[test]
    fn analyte_synonyms() {
        let mut p = person();
        for id in ["hemoglobin", "unknown"] {
            let mut r = row("2026-01-01", "1", "g/dL", ("", ""));
            r.analyte_id = id.into();
            p.lab_results.rows.push(r);
        }
        let reference = [model::Analyte {
            line: 2,
            id: "hemoglobin".into(),
            label_pt: "Hemoglobina".into(),
            synonyms: "Hb| Hgb |".into(),
            default_unit: "".into(),
            panel: "cbc".into(),
            loinc: "".into(),
        }];
        let panels = lab_panels(&reference, &p);
        assert_eq!(panels[0].analytes[0].synonyms, ["Hb", "Hgb"]);
        assert!(panels[1].analytes[0].synonyms.is_empty());
    }

    /// Shipped ids carry their English label; a user-added id does not, so the
    /// English UI shows its `label_pt` (Phase 4C, R14).
    #[test]
    fn english_labels() {
        let analyte = |id: &str, label: &str| model::Analyte {
            line: 2,
            id: id.into(),
            label_pt: label.into(),
            synonyms: "".into(),
            default_unit: "".into(),
            panel: "cbc".into(),
            loinc: "".into(),
        };
        let mut p = person();
        for id in ["hemoglobin", "minha_dosagem"] {
            let mut r = row("2026-01-01", "1", "g/dL", ("", ""));
            r.analyte_id = id.into();
            p.lab_results.rows.push(r);
        }
        let reference = [
            analyte("hemoglobin", "Hemoglobina"),
            analyte("minha_dosagem", "Minha dosagem"),
        ];
        let panels = lab_panels(&reference, &p);
        let got: Vec<(&str, Option<&str>)> = panels[0]
            .analytes
            .iter()
            .map(|a| (a.label.as_str(), a.label_en.as_deref()))
            .collect();
        assert_eq!(
            got,
            [("Hemoglobina", Some("Hemoglobin")), ("Minha dosagem", None)]
        );

        let metric = |id: &str, label: &str| model::Metric {
            line: 2,
            id: id.into(),
            label_pt: label.into(),
            default_unit: "".into(),
        };
        for (metric_id, value) in [("weight", "70"), ("bp_systolic", "120")] {
            p.measurements.rows.push(model::Measurement {
                line: 2,
                date: "2026-01-01".into(),
                metric: metric_id.into(),
                value: value.into(),
                unit: "".into(),
                context: "".into(),
                source: "".into(),
                notes: "".into(),
            });
        }
        let charts = measurement_charts(
            &[
                metric("weight", "Peso"),
                metric("bp_systolic", "PA sistólica"),
            ],
            &p,
        );
        assert_eq!(charts[0].label_en.as_deref(), Some("Weight"));
        assert_eq!(charts[0].rows[0].metric_en.as_deref(), Some("Weight"));
        assert_eq!(charts[1].label, "Pressão arterial");
        assert_eq!(charts[1].label_en.as_deref(), Some("Blood pressure"));
        assert_eq!(charts[1].lines[0].label_en.as_deref(), Some("Systolic BP"));
    }

    #[test]
    fn overdue() {
        assert!(is_overdue("2026-05", "2026-06-15"));
        assert!(!is_overdue("2026-06", "2026-06-15"));
        assert!(is_overdue("2026-06-14", "2026-06-15"));
        assert!(!is_overdue("", "2026-06-15"));
    }

    #[test]
    fn local_date_is_used_when_valid() {
        assert_eq!(local_or_utc("2026-06-15".into()), "2026-06-15");
        for bad in ["", "2026", "2026-13-01", "15/06/2026"] {
            assert!(primitives::valid_date(&local_or_utc(bad.into())), "{bad}");
        }
    }

    /// Every lab panel of the shipped reference has a name in both UI languages.
    #[test]
    fn panels_are_translated() {
        let reference = include_str!("../../../method/reference/analytes.csv");
        let catalogs = [
            ("pt-BR", include_str!("../../src/lib/i18n/pt-BR.ts")),
            ("en", include_str!("../../src/lib/i18n/en.ts")),
        ];
        let panels: HashSet<&str> = reference
            .lines()
            .skip(1)
            .filter_map(|l| l.split(',').nth(4))
            .collect();
        assert!(panels.contains("cbc"));
        for (lang, catalog) in catalogs {
            for p in &panels {
                assert!(
                    catalog.contains(&format!("\"panel.{p}\":")),
                    "{lang}: panel.{p}"
                );
            }
        }
    }

    #[test]
    fn onboarding_progress() {
        let root = std::env::temp_dir().join(format!("hr-onboarding-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("people/ana");
        let tpl = root.join("templates/person");
        std::fs::create_dir_all(dir.join("analyses")).unwrap();
        std::fs::create_dir_all(&tpl).unwrap();
        for (_, files) in INTERVIEW_BLOCKS {
            for f in files {
                std::fs::write(tpl.join(f), "# T\n\n| a |\n").unwrap();
                std::fs::write(dir.join(f), "# T\n\n| a |\n").unwrap();
            }
        }
        std::fs::write(dir.join("analyses/.gitkeep"), "").unwrap();
        let mut p = person();
        let o = onboarding(&root, &p);
        assert!(o.blocks.values().all(|done| !done) && o.blocks.len() == 5);
        assert!(!o.has_exams && !o.has_analysis);

        // CRLF and trailing spaces are not an edit.
        std::fs::write(
            dir.join("01-personal-data.md"),
            "# T  \r\n\r\n| a |\r\n\r\n",
        )
        .unwrap();
        assert!(!onboarding(&root, &p).blocks["interview_personal"]);
        // A real edit is.
        std::fs::write(dir.join("01-personal-data.md"), "# T\n\n| Ana |\n").unwrap();
        assert!(onboarding(&root, &p).blocks["interview_personal"]);
        // A two-file block needs both files.
        std::fs::write(dir.join("04-medications.md"), "# T\n\n| x |\n").unwrap();
        assert!(!onboarding(&root, &p).blocks["interview_medications"]);
        std::fs::write(dir.join("05-allergies-vaccines.md"), "# T\n\n| y |\n").unwrap();
        assert!(onboarding(&root, &p).blocks["interview_medications"]);
        // Missing template: done when the person file is non-empty.
        std::fs::remove_file(tpl.join("03-family-history.md")).unwrap();
        assert!(onboarding(&root, &p).blocks["interview_family"]);
        std::fs::write(dir.join("03-family-history.md"), " \n").unwrap();
        assert!(!onboarding(&root, &p).blocks["interview_family"]);
        // Missing person file: not done.
        std::fs::remove_file(dir.join("02-past-history.md")).unwrap();
        assert!(!onboarding(&root, &p).blocks["interview_history"]);

        std::fs::write(dir.join("analyses/2026-06-20_review.md"), "x").unwrap();
        assert!(onboarding(&root, &p).has_analysis);
        p.lab_results
            .rows
            .push(row("2026-01-01", "1", "", ("", "")));
        assert!(onboarding(&root, &p).has_exams);
        p.lab_results.rows.clear();
        p.events.push(Event {
            path: "people/ana/exams/imaging/2026-02-01_us-abdomen.md".into(),
            name: "2026-02-01_us-abdomen.md".into(),
            folder_type: "imaging",
            read_error: None,
            problems: vec![],
            frontmatter: None,
        });
        assert!(onboarding(&root, &p).has_exams);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn imaging_slug_and_conclusion() {
        assert_eq!(exam_slug("2026-03-10_US-Abdomen.md"), "us-abdomen");
        assert_eq!(exam_slug("laudo_rm.md"), "laudo_rm");
        assert_eq!(exam_slug("2026-03-10.md"), "2026-03-10");

        let body = "# Exame\n\n## Achados\n\nx\n\n## Conclusão\n\n> **Fígado** com\n> esteatose _leve_; snake_case.\n\n## Medidas\n\ny\n";
        assert_eq!(
            conclusion(body, "Conclusão"),
            "Fígado com esteatose leve; snake_case."
        );
        assert_eq!(
            conclusion("## Conclusão\n\n> —\n\n## Medidas\n", "Conclusão"),
            ""
        );
        assert_eq!(conclusion("## Achados\n\nx\n", "Conclusão"), "");
        // Last section runs to the end; `#` inside text is not a heading.
        assert_eq!(
            conclusion("### Conclusão\nNormal.#1\n", "Conclusão"),
            "Normal.#1"
        );

        let long = format!("## Conclusão\n\n{}\n", "palavra ".repeat(60));
        let c = conclusion(&long, "Conclusão");
        assert!(c.ends_with("palavra…"), "{c}");
        assert!(c.chars().count() <= EXCERPT_MAX + 1);
        // English records (R18): "Conclusion", the other heading as fallback.
        assert_eq!(
            conclusion(
                "## Findings\n\nx\n\n## Conclusion\n\nNormal study.\n",
                "Conclusion"
            ),
            "Normal study."
        );
        assert_eq!(conclusion_headings("en"), ["Conclusion", "Conclusão"]);
        assert_eq!(conclusion_headings("pt-BR"), ["Conclusão", "Conclusion"]);
    }

    fn action(id: &str, priority: &str, due: &str, status: &str) -> model::Action {
        model::Action {
            line: 2,
            id: id.into(),
            created: "2026-01-01".into(),
            action: id.into(),
            category: "exam".into(),
            priority: priority.into(),
            due: due.into(),
            status: status.into(),
            origin: "ai".into(),
            source: "analyses/2026-01-01_prevention.md".into(),
            problem_id: "".into(),
            notes: "".into(),
        }
    }

    #[test]
    fn open_actions_order() {
        let mut p = person();
        p.actions.rows = vec![
            action("low-soon", "low", "2026-07", "open"),
            action("high-late", "high", "2026-12", "open"),
            action("medium-none", "medium", "", "open"),
            action("urgent", "urgent", "2026-06-20", "open"),
            action("high-soon", "high", "2026-08", "open"),
            action("overdue-low", "low", "2026-05", "open"),
            action("closed", "urgent", "", "done"),
        ];
        let ids: Vec<String> = open_actions(&p, "2026-06-15")
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert_eq!(
            ids,
            [
                "overdue-low",
                "urgent",
                "high-soon",
                "high-late",
                "medium-none",
                "low-soon"
            ]
        );
    }

    #[test]
    fn analysis_kind() {
        let mut p = person();
        for (folder, name, kind) in [
            ("analyses", "2026-01-01_prevention.md", "kind: prevention\n"),
            ("analyses", "2026-02-01_review.md", ""),
            ("visits", "2026-03-01_cardio.md", "kind: prevention\n"),
        ] {
            let ty = if folder == "analyses" {
                "analysis"
            } else {
                "visit"
            };
            let (fm, _) = hr_core::frontmatter::parse(&format!(
                "---\ntype: {ty}\ndate: {}\ntitle: T\n{kind}---\n",
                &name[..10]
            ));
            p.events.push(Event {
                path: format!("people/ana/{folder}/{name}"),
                name: name.into(),
                folder_type: if folder == "analyses" {
                    "analysis"
                } else {
                    "visit"
                },
                read_error: None,
                problems: vec![],
                frontmatter: fm,
            });
        }
        let (analyses, items) = timeline(&p);
        let kinds: Vec<Option<&str>> = analyses
            .iter()
            .map(|a| a.analysis_kind.as_deref())
            .collect();
        assert_eq!(kinds, [None, Some("prevention")]);
        let visit = items.iter().find(|i| i.kind == "visit").unwrap();
        assert_eq!(visit.analysis_kind, None);
    }

    #[test]
    fn questions_are_listed_newest_first() {
        let mut p = person();
        for name in ["2026-01-05_tosse.md", "2026-03-01_dor-de-cabeca.md"] {
            let (fm, _) = hr_core::frontmatter::parse(&format!(
                "---\ntype: question\ndate: {}\ntitle: T {name}\n---\n",
                &name[..10]
            ));
            p.events.push(Event {
                path: format!("people/ana/questions/{name}"),
                name: name.into(),
                folder_type: "question",
                read_error: None,
                problems: vec![],
                frontmatter: fm,
            });
        }
        let (analyses, items) = timeline(&p);
        assert!(analyses.is_empty());
        let qs = event_files(&items, "question");
        let paths: Vec<_> = qs.iter().map(|q| q.path.as_deref().unwrap()).collect();
        assert_eq!(
            paths,
            [
                "people/ana/questions/2026-03-01_dor-de-cabeca.md",
                "people/ana/questions/2026-01-05_tosse.md"
            ]
        );
        assert!(items.iter().any(|i| i.kind == "question"));
    }

    #[test]
    fn imaging_order_and_previous() {
        let root = std::env::temp_dir().join(format!("hr-imaging-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("people/ana/exams/imaging");
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = person();
        for name in [
            "2025-01-10_us-abdomen.md",
            "2026-02-01_rx-torax.md",
            "2026-02-01_us-abdomen-b.md",
            "2026-02-01_us-abdomen.md",
            "2026-05-01_us-abdomen.md",
        ] {
            let date = &name[..10];
            std::fs::write(
                dir.join(name),
                format!("---\ntype: imaging\ndate: {date}\ntitle: T\n---\n\n## Conclusão\n\nOk {date}.\n"),
            )
            .unwrap();
            let (fm, _) =
                hr_core::frontmatter::parse(&std::fs::read_to_string(dir.join(name)).unwrap());
            p.events.push(Event {
                path: format!("people/ana/exams/imaging/{name}"),
                name: name.into(),
                folder_type: "imaging",
                read_error: None,
                problems: vec![],
                frontmatter: fm,
            });
        }
        let items = imaging(&root, &p, "pt-BR");
        let names: Vec<&str> = items
            .iter()
            .map(|i| i.path.rsplit('/').next().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "2026-05-01_us-abdomen.md",
                "2026-02-01_us-abdomen.md",
                "2026-02-01_us-abdomen-b.md",
                "2026-02-01_rx-torax.md",
                "2025-01-10_us-abdomen.md",
            ]
        );
        let prev = |i: usize| {
            items[i]
                .previous
                .as_deref()
                .map(|p| p.rsplit('/').next().unwrap())
        };
        assert_eq!(prev(0), Some("2026-02-01_us-abdomen.md"));
        assert_eq!(prev(1), Some("2025-01-10_us-abdomen.md"));
        assert_eq!(prev(2), None);
        assert_eq!(prev(3), None);
        assert_eq!(prev(4), None);
        assert_eq!(items[0].conclusion, "Ok 2026-05-01.");
        assert_eq!(items[0].date, "2026-05-01");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn document_split() {
        let d = document(
            "people/ana/exams/labs/x.md",
            "---\ntype: lab\ntitle: T\nattachments:\n  - attachments/x.pdf\n---\n\n# Corpo\n",
        );
        assert_eq!(d.kind.as_deref(), Some("lab"));
        assert_eq!(d.attachments, ["people/ana/attachments/x.pdf"]);
        assert_eq!(d.body, "\n# Corpo\n");
        assert_eq!(document("AGENTS.md", "# A\n").body, "# A\n");
    }
}
