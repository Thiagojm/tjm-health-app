//! Small helpers that reproduce Go standard-library semantics used by the
//! reference validator: `time.Parse("2006-01-02", s)` with a 10-byte length
//! check, `strconv.ParseFloat(s, 64)` acceptance, and `%q` string quoting.

/// Go: `len(s) == 10 && time.Parse("2006-01-02", s) == nil`.
pub fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| {
        b[r.clone()]
            .iter()
            .all(u8::is_ascii_digit)
            .then(|| num(&b[r]))
    };
    let (Some(year), Some(month), Some(day)) = (digits(0..4), digits(5..7), digits(8..10)) else {
        return false;
    };
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

/// The UTC date `offset_days` from now, as `YYYY-MM-DD`.
pub fn utc_date(offset_days: i64) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_date(i64::try_from(secs / 86_400).unwrap_or(0) + offset_days)
}

/// `YYYY-MM-DD` of a day count since 1970-01-01 (Howard Hinnant's
/// `civil_from_days`).
fn civil_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn num(b: &[u8]) -> u32 {
    b.iter().fold(0, |n, c| n * 10 + u32::from(c - b'0'))
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Go: `strconv.ParseFloat(s, 64)` returns no error.
///
/// Transcribes Go's `special` and `readFloat` (including its underscore
/// rules), then rejects values that overflow to infinity (`ErrRange`).
pub fn is_number(s: &str) -> bool {
    let b = s.as_bytes();
    if let Some(n) = special(b) {
        return n == b.len();
    }
    match read_float(b) {
        Some((n, hex)) if n == b.len() => finite(s, hex),
        _ => false,
    }
}

fn prefix_len_ignore_case(s: &[u8], word: &[u8]) -> usize {
    s.iter()
        .zip(word)
        .take_while(|(a, b)| a.to_ascii_lowercase() == **b)
        .count()
}

/// Go `special`: returns the number of bytes consumed for inf/nan forms.
fn special(s: &[u8]) -> Option<usize> {
    let first = *s.first()?;
    let (nsign, rest) = match first {
        b'+' | b'-' => (1, &s[1..]),
        b'i' | b'I' => (0, s),
        b'n' | b'N' => return (prefix_len_ignore_case(s, b"nan") == 3).then_some(3),
        _ => return None,
    };
    let mut n = prefix_len_ignore_case(rest, b"infinity");
    if 3 < n && n < 8 {
        n = 3;
    }
    (n == 3 || n == 8).then_some(nsign + n)
}

/// Go `readFloat`: returns (bytes consumed, is hex) when syntactically valid.
fn read_float(s: &[u8]) -> Option<(usize, bool)> {
    let mut i = 0;
    let mut underscores = false;
    if i >= s.len() {
        return None;
    }
    if s[i] == b'+' || s[i] == b'-' {
        i += 1;
    }
    let mut hex = false;
    let mut exp_char = b'e';
    if i + 2 < s.len() && s[i] == b'0' && s[i + 1].eq_ignore_ascii_case(&b'x') {
        i += 2;
        hex = true;
        exp_char = b'p';
    }
    let mut saw_dot = false;
    let mut saw_digits = false;
    while i < s.len() {
        let c = s[i];
        if c == b'_' {
            underscores = true;
        } else if c == b'.' {
            if saw_dot {
                break;
            }
            saw_dot = true;
        } else if c.is_ascii_digit() || (hex && (b'a'..=b'f').contains(&c.to_ascii_lowercase())) {
            saw_digits = true;
        } else {
            break;
        }
        i += 1;
    }
    if !saw_digits {
        return None;
    }
    if i < s.len() && s[i].to_ascii_lowercase() == exp_char {
        i += 1;
        if i >= s.len() {
            return None;
        }
        if s[i] == b'+' || s[i] == b'-' {
            i += 1;
        }
        if i >= s.len() || !s[i].is_ascii_digit() {
            return None;
        }
        while i < s.len() && (s[i].is_ascii_digit() || s[i] == b'_') {
            if s[i] == b'_' {
                underscores = true;
            }
            i += 1;
        }
    } else if hex {
        return None; // hex mantissa requires a 'p' exponent
    }
    if underscores && !underscore_ok(&s[..i]) {
        return None;
    }
    Some((i, hex))
}

/// Go `underscoreOK`.
fn underscore_ok(s: &[u8]) -> bool {
    let mut saw = b'^';
    let mut s = s;
    if !s.is_empty() && (s[0] == b'-' || s[0] == b'+') {
        s = &s[1..];
    }
    let mut i = 0;
    let mut hex = false;
    if s.len() >= 2 && s[0] == b'0' && matches!(s[1].to_ascii_lowercase(), b'b' | b'o' | b'x') {
        i = 2;
        saw = b'0';
        hex = s[1].eq_ignore_ascii_case(&b'x');
    }
    while i < s.len() {
        let c = s[i];
        if c.is_ascii_digit() || (hex && (b'a'..=b'f').contains(&c.to_ascii_lowercase())) {
            saw = b'0';
        } else if c == b'_' {
            if saw != b'0' {
                return false;
            }
            saw = b'_';
        } else {
            if saw == b'_' {
                return false;
            }
            saw = b'!';
        }
        i += 1;
    }
    saw != b'_'
}

/// False when the syntactically valid number overflows float64 (Go `ErrRange`).
fn finite(s: &str, hex: bool) -> bool {
    let clean: String = s.chars().filter(|&c| c != '_').collect();
    if !hex {
        return clean.parse::<f64>().is_ok_and(f64::is_finite);
    }
    let body = clean.trim_start_matches(['+', '-']);
    let body = &body[2..]; // after 0x
    let (mant, exp) = body
        .split_once(['p', 'P'])
        .expect("hex float has p exponent");
    let (int_part, frac_part) = mant.split_once('.').unwrap_or((mant, ""));
    let mut m = 0f64;
    for c in int_part.chars().chain(frac_part.chars()) {
        m = m * 16.0 + f64::from(c.to_digit(16).expect("hex digit"));
    }
    let e: i64 = exp.parse().unwrap_or(i64::MAX);
    let e = e
        .saturating_sub(4 * frac_part.len() as i64)
        .clamp(-100_000, 100_000) as i32;
    (m * 2f64.powi(e)).is_finite()
}

/// Go `%q` for a string (`strconv.Quote`).
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            c if is_print(c) => out.push(c),
            c if (c as u32) < 0x80 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
        }
    }
    out.push('"');
    out
}

