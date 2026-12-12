//! Core of the personal health record: the strict CSV reader and the
//! validator, ported from the Go reference in `prototype/tools/validate`.

pub mod csv;
mod frontmatter;
pub mod paths;
pub mod primitives;
pub mod validate;
pub mod violation;

pub use validate::{Error, validate};
pub use violation::Violation;
