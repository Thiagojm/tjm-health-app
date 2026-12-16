//! Record search (roadmap phase 4 spec §4.1): finds a term in the selected
//! person's Markdown and CSV files, ignoring case and Latin diacritics, plus
//! the lab rows of analytes whose label (Portuguese or English), id, or
//! synonym matches. Read-only;
//! no index is kept.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use hr_core::csv::{Read, Reader};
use hr_core::method;
use serde::Serialize;

use crate::confine;
use crate::error::AppError;

/// Most hits returned (spec R5).
pub const MAX_HITS: usize = 200;
/// Characters of context in a snippet.
const SNIPPET: usize = 160;
/// Files larger than this are not read (same limit as the document viewer).
const MAX_FILE: u64 = 5_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Document,
    Lab,
    Measurement,
    Problem,
    Action,
    Other,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub kind: Kind,
    /// Root-relative path, slash-separated.
    pub path: String,
    /// 1-based line of the match (of the row, for CSV).
    pub line: usize,
    /// `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`; `None` when the hit has no date.
    pub date: Option<String>,
    /// Snippet text before the match, the match itself, and after it. The
    /// match is empty for a lab row found only through its analyte.
    pub before: String,
    pub matched: String,
    pub after: String,
    /// `analyte_id` of a lab row.
    pub analyte: Option<String>,
    /// `metric` of a measurement row.
    pub metric: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SearchResult {
    pub hits: Vec<Hit>,
    /// More than [`MAX_HITS`] hits were found.
    pub truncated: bool,
    /// Files that could not be read (not UTF-8, too large, or an I/O error).
    pub unreadable: usize,
}

/// Lower-case with Latin diacritics removed, one char for one char, so a
/// match position in the folded text is the same in the original.
fn fold_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        'ñ' | 'Ñ' => 'n',
        _ => {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) => l,
                _ => c,
            }
        }
    }
}

pub fn fold(s: &str) -> Vec<char> {
    s.chars().map(fold_char).collect()
}

