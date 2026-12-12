use std::fmt;

/// One problem found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Slash-separated, relative to the root.
    pub path: String,
    /// 1-based; 0 when not tied to a line.
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "{}:{}: {}", self.path, self.line, self.msg)
        } else {
            write!(f, "{}: {}", self.path, self.msg)
        }
    }
}
