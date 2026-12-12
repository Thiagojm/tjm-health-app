//! Core of the personal health record: the data model and loader, the
//! validator (ported from the prototype's Go validator, retired after parity,
//! plus the schema v1 rules), and method generation.

pub mod csv;
pub mod frontmatter;
pub mod load;
pub mod method;
pub mod model;
pub mod paths;
pub mod plan;
pub mod primitives;
pub mod upgrade;
pub mod validate;
pub mod violation;

pub use load::{SCHEMA_VERSION, load};
pub use model::Record;
pub use validate::{Error, validate};
pub use violation::Violation;
