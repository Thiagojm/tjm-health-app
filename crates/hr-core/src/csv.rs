//! Strict CSV reader that mirrors Go's `encoding/csv` with the settings used by
//! the reference validator: comma separator, no comment character,
//! `LazyQuotes = false`, `TrimLeadingSpace = false`, `FieldsPerRecord = -1`.
//!
//! The algorithm is a line-by-line transcription of Go's `readLine` and
//! `readRecord`, so records, line numbers and parse errors match.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorKind {
    BareQuote,
    Quote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub start_line: usize,
    pub line: usize,
    pub column: usize,
    pub kind: ParseErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self.kind {
            ParseErrorKind::BareQuote => "bare \" in non-quoted-field",
            ParseErrorKind::Quote => "extraneous or missing \" in quoted-field",
        };
        if self.start_line != self.line {
            write!(
                f,
                "record on line {}; parse error on line {}, column {}: {}",
                self.start_line, self.line, self.column, msg
            )
        } else {
            write!(
                f,
                "parse error on line {}, column {}: {}",
                self.line, self.column, msg
            )
        }
    }
}

/// One call to [`Reader::read`].
#[derive(Debug)]
pub enum Read {
    /// No more records.
    Eof,
    /// A record. `err` is set when parsing stopped early; `fields` then holds
    /// the fields completed before the error (as Go returns them).
    Record {
        fields: Vec<String>,
        /// Line on which each completed field starts (Go's `FieldPos`).
        field_lines: Vec<usize>,
        /// Line on which the record starts.
        start_line: usize,
        err: Option<ParseError>,
    },
}

pub struct Reader<'a> {
    data: &'a [u8],
    off: usize,
    num_line: usize,
}

