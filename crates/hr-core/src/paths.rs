//! Lexical path helpers that mirror Go's `path/filepath` (`Join`, `Clean`,
//! `Base`, `FromSlash`) for the host OS.
//!
//! Go joins and cleans paths lexically: `a/../b` becomes `b` without touching
//! the file system, and an absolute second element is appended, not
//! substituted. `std::path::Path::join` does neither, so the validator uses
//! these helpers to build every path it checks.

#[cfg(windows)]
const SEP: char = '\\';
#[cfg(not(windows))]
const SEP: char = '/';

fn is_sep(c: char) -> bool {
    c == '/' || (cfg!(windows) && c == '\\')
}

/// Length of the Windows volume name (`C:` or `\\host\share`); 0 elsewhere.
fn volume_len(p: &str) -> usize {
    if !cfg!(windows) {
        return 0;
    }
    let b = p.as_bytes();
    if b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        return 2;
    }
    let c: Vec<char> = p.chars().collect();
    if c.len() >= 3 && is_sep(c[0]) && is_sep(c[1]) && !is_sep(c[2]) {
        // \\host\share
        let mut n = 2;
        let mut parts = 0;
        while n < c.len() {
            if is_sep(c[n]) {
                parts += 1;
                if parts == 2 {
                    break;
                }
            }
            n += 1;
        }
        return c[..n].iter().map(|ch| ch.len_utf8()).sum();
    }
    0
}

/// Go `filepath.FromSlash`.
pub fn from_slash(p: &str) -> String {
    if cfg!(windows) {
        p.replace('/', "\\")
    } else {
        p.to_string()
    }
}

/// Go `filepath.Clean`.
pub fn clean(p: &str) -> String {
    let vol_len = volume_len(p);
    let (vol, rest) = p.split_at(vol_len);
    let vol = from_slash(vol);
    if rest.is_empty() {
        return if vol_len > 1 && p.starts_with(is_sep) {
            vol
        } else {
            format!("{vol}.")
        };
    }
    let rooted = rest.starts_with(is_sep);
    let mut out: Vec<&str> = Vec::new();
    for seg in rest.split(is_sep) {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|s| *s != "..") {
                    out.pop();
                } else if !rooted {
                    out.push("..");
                }
            }
            s => out.push(s),
        }
    }
    let body = out.join(&SEP.to_string());
    match (rooted, body.is_empty()) {
        (true, _) => format!("{vol}{SEP}{body}"),
        (false, true) => format!("{vol}."),
        (false, false) => format!("{vol}{body}"),
    }
}

/// Go `filepath.Join(base, elems...)`: empty elements are skipped, the rest are
/// joined with the separator and the result is cleaned.
pub fn join(base: &str, elems: &[&str]) -> String {
    let parts: Vec<&str> = std::iter::once(base)
        .chain(elems.iter().copied())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return String::new();
    }
    clean(&parts.join(&SEP.to_string()))
}

/// Go `filepath.Base`.
pub fn base(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let mut p = p.trim_end_matches(is_sep);
    p = &p[volume_len(p)..];
    let last = match p.rfind(is_sep) {
        Some(i) => &p[i + 1..],
        None => p,
    };
    if last.is_empty() {
        SEP.to_string()
    } else {
        last.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_is_lexical() {
        let s = SEP;
        assert_eq!(clean("a/../b"), "b");
        assert_eq!(clean("../x"), format!("..{s}x"));
        assert_eq!(clean("a/b/../../.."), "..");
        assert_eq!(clean(""), ".");
        assert_eq!(clean("/../x"), format!("{s}x"));
        assert_eq!(
            join("root", &["people", "ana"]),
            format!("root{s}people{s}ana")
        );
        assert_eq!(join("p", &["/etc/passwd"]), format!("p{s}etc{s}passwd"));
        assert_eq!(join("p", &[""]), "p");
    }

    #[test]
    fn base_matches_go() {
        assert_eq!(base("exams/labs/x.md"), "x.md");
        assert_eq!(base("x.md/"), "x.md");
        assert_eq!(base(""), ".");
        assert_eq!(base("/"), SEP.to_string());
    }

    #[cfg(windows)]
    #[test]
    fn windows_volumes_and_backslashes() {
        assert_eq!(base(r"a\b.md"), "b.md");
        assert_eq!(base("C:x.md"), "x.md");
        assert_eq!(clean(r"C:\a\..\b"), r"C:\b");
        assert_eq!(clean("C:"), "C:.");
        assert_eq!(join(r"D:\root", &["a/b"]), r"D:\root\a\b");
    }
}