/// Char index of the first occurrence of `needle` in `hay`.
fn find(hay: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn contains(hay: &str, needle: &[char]) -> bool {
    find(&fold(hay), needle).is_some()
}

/// Splits `text` around the match at char `start` (length `len`) into a
/// snippet of at most [`SNIPPET`] chars, with `…` at cut ends.
fn snippet(text: &str, start: usize, len: usize) -> (String, String, String) {
    let chars: Vec<char> = text.chars().collect();
    let room = SNIPPET.saturating_sub(len);
    let mut from = start.saturating_sub(room / 2);
    let to = (from + SNIPPET).max(start + len).min(chars.len());
    from = from.min(to.saturating_sub(SNIPPET)).min(start);
    let s = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
    let mut before = s(from, start);
    let mut after = s(start + len, to);
    if from > 0 {
        before.insert(0, '…');
    }
    if to < chars.len() {
        after.push('…');
    }
    (before, s(start, start + len), after)
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    match b.len() {
        4 => digits(0..4),
        7 => digits(0..4) && b[4] == b'-' && digits(5..7),
        10 => digits(0..4) && b[4] == b'-' && digits(5..7) && b[7] == b'-' && digits(8..10),
        _ => false,
    }
}

/// Date from a `YYYY-MM-DD_…` file name.
fn name_date(name: &str) -> Option<String> {
    let prefix = name.split_once('_')?.0;
    is_date(prefix).then(|| prefix.to_string())
}

/// Searches person `person` of the record at `root` for `query`.
pub fn search(root: &Path, person: &str, query: &str) -> Result<SearchResult, AppError> {
    let not_found = || {
        AppError::new(
            "person.not_found",
            format!("pessoa não encontrada: {person}"),
        )
        .with("id", person)
    };
    if !method::is_person_id(person) {
        return Err(not_found());
    }
    let needle = fold(query.trim());
    if needle.iter().filter(|c| c.is_alphanumeric()).count() < 2 {
        return Ok(SearchResult::default());
    }
    let person_rel = format!("people/{person}");
    let person_dir = confine::resolve(root, &person_rel)?;
    if !person_dir.is_dir() {
        return Err(not_found());
    }
    let analytes = matching_analytes(root, &needle);

    // The person folder is confined above and the walk never follows a
    // symlink or junction, so every file it yields is inside the record.
    let mut files = vec![];
    walk(&person_dir, &person_rel, true, &mut files);
    let mut result = SearchResult::default();
    for (rel, full, len) in files {
        let text = (len <= MAX_FILE)
            .then(|| fs::read_to_string(&full).ok())
            .flatten();
        let Some(text) = text else {
            result.unreadable += 1;
            continue;
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        if rel.to_ascii_lowercase().ends_with(".md") {
            search_md(&rel, text, &needle, &mut result.hits);
        } else {
            search_csv(&rel, text, &needle, &analytes, &mut result.hits);
        }
    }
    result.hits.sort_by(|a, b| {
        // Newest first, undated last, then by file and line.
        match (&a.date, &b.date) {
            (Some(x), Some(y)) => y.cmp(x),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
        .then_with(|| a.path.cmp(&b.path))
        .then(a.line.cmp(&b.line))
    });
    if result.hits.len() > MAX_HITS {
        result.hits.truncate(MAX_HITS);
        result.truncated = true;
    }
    Ok(result)
}

/// `.md` and `.csv` files under `dir`, sorted: (root-relative path, full
/// path, size). Symlinks (and junctions) are never followed; `attachments/`
/// of the person folder is skipped.
fn walk(dir: &Path, rel: &str, top: bool, out: &mut Vec<(String, PathBuf, u64)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let Ok(meta) = fs::symlink_metadata(e.path()) else {
            continue;
        };
        let name = e.file_name().to_string_lossy().into_owned();
        let child = format!("{rel}/{name}");
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if !(top && name == "attachments") {
                walk(&e.path(), &child, false, out);
            }
        } else if meta.is_file() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".md") || lower.ends_with(".csv") {
                out.push((child, e.path(), meta.len()));
            }
        }
    }
}

fn search_md(rel: &str, text: &str, needle: &[char], hits: &mut Vec<Hit>) {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let date = name_date(name).or_else(|| {
        let (fm, _) = hr_core::frontmatter::parse(text);
        fm.and_then(|f| {
            f.get("date")
                .filter(|d| !d.is_list)
                .map(|d| d.value.clone())
        })
        .filter(|d| is_date(d))
    });
    for (i, line) in text.lines().enumerate() {
        if let Some(at) = find(&fold(line), needle) {
            let (before, matched, after) = snippet(line.trim_end(), at, needle.len());
            hits.push(Hit {
                kind: Kind::Document,
                path: rel.to_string(),
                line: i + 1,
                date: date.clone(),
                before,
                matched,
                after,
                analyte: None,
                metric: None,
            });
        }
    }
}

fn csv_kind(rel: &str) -> Kind {
    match rel.rsplit('/').next().unwrap_or(rel) {
        "lab-results.csv" => Kind::Lab,
        "measurements.csv" => Kind::Measurement,
        "problems.csv" => Kind::Problem,
        "actions.csv" => Kind::Action,
        _ => Kind::Other,
    }
}

