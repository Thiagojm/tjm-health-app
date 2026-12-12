//! hr-validate: checks the structured data of a personal health record.
//!
//! Usage: hr-validate [-root .] [-person <id>]
//!
//! It never modifies files. Exit code 0 means no violations, 1 means
//! violations were found, 2 means the tool itself could not run. Flags follow
//! Go's `flag` package, like the reference implementation.

use std::process::ExitCode;

const USAGE: &str = "Usage of hr-validate:
  -person string
    \tvalidate only this person id
  -root string
    \trepository root (default \".\")";

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}\n{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut root = String::from(".");
    let mut person = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--" || arg.len() < 2 || !arg.starts_with('-') {
            break; // remaining arguments are positional and ignored, as in Go
        }
        let body = arg.strip_prefix("--").unwrap_or(&arg[1..]);
        if body.is_empty() || body.starts_with('-') || body.starts_with('=') {
            return usage_error(&format!("bad flag syntax: {arg}"));
        }
        let (name, inline) = match body.split_once('=') {
            Some((n, v)) => (n, Some(v.to_string())),
            None => (body, None),
        };
        let target = match name {
            "root" => &mut root,
            "person" => &mut person,
            "h" | "help" => {
                eprintln!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            _ => return usage_error(&format!("flag provided but not defined: -{name}")),
        };
        *target = match inline.or_else(|| args.next()) {
            Some(v) => v,
            None => return usage_error(&format!("flag needs an argument: -{name}")),
        };
    }

    match hr_core::validate(&root, &person) {
        Err(e) => {
            eprintln!("validate: {e}");
            ExitCode::from(2)
        }
        Ok(vs) => {
            for v in &vs {
                println!("{v}");
            }
            println!("{} violation(s)", vs.len());
            if vs.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
    }
}
