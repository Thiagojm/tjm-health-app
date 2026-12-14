//! Coded errors and report lines (roadmap phase 4 spec R12). The UI shows
//! `error.<code>` (or `msg.<code>`) from its catalog with `params`, and falls
//! back to `message` (the pt-BR text, or the raw text of an OS or core
//! error) when the catalog has no entry for the code.

use std::collections::BTreeMap;
use std::fmt;
use std::io;

use hr_core::{method, plan};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppError {
    pub code: &'static str,
    pub params: BTreeMap<&'static str, String>,
    pub message: String,
}

/// A report line (`Report.steps` / `warnings`): the same shape as an error.
pub type Msg = AppError;

impl AppError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        AppError {
            code,
            params: BTreeMap::new(),
            message: message.into(),
        }
    }

    pub fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.params.insert(name, value.to_string());
        self
    }

    /// An error whose text has no code of its own (an OS or library error).
    pub fn internal(message: impl ToString) -> Self {
        AppError::new("internal", message.to_string())
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}

impl From<String> for AppError {
    fn from(s: String) -> Self {
        AppError::internal(s)
    }
}

impl From<&str> for AppError {
    fn from(s: &str) -> Self {
        AppError::internal(s)
    }
}

impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        AppError::new("io", e.to_string())
    }
}

impl From<method::Error> for AppError {
    fn from(e: method::Error) -> Self {
        let message = e.to_string();
        match e {
            method::Error::UnsupportedLanguage(l) => {
                AppError::new("method.unsupported_language", message).with("language", l)
            }
            method::Error::InvalidPersonId(id) => {
                AppError::new("method.invalid_person_id", message).with("id", id)
            }
            method::Error::NotEmpty(p) => {
                AppError::new("method.not_empty", message).with("path", p)
            }
            method::Error::Io(_) => AppError::new("io", message),
        }
    }
}

impl From<plan::Error> for AppError {
    fn from(e: plan::Error) -> Self {
        let message = e.to_string();
        match e {
            plan::Error::Method(m) => m.into(),
            plan::Error::Io(_) => AppError::new("io", message),
            plan::Error::Config(_) => AppError::new("plan.config", message),
            plan::Error::Stale(p) => AppError::new("plan.stale", message).with("path", p),
        }
    }
}

impl From<hr_core::Error> for AppError {
    fn from(e: hr_core::Error) -> Self {
        let message = e.to_string();
        match e {
            hr_core::Error::ReadPeople { .. } => AppError::new("load.read_people", message),
            hr_core::Error::PersonNotFound { person, .. } => {
                AppError::new("load.person_not_found", message).with("id", person)
            }
            hr_core::Error::Method { .. } => AppError::new("load.method", message),
            hr_core::Error::SchemaTooNew { found, supported } => {
                AppError::new("load.schema_too_new", message)
                    .with("found", found)
                    .with("supported", supported)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_object() {
        let e = AppError::new("confine.outside", "caminho fora da pasta do registro: ../x")
            .with("path", "../x");
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({
                "code": "confine.outside",
                "params": { "path": "../x" },
                "message": "caminho fora da pasta do registro: ../x",
            })
        );
    }

    #[test]
    fn maps_core_errors() {
        let e: AppError = method::Error::UnsupportedLanguage("xx".into()).into();
        assert_eq!(e.code, "method.unsupported_language");
        assert_eq!(e.params["language"], "xx");
        let e: AppError = plan::Error::Method(method::Error::NotEmpty("d".into())).into();
        assert_eq!(e.code, "method.not_empty");
        let e: AppError = hr_core::Error::SchemaTooNew {
            found: 3,
            supported: 2,
        }
        .into();
        assert_eq!(
            (e.code, e.params["found"].as_str()),
            ("load.schema_too_new", "3")
        );
        let e: AppError = String::from("x").into();
        assert_eq!((e.code, e.message.as_str()), ("internal", "x"));
    }
}