fn search_csv(
    rel: &str,
    text: &str,
    needle: &[char],
    analytes: &BTreeSet<String>,
    hits: &mut Vec<Hit>,
) {
    let kind = csv_kind(rel);
    let mut reader = Reader::new(text.as_bytes());
    let header = match reader.read() {
        Read::Record { fields, .. } => fields,
        Read::Eof => return,
    };
    let col = |name: &str| header.iter().position(|h| h == name);
    let date_col = col("date").or_else(|| col("created"));
    let analyte_col = (kind == Kind::Lab).then(|| col("analyte_id")).flatten();
    let metric_col = (kind == Kind::Measurement).then(|| col("metric")).flatten();
    while let Read::Record {
        fields, start_line, ..
    } = reader.read()
    {
        let field = |c: Option<usize>| {
            c.and_then(|i| fields.get(i))
                .filter(|v| !v.is_empty())
                .cloned()
        };
        let row = fields.join(" · ");
        let analyte = field(analyte_col);
        let found = find(&fold(&row), needle);
        let by_analyte = analyte.as_ref().is_some_and(|a| analytes.contains(a));
        if found.is_none() && !by_analyte {
            continue;
        }
        let (before, matched, after) = match found {
            Some(at) => snippet(&row, at, needle.len()),
            None => snippet(&row, 0, 0),
        };
        hits.push(Hit {
            kind,
            path: rel.to_string(),
            line: start_line,
            date: field(date_col).filter(|d| is_date(d)),
            before,
            matched,
            after,
            analyte,
            metric: field(metric_col),
        });
    }
}

