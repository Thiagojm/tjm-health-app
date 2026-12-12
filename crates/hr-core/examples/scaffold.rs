//! Development tool: scaffolds a complete record folder, as the app's install
//! wizard will (spec §4.5), and validates it.
//!
//!     cargo run -p hr-core --example scaffold -- <dir> --name Ana [--id ana]
//!         [--profile lay|health-professional] [--git]

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use hr_core::method::{Config, Profile, VALIDATOR_NAME, write_new_record};

const USAGE: &str =
    "usage: scaffold <dir> --name <name> [--id <id>] [--profile lay|health-professional] [--git]";

/// Derives a kebab-case id from a display name ("João Pedro" → "joao-pedro").
fn id_from_name(name: &str) -> String {
    let mut id = String::new();
    for c in name.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    id.trim_end_matches('-').to_string()
}

/// Builds `hr-validate` with the same profile as this example and returns it.
fn build_validator() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    // target/<profile>/examples/scaffold[.exe]
    let profile_dir = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("cannot locate the target directory")?;
    let mut cmd = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.args(["build", "-q", "-p", "hr-core", "--bin", "hr-validate"]);
    if profile_dir.file_name().is_some_and(|n| n == "release") {
        cmd.arg("--release");
    }
    let status = cmd.status().map_err(|e| format!("running cargo: {e}"))?;
    if !status.success() {
        return Err("building hr-validate failed".into());
    }
    Ok(profile_dir.join(VALIDATOR_NAME))
}

fn git(root: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git not available: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let (mut dir, mut name, mut id, mut profile, mut use_git) =
        (None, None, None, Profile::Lay, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--name" => name = args.next(),
            "--id" => id = args.next(),
            "--git" => use_git = true,
            "--profile" => {
                profile = match args.next().as_deref() {
                    Some("lay") => Profile::Lay,
                    Some("health-professional") => Profile::HealthProfessional,
                    other => return Err(format!("unknown profile {other:?}\n{USAGE}")),
                }
            }
            _ if a.starts_with('-') => return Err(format!("unknown flag {a}\n{USAGE}")),
            _ if dir.is_none() => dir = Some(PathBuf::from(a)),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(root), Some(name)) = (dir, name) else {
        return Err(USAGE.into());
    };
    let id = id.unwrap_or_else(|| id_from_name(&name));
    let config = Config::new(&id, &name, profile, use_git);

    let validator = build_validator()?;
    write_new_record(&root, &config, Some(&validator)).map_err(|e| e.to_string())?;
    println!(
        "scaffolded {} (person {id}, profile {profile:?}, git {use_git})",
        root.display()
    );

    // Validate with the copied binary, from the folder root, as an agent would.
    let out = Command::new(root.join(".health/bin").join(VALIDATOR_NAME))
        .current_dir(&root)
        .output()
        .map_err(|e| format!("running the copied validator: {e}"))?;
    print!("{}", String::from_utf8_lossy(&out.stdout));
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        return Err(format!("validation failed ({})", out.status));
    }

    if use_git {
        let done = git(&root, &["init", "-q"])
            .and_then(|()| git(&root, &["add", "-A"]))
            .and_then(|()| {
                git(
                    &root,
                    &["commit", "-q", "-m", "chore: initialize health record"],
                )
            });
        match done {
            Ok(()) => println!("git: initialized with commit \"chore: initialize health record\""),
            Err(e) => println!("git: not committed: {e}"),
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("scaffold: {e}");
            ExitCode::FAILURE
        }
    }
}