/// Approximation of Go's `strconv.IsPrint` without Unicode tables: ASCII
/// printable, plus non-ASCII characters that are not controls, spaces, common
/// format characters, private-use, surrogates, or noncharacters. Unassigned
/// code points are treated as printable (Go escapes them).
fn is_print(c: char) -> bool {
    let u = c as u32;
    if u < 0x80 {
        return (0x20..0x7f).contains(&u);
    }
    if c.is_control() || c.is_whitespace() {
        return false;
    }
    let format = matches!(u,
        0x00AD | 0x0600..=0x0605 | 0x061C | 0x06DD | 0x070F | 0x0890..=0x0891 | 0x08E2 | 0x180E
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF
        | 0xFFF9..=0xFFFB | 0x110BD | 0x110CD | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3
        | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F);
    let private = matches!(u, 0xE000..=0xF8FF | 0xF0000..=0x10FFFF);
    let nonchar = (0xFDD0..=0xFDEF).contains(&u) || (u & 0xFFFE) == 0xFFFE;
    !(format || private || nonchar)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Truth tables produced with Go 1.27 (strconv.ParseFloat, time.Parse, %q).
    #[test]
    fn numbers_match_go() {
        let cases = [
            ("", false),
            ("1", true),
            ("+5", true),
            ("-5", true),
            (" 5", false),
            ("5 ", false),
            ("1.", true),
            (".5", true),
            (".", false),
            ("1e3", true),
            ("1E3", true),
            ("1e", false),
            ("1e+", false),
            ("1e-400", true),
            ("1e400", false),
            ("-1e400", false),
            ("1_000", true),
            ("1__0", false),
            ("_1", false),
            ("1_", false),
            ("0x1p-2", true),
            ("0x1", false),
            ("0X1P2", true),
            ("0x_1p0", true),
            ("0x.8p1", true),
            ("inf", true),
            ("+Inf", true),
            ("-infinity", true),
            ("infin", false),
            ("nan", true),
            ("NaN", true),
            ("+nan", false),
            ("1,5", false),
            ("13.5", true),
            ("6420", true),
            ("<0.5", false),
            ("0.1e-5", true),
            ("1e1_0", true),
            ("00012", true),
            ("1.2.3", false),
            ("٣", false),
        ];
        for (s, want) in cases {
            assert_eq!(is_number(s), want, "is_number({s:?})");
        }
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_date(0), "1970-01-01");
        assert_eq!(civil_date(11_016), "2000-02-29");
        assert_eq!(civil_date(20_802), "2026-12-15");
        assert!(valid_date(&utc_date(0)));
    }

    #[test]
    fn dates_match_go() {
        let cases = [
            ("2024-02-29", true),
            ("2023-02-29", false),
            ("2026-1-05", false),
            ("2026-13-01", false),
            ("2026-00-10", false),
            ("2026-01-00", false),
            ("2026-04-31", false),
            ("+026-01-01", false),
            ("-026-01-01", false),
            ("1900-02-29", false),
            ("2000-02-29", true),
            ("2026-01-1a", false),
            ("2026/01/10", false),
            ("0000-01-01", true),
            (" 026-01-01", false),
            ("２０２６-01-01", false),
        ];
        for (s, want) in cases {
            assert_eq!(valid_date(s), want, "valid_date({s:?})");
        }
    }

    #[test]
    fn quote_matches_go() {
        assert_eq!(
            quote("a\"b\\c\td\x7f é\u{a0}\u{200b}\u{feff}\u{1F600}\x01"),
            "\"a\\\"b\\\\c\\td\\x7f é\\u00a0\\u200b\\ufeff\u{1F600}\\x01\""
        );
    }
}