/// Ids of the record's analytes whose id, `label_pt`, English label (shipped
/// ids, Phase 4C), or a synonym contains the query (spec R4).
fn matching_analytes(root: &Path, needle: &[char]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(text) = confine::resolve(root, "reference/analytes.csv")
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
    else {
        return out;
    };
    let english = method::labels_en();
    let mut reader = Reader::new(text.as_bytes());
    let Read::Record { fields: header, .. } = reader.read() else {
        return out;
    };
    let col = |name: &str| header.iter().position(|h| h == name);
    let (Some(id), label, synonyms) = (col("id"), col("label_pt"), col("synonyms")) else {
        return out;
    };
    while let Read::Record { fields, .. } = reader.read() {
        let get = |c: Option<usize>| c.and_then(|i| fields.get(i)).map_or("", String::as_str);
        let Some(aid) = fields.get(id).filter(|v| !v.is_empty()) else {
            continue;
        };
        let hit = contains(aid, needle)
            || contains(get(label), needle)
            || english
                .get(&(method::LabelKind::Analyte, aid.clone()))
                .is_some_and(|l| contains(l, needle))
            || get(synonyms)
                .split('|')
                .any(|s| !s.trim().is_empty() && contains(s.trim(), needle));
        if hit {
            out.insert(aid.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn record(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hr-search-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let p = d.join("people/ana");
        for sub in ["visits", "exams/labs", "attachments", "analyses"] {
            fs::create_dir_all(p.join(sub)).unwrap();
        }
        fs::create_dir_all(d.join("reference")).unwrap();
        fs::write(
            d.join("reference/analytes.csv"),
            "id,label_pt,synonyms,default_unit,panel,loinc\n\
             tsh,TSH,Hormônio tireoestimulante|Tireotrofina,µUI/mL,thyroid,\n\
             ferritin,Ferritina,,ng/mL,iron,\n\
             crp,Proteína C reativa,PCR,mg/L,inflammation,\n",
        )
        .unwrap();
        fs::write(
            p.join("exams/labs/lab-results.csv"),
            "date,analyte_id,analyte_label,value,unit\n\
             2026-01-10,tsh,Hormônio TSH,2.1,µUI/mL\n\
             2026-03-02,ferritin,Ferritina,40,ng/mL\n\
             2025-05-01,tsh,TSH,3.0,µUI/mL\n\
             2026-04-01,crp,PCR,1.2,mg/L\n",
        )
        .unwrap();
        fs::write(
            p.join("measurements.csv"),
            "date,metric,value,unit,context,source,notes\n2026-02-01,weight,70,kg,,,\n",
        )
        .unwrap();
        fs::write(
            p.join("actions.csv"),
            "id,created,action,category,priority,due,status,origin,source,problem_id,notes\n\
             a1,2026-04-01,Repetir ferritina,exam,low,,open,user,,,\n",
        )
        .unwrap();
        fs::write(
            p.join("visits/2026-02-15_endocrino.md"),
            "---\ntype: visit\ndate: 2026-02-15\ntitle: Endócrino\n---\n\nSuspeita de doença da Tireóide.\nNada mais.\n",
        )
        .unwrap();
        fs::write(
            p.join("02-past-history.md"),
            "# Antecedentes\n\nHIPOTIREOIDE na família.\n",
        )
        .unwrap();
        fs::write(p.join("attachments/laudo.md"), "tireoide escondida\n").unwrap();
        d
    }

    fn run(d: &Path, q: &str) -> SearchResult {
        search(d, "ana", q).unwrap()
    }

    #[test]
    fn folds_case_and_accents() {
        assert_eq!(fold("Tireóide ÇÃO"), fold("tireoide cao"));
        let d = record("fold");
        let a = run(&d, "tireoide");
        let b = run(&d, "TIREÓIDE");
        let paths = |r: &SearchResult| {
            r.hits
                .iter()
                .map(|h| (h.path.clone(), h.line))
                .collect::<Vec<_>>()
        };
        assert_eq!(paths(&a), paths(&b));
        assert!(
            a.hits
                .iter()
                .any(|h| h.path.ends_with("visits/2026-02-15_endocrino.md")
                    && h.matched == "Tireóide")
        );
        assert!(
            a.hits
                .iter()
                .any(|h| h.path.ends_with("02-past-history.md") && h.matched == "TIREOIDE")
        );
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn question_files_are_searched() {
        let d = record("question");
        let q = d.join("people/ana/questions");
        fs::create_dir_all(&q).unwrap();
        fs::write(
            q.join("2026-03-01_dor-de-cabeca.md"),
            "---\ntype: question\ndate: 2026-03-01\ntitle: Dor de cabeça\n---\n\nEnxaqueca com aura?\n",
        )
        .unwrap();
        let r = run(&d, "enxaqueca");
        assert!(
            r.hits
                .iter()
                .any(|h| h.path.ends_with("questions/2026-03-01_dor-de-cabeca.md")),
            "{:?}",
            r.hits
        );
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn attachments_are_skipped() {
        let d = record("attach");
        assert!(run(&d, "escondida").hits.is_empty());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn short_or_punctuation_queries_find_nothing() {
        let d = record("short");
        for q in ["t", "  ", "--", "a."] {
            assert!(run(&d, q).hits.is_empty(), "{q:?}");
        }
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn csv_kinds_dates_and_sort() {
        let d = record("csv");
        let r = run(&d, "ferrit");
        let kinds: Vec<_> = r.hits.iter().map(|h| (h.kind, h.date.as_deref())).collect();
        // The action (2026-04-01) is newer than the lab row (2026-03-02).
        assert_eq!(
            kinds,
            [
                (Kind::Action, Some("2026-04-01")),
                (Kind::Lab, Some("2026-03-02"))
            ]
        );
        assert_eq!(r.hits[1].analyte.as_deref(), Some("ferritin"));
        let w = run(&d, "weight");
        assert_eq!(w.hits[0].kind, Kind::Measurement);
        assert_eq!(w.hits[0].metric.as_deref(), Some("weight"));
        assert_eq!(w.hits[0].line, 2);
        // Undated hits come last.
        let t = run(&d, "tireo");
        assert!(t.hits.last().unwrap().date.is_none());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn analyte_synonyms_expand_to_lab_rows() {
        let d = record("expand");
        let rows = |q: &str| {
            run(&d, q)
                .hits
                .into_iter()
                .filter(|h| h.kind == Kind::Lab)
                .map(|h| h.line)
                .collect::<Vec<_>>()
        };
        // "TSH" matches by text; "tireotrofina" only through the synonym.
        assert_eq!(rows("TSH"), [2, 4]);
        assert_eq!(rows("tireotrofina"), [2, 4]);
        let by_synonym = run(&d, "tireotrofina");
        let lab = by_synonym
            .hits
            .iter()
            .find(|h| h.kind == Kind::Lab)
            .unwrap();
        assert!(lab.matched.is_empty());
        // "reactive" matches only the English label of `crp`.
        assert_eq!(rows("reactive"), [5]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn cap_and_truncation() {
        let d = record("cap");
        let body: String = (0..250)
            .map(|i| format!("linha {i} com marcador\n"))
            .collect();
        fs::write(d.join("people/ana/visits/2026-05-01_longa.md"), body).unwrap();
        let r = run(&d, "marcador");
        assert_eq!(r.hits.len(), MAX_HITS);
        assert!(r.truncated);
        assert_eq!(r.hits[0].line, 1);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn unreadable_files_are_counted() {
        let d = record("utf8");
        fs::write(
            d.join("people/ana/visits/2026-06-01_bin.md"),
            [0xff, 0xfe, 0x00, b'x'],
        )
        .unwrap();
        let r = run(&d, "nada");
        assert_eq!(r.unreadable, 1);
        assert_eq!(r.hits.len(), 1);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn symlinks_are_not_followed() {
        let d = record("symlink");
        let outside = d.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("segredo.md"), "fora do registro\n").unwrap();
        let link = d.join("people/ana/visits/link");
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&outside, &link).is_ok();
        // Symlinks need Developer Mode or admin on Windows; skip when denied.
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
        if made {
            assert!(run(&d, "registro").hits.is_empty());
        } else {
            eprintln!("symlink creation not permitted; skipped");
        }
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn bad_person_is_refused() {
        let d = record("person");
        assert!(search(&d, "../x", "abc").is_err());
        assert!(search(&d, "bob", "abc").is_err());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn snippet_window() {
        let long = format!("{}alvo{}", "a".repeat(300), "b".repeat(300));
        let (before, matched, after) = snippet(&long, 300, 4);
        assert_eq!(matched, "alvo");
        assert!(before.starts_with('…') && after.ends_with('…'));
        assert_eq!(
            before.chars().count() + after.chars().count() + 4,
            SNIPPET + 2
        );
        let (b, m, a) = snippet("curto alvo", 6, 4);
        assert_eq!((b.as_str(), m.as_str(), a.as_str()), ("curto ", "alvo", ""));
    }

    /// Spec R8: thresholds ×5 in debug; the release numbers are measured
    /// with `cargo test --release … -- --nocapture`.
    #[test]
    fn timing() {
        let temp = std::env::temp_dir().join(format!("hr-search-timing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();
        let demo = crate::demo::create(&temp, None, "pt-BR").unwrap();
        let t = Instant::now();
        let r = search(&demo, method::DEMO_PERSON_ID, "colesterol").unwrap();
        let demo_time = t.elapsed();
        assert!(!r.hits.is_empty());

        let big = record("timing-big");
        let visits = big.join("people/ana/visits");
        let body = "---\ntype: visit\ndate: 2026-01-01\ntitle: Consulta\n---\n\n".to_string()
            + &"Texto de consulta com várias palavras sobre exames e medicações.\n".repeat(30);
        for i in 0..2000 {
            fs::write(visits.join(format!("2026-01-01_v{i:04}.md")), &body).unwrap();
        }
        let t = Instant::now();
        let r = search(&big, "ana", "medicacoes").unwrap();
        let big_time = t.elapsed();
        assert!(r.truncated);
        eprintln!("search timing: demo {demo_time:?}, 2,000 files {big_time:?}");
        let factor = if cfg!(debug_assertions) { 5 } else { 1 };
        assert!(demo_time.as_millis() < 200 * factor, "demo {demo_time:?}");
        assert!(
            big_time.as_millis() < 1000 * factor,
            "2,000 files {big_time:?}"
        );
        fs::remove_dir_all(big).unwrap();
        fs::remove_dir_all(temp).unwrap();
    }
}