fn length_nl(b: &[u8]) -> usize {
    if b.last() == Some(&b'\n') { 1 } else { 0 }
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader {
            data,
            off: 0,
            num_line: 0,
        }
    }

    /// Go's `readLine`: returns the next line (with its `\n`, `\r\n`
    /// normalized to `\n`) and whether EOF was hit with nothing read.
    fn read_line(&mut self) -> (Vec<u8>, bool) {
        let rest = &self.data[self.off..];
        let (mut line, hit_eof) = match rest.iter().position(|&b| b == b'\n') {
            Some(i) => (rest[..=i].to_vec(), false),
            None => (rest.to_vec(), true),
        };
        let read_size = line.len();
        let mut eof = hit_eof;
        if read_size > 0 && hit_eof {
            eof = false;
            if line[read_size - 1] == b'\r' {
                line.pop();
            }
        }
        self.num_line += 1;
        self.off += read_size;
        let n = line.len();
        if n >= 2 && line[n - 2] == b'\r' && line[n - 1] == b'\n' {
            line[n - 2] = b'\n';
            line.pop();
        }
        (line, eof)
    }

    pub fn read(&mut self) -> Read {
        // Read a line, skipping empty lines.
        let mut buf;
        loop {
            let (l, eof) = self.read_line();
            if eof {
                return Read::Eof;
            }
            buf = l;
            if buf.len() == length_nl(&buf) {
                continue;
            }
            break;
        }

        let rec_line = self.num_line;
        let mut record: Vec<u8> = Vec::new();
        let mut indexes: Vec<usize> = Vec::new();
        let mut positions: Vec<usize> = Vec::new();
        let mut pos_line = self.num_line;
        let mut pos_col = 1usize;
        let mut p = 0usize; // cursor into buf
        let mut err: Option<ParseError> = None;

        'parse: loop {
            if buf.len() == p || buf[p] != b'"' {
                // Non-quoted field.
                let rest = &buf[p..];
                let comma = rest.iter().position(|&b| b == b',');
                let field = match comma {
                    Some(i) => &rest[..i],
                    None => &rest[..rest.len() - length_nl(rest)],
                };
                if let Some(j) = field.iter().position(|&b| b == b'"') {
                    err = Some(ParseError {
                        start_line: rec_line,
                        line: self.num_line,
                        column: pos_col + j,
                        kind: ParseErrorKind::BareQuote,
                    });
                    break 'parse;
                }
                record.extend_from_slice(field);
                indexes.push(record.len());
                positions.push(pos_line);
                match comma {
                    Some(i) => {
                        p += i + 1;
                        pos_col += i + 1;
                        continue 'parse;
                    }
                    None => break 'parse,
                }
            } else {
                // Quoted field.
                let field_line = pos_line;
                p += 1;
                pos_col += 1;
                loop {
                    let quote = buf[p..].iter().position(|&b| b == b'"');
                    if let Some(i) = quote {
                        record.extend_from_slice(&buf[p..p + i]);
                        p += i + 1;
                        pos_col += i + 1;
                        let next = buf.get(p).copied();
                        if next == Some(b'"') {
                            record.push(b'"');
                            p += 1;
                            pos_col += 1;
                        } else if next == Some(b',') {
                            p += 1;
                            pos_col += 1;
                            indexes.push(record.len());
                            positions.push(field_line);
                            continue 'parse;
                        } else if length_nl(&buf[p..]) == buf.len() - p {
                            indexes.push(record.len());
                            positions.push(field_line);
                            break 'parse;
                        } else {
                            err = Some(ParseError {
                                start_line: rec_line,
                                line: self.num_line,
                                column: pos_col - 1,
                                kind: ParseErrorKind::Quote,
                            });
                            break 'parse;
                        }
                    } else if buf.len() > p {
                        // Hit end of line: keep the data, continue on the next line.
                        record.extend_from_slice(&buf[p..]);
                        pos_col += buf.len() - p;
                        let (l, _eof) = self.read_line();
                        buf = l;
                        p = 0;
                        if !buf.is_empty() {
                            pos_line += 1;
                            pos_col = 1;
                        }
                    } else {
                        // Abrupt end of file.
                        err = Some(ParseError {
                            start_line: rec_line,
                            line: pos_line,
                            column: pos_col,
                            kind: ParseErrorKind::Quote,
                        });
                        break 'parse;
                    }
                }
            }
        }

        let mut fields = Vec::with_capacity(indexes.len());
        let mut pre = 0;
        for idx in indexes {
            fields.push(String::from_utf8_lossy(&record[pre..idx]).into_owned());
            pre = idx;
        }
        Read::Record {
            fields,
            field_lines: positions,
            start_line: rec_line,
            err,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(s: &str) -> Vec<(Vec<String>, Option<String>)> {
        let mut r = Reader::new(s.as_bytes());
        let mut out = vec![];
        loop {
            match r.read() {
                Read::Eof => break,
                Read::Record { fields, err, .. } => {
                    let stop = err.is_some();
                    out.push((fields, err.map(|e| e.to_string())));
                    if stop {
                        break;
                    }
                }
            }
        }
        out
    }

    fn rec(v: &[&str]) -> (Vec<String>, Option<String>) {
        (v.iter().map(|s| s.to_string()).collect(), None)
    }

    #[test]
    fn simple_and_crlf_and_empty_lines() {
        assert_eq!(
            all("a,b\r\n\r\n\nc,\n"),
            vec![rec(&["a", "b"]), rec(&["c", ""])]
        );
        assert_eq!(all("a,b"), vec![rec(&["a", "b"])]);
        assert_eq!(all("a,b\r"), vec![rec(&["a", "b"])]);
        assert_eq!(all(""), vec![]);
    }

    #[test]
    fn quoted_fields() {
        assert_eq!(all("\"a,b\",\"c\"\"d\"\n"), vec![rec(&["a,b", "c\"d"])]);
        assert_eq!(
            all("\"multi\nline\",x\ny\n"),
            vec![rec(&["multi\nline", "x"]), rec(&["y"])]
        );
        assert_eq!(all("\"\"\n"), vec![rec(&[""])]);
    }

    #[test]
    fn errors() {
        assert_eq!(
            all("a,b\"c\n"),
            vec![(
                vec!["a".into()],
                Some("parse error on line 1, column 4: bare \" in non-quoted-field".into())
            )]
        );
        assert_eq!(
            all("a,\"b\"c\n"),
            vec![(
                vec!["a".into()],
                Some(
                    "parse error on line 1, column 5: extraneous or missing \" in quoted-field"
                        .into()
                )
            )]
        );
        let got = all("x\na,\"open\nmore\n");
        assert_eq!(
            got[1].1.as_deref(),
            Some(
                "record on line 2; parse error on line 3, column 6: extraneous or missing \" in quoted-field"
            )
        );
        // Expected strings below were produced by Go's encoding/csv.
        assert_eq!(
            all("a,\"open\n")[0].1.as_deref(),
            Some("parse error on line 1, column 9: extraneous or missing \" in quoted-field")
        );
        assert_eq!(
            all("a,\"x\"\"y\n\n")[0].1.as_deref(),
            Some(
                "record on line 1; parse error on line 2, column 2: extraneous or missing \" in quoted-field"
            )
        );
    }

    #[test]
    fn record_start_lines() {
        let mut r = Reader::new(b"h\n\"a\nb\",c\nd\n");
        assert!(matches!(r.read(), Read::Record { start_line: 1, .. }));
        match r.read() {
            Read::Record {
                start_line,
                field_lines,
                ..
            } => {
                assert_eq!(start_line, 2);
                assert_eq!(field_lines, vec![2, 3]);
            }
            Read::Eof => panic!(),
        }
        assert!(matches!(r.read(), Read::Record { start_line: 4, .. }));
    }
}
