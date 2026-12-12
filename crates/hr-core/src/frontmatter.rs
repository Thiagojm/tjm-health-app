//! The YAML subset used by event files, parsed exactly as the Go reference
//! does: flat `key: value` pairs, inline lists `[a, b]`, block lists `- item`.

use std::collections::HashMap;

use crate::primitives::quote;

#[derive(Debug, Default, Clone)]
pub struct Field {
    pub line: usize,
    /// Scalar value ("" for lists).
    pub value: String,
    pub list: Vec<String>,
    pub is_list: bool,
}

pub type Frontmatter = HashMap<String, Field>;

/// Parses the frontmatter of `text`. Problems are returned as (line, message);
/// the map is `None` when the frontmatter is missing or not closed.
pub fn parse(text: &str) -> (Option<Frontmatter>, Vec<(usize, String)>) {
    let mut problems = Vec::new();
    let text = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    if lines[0].trim() != "---" {
        problems.push((
            1,
            "missing YAML frontmatter (file must start with ---)".to_string(),
        ));
        return (None, problems);
    }
    let mut fm = Frontmatter::new();
    let mut last: Option<String> = None;
    for (i, raw) in lines.iter().enumerate().skip(1) {
        let ln = i + 1;
        let t = raw.trim();
        if t == "---" {
            return (Some(fm), problems);
        }
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with("- ") || t == "-" {
            match last
                .as_ref()
                .and_then(|k| fm.get_mut(k))
                .filter(|f| f.is_list)
            {
                Some(f) => f.list.push(unquote(t[1..].trim()).to_string()),
                None => problems.push((ln, "list item without a list key".to_string())),
            }
            continue;
        }
        let indented = raw.trim_start_matches([' ', '\t']).len() != raw.len();
        let Some((key, val)) = t.split_once(':').filter(|_| !indented) else {
            problems.push((ln, format!("unsupported frontmatter line {}", quote(t))));
            last = None;
            continue;
        };
        let key = key.trim().to_string();
        let val = strip_comment(val.trim());
        let mut f = Field {
            line: ln,
            ..Field::default()
        };
        if val.is_empty() {
            f.is_list = true; // block list follows (or empty value)
        } else if val.starts_with('[') && val.ends_with(']') {
            f.is_list = true;
            let inner = val.strip_prefix('[').unwrap_or(val);
            let inner = inner.strip_suffix(']').unwrap_or(inner);
            f.list = inner
                .split(',')
                .map(|it| unquote(it.trim()))
                .filter(|it| !it.is_empty())
                .map(String::from)
                .collect();
        } else {
            f.value = unquote(val).to_string();
        }
        if fm.contains_key(&key) {
            problems.push((ln, format!("duplicate frontmatter key {}", quote(&key))));
        }
        fm.insert(key.clone(), f);
        last = Some(key);
    }
    problems.push((1, "frontmatter is not closed with ---".to_string()));
    (None, problems)
}

fn strip_comment(s: &str) -> &str {
    if s.starts_with('"') || s.starts_with('\'') {
        return s;
    }
    match s.find(" #") {
        Some(i) => s[..i].trim(),
        None => s,
    }
}

fn unquote(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() >= 2
        && ((b[0] == b'"' && b[b.len() - 1] == b'"') || (b[0] == b'\'' && b[b.len() - 1] == b'\''))
    {
        return &s[1..s.len() - 1];
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture_shapes() {
        let (fm, p) = parse(
            "---\ntype: lab\ntitle: Check-up # comment\nprovider: \"Laboratório X\"\nattachments:\n  - a.pdf\ntags: [check-up, anual, '']\n---\n# body\n",
        );
        assert!(p.is_empty());
        let fm = fm.unwrap();
        assert_eq!(fm["title"].value, "Check-up");
        assert_eq!(fm["provider"].value, "Laboratório X");
        assert_eq!(fm["attachments"].list, vec!["a.pdf"]);
        assert_eq!(fm["attachments"].line, 5);
        assert_eq!(fm["tags"].list, vec!["check-up", "anual"]);
    }

    #[test]
    fn reports_problems() {
        let (fm, p) = parse("---\n  indented: x\n- orphan\ntype: a\ntype: b\n");
        assert!(fm.is_none());
        assert_eq!(
            p,
            vec![
                (
                    2,
                    "unsupported frontmatter line \"indented: x\"".to_string()
                ),
                (3, "list item without a list key".to_string()),
                (5, "duplicate frontmatter key \"type\"".to_string()),
                (1, "frontmatter is not closed with ---".to_string()),
            ]
        );
        let (_, p) = parse("# no frontmatter\n");
        assert_eq!(
            p[0].1,
            "missing YAML frontmatter (file must start with ---)"
        );
    }
}
