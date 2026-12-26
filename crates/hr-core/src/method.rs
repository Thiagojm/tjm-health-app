//! Method generation (spec §4.5): the managed files of a record folder are a
//! pure function of the embedded `method/` assets and `.health/config.toml`.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use include_dir::{Dir, include_dir};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::SCHEMA_VERSION;

static METHOD: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../method");

/// Version of the embedded method; equal to the app version.
pub const METHOD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// File name of the validator binary on this OS.
pub const VALIDATOR_NAME: &str = if cfg!(windows) {
    "hr-validate.exe"
} else {
    "hr-validate"
};

/// Generated files: slash-separated path relative to the record root → bytes.
pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    Lay,
    HealthProfessional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NumberFormat {
    CommaDecimal,
    PointDecimal,
}

/// `.health/config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub record: RecordSettings,
    /// Person id (folder name under `people/`) → settings.
    #[serde(default)]
    pub people: BTreeMap<String, PersonSettings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordSettings {
    pub language: String,
    pub country: String,
    pub number_format: NumberFormat,
    pub profile: Profile,
    pub git: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonSettings {
    /// Display name.
    pub name: String,
}

/// Record languages with a method locale (`method/locales/<code>/`).
pub const LANGUAGES: [&str; 2] = ["pt-BR", "en"];

/// The number format of a record language (roadmap Phase 4 decision 4).
pub fn number_format_for(language: &str) -> NumberFormat {
    if language == "pt-BR" {
        NumberFormat::CommaDecimal
    } else {
        NumberFormat::PointDecimal
    }
}

impl Config {
    /// Sets the record language and country; the number format follows the
    /// language.
    pub fn with_locale(mut self, language: &str, country: &str) -> Config {
        self.record.language = language.into();
        self.record.country = country.into();
        self.record.number_format = number_format_for(language);
        self
    }

    /// A pt-BR / BR record with one person; see `with_locale`.
    pub fn new(person_id: &str, name: &str, profile: Profile, git: bool) -> Config {
        Config {
            record: RecordSettings {
                language: "pt-BR".into(),
                country: "BR".into(),
                number_format: NumberFormat::CommaDecimal,
                profile,
                git,
            },
            people: BTreeMap::from([(person_id.to_string(), PersonSettings { name: name.into() })]),
        }
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("config always serializes")
    }

    pub fn from_toml(text: &str) -> Result<Config, toml::de::Error> {
        toml::from_str(text)
    }
}

/// `.health/method.toml`: versions plus the manifest of managed files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodManifest {
    pub schema_version: u32,
    pub method_version: String,
    pub app_version: String,
    /// Managed files the user deleted and chose to keep deleted (spec §4.6).
    /// Before `files`: TOML values precede arrays of tables.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deleted: Vec<String>,
    pub files: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub path: String,
    pub sha256: String,
}

impl MethodManifest {
    pub fn new(files: &Files) -> MethodManifest {
        MethodManifest {
            schema_version: SCHEMA_VERSION,
            method_version: METHOD_VERSION.into(),
            app_version: METHOD_VERSION.into(),
            deleted: vec![],
            files: files
                .iter()
                .map(|(path, bytes)| ManifestEntry {
                    path: path.clone(),
                    sha256: sha256_hex(bytes),
                })
                .collect(),
        }
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("manifest always serializes")
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug)]
pub enum Error {
    /// No `method/locales/<language>/` folder.
    UnsupportedLanguage(String),
    /// A person id that is not lowercase ASCII kebab-case.
    InvalidPersonId(String),
    /// The target folder exists and is not empty.
    NotEmpty(String),
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedLanguage(l) => write!(f, "unsupported language {l:?}"),
            Error::InvalidPersonId(id) => {
                write!(f, "person id {id:?} must be lowercase ASCII kebab-case")
            }
            Error::NotEmpty(p) => write!(f, "{p} exists and is not empty"),
            Error::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

/// Every embedded asset, keyed by its slash path under `method/`.
fn assets() -> BTreeMap<String, &'static [u8]> {
    fn walk(dir: &'static Dir<'static>, out: &mut BTreeMap<String, &'static [u8]>) {
        for f in dir.files() {
            let path = f.path().to_string_lossy().replace('\\', "/");
            out.insert(path, f.contents());
        }
        for d in dir.dirs() {
            walk(d, out);
        }
    }
    let mut out = BTreeMap::new();
    walk(&METHOD, &mut out);
    out
}

fn asset(path: &str) -> &'static [u8] {
    assets()
        .get(path)
        .copied()
        .unwrap_or_else(|| panic!("method asset {path} is missing"))
}

/// Assets under `prefix/`, keyed by the rest of their path.
fn assets_under(prefix: &str) -> Vec<(String, &'static [u8])> {
    let prefix = format!("{prefix}/");
    assets()
        .into_iter()
        .filter_map(|(p, b)| p.strip_prefix(&prefix).map(|rest| (rest.to_string(), b)))
        .collect()
}

fn language_name(code: &str) -> String {
    match code {
        "pt-BR" => "Brazilian Portuguese (pt-BR)".into(),
        "en" => "English (en)".into(),
        other => other.into(),
    }
}

/// Fills `{{key}}` placeholders; every placeholder must be known.
fn render(template: &str, vars: &[(String, String)]) -> String {
    let mut s = template.to_string();
    for (k, v) in vars {
        s = s.replace(&format!("{{{{{k}}}}}"), v);
    }
    assert!(!s.contains("{{"), "unresolved placeholder in rules");
    s
}

fn rule(name: &str) -> &'static str {
    std::str::from_utf8(asset(&format!("rules/{name}.md"))).expect("rules are UTF-8")
}

/// Placeholder values shared by the rules and the skills. The requests come
/// from the catalog of the record language: `requests_<skill>` with
/// underscores for each skill.
fn placeholders(config: &Config, requests: &[Prompt]) -> Vec<(String, String)> {
    let r = &config.record;
    let people = if config.people.is_empty() {
        "none yet".to_string()
    } else {
        config
            .people
            .iter()
            .map(|(id, p)| format!("`{id}` ({})", p.name))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let example = config.people.keys().next().map_or("<id>", String::as_str);
    // Words the rules quote in the record language: the app's "add a
    // person" button and the labels of an AI action's notes.
    let [add_person, subject, why, how, data, source] = if r.language == "en" {
        ["Add a person", "Subject", "Why", "How", "Data", "Source"]
    } else {
        [
            "Adicionar pessoa",
            "Assunto",
            "Por quê",
            "Como",
            "Dados",
            "Fonte",
        ]
    };
    let mut vars: Vec<(String, String)> = [
        ("language", language_name(&r.language)),
        ("country", r.country.clone()),
        ("people", people),
        ("person_example", example.into()),
        ("add_person", add_person.into()),
        ("subject", subject.into()),
        ("why", why.into()),
        ("how", how.into()),
        ("data", data.into()),
        ("source", source.into()),
    ]
    .map(|(k, v)| (k.to_string(), v))
    .into();
    for skill in skill_names() {
        vars.push((
            format!("requests_{}", skill.replace('-', "_")),
            quoted_requests(requests, &skill),
        ));
    }
    vars
}

/// The example requests of a skill, quoted and comma-separated.
fn quoted_requests(requests: &[Prompt], skill: &str) -> String {
    requests
        .iter()
        .filter(|p| p.skill == skill)
        .map(|p| format!("\"{}\"", p.text))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Names of the embedded skills (`method/skills/<name>.md`).
fn skill_names() -> Vec<String> {
    assets_under("skills")
        .into_iter()
        .filter_map(|(p, _)| p.strip_suffix(".md").map(str::to_string))
        .collect()
}

/// `.agents/skills/<name>/SKILL.md` for every skill. `{{requests}}` sits in
/// a double-quoted YAML scalar, so its quotes are escaped.
fn skills(vars: &[(String, String)], requests: &[Prompt]) -> Files {
    skill_names()
        .into_iter()
        .map(|name| {
            let mut vars = vars.to_vec();
            vars.push((
                "requests".into(),
                quoted_requests(requests, &name).replace('"', "\\\""),
            ));
            let template =
                std::str::from_utf8(asset(&format!("skills/{name}.md"))).expect("skills are UTF-8");
            (
                format!(".agents/skills/{name}/SKILL.md"),
                render(template, &vars).into_bytes(),
            )
        })
        .collect()
}

fn agents_md(config: &Config, vars: &[(String, String)]) -> String {
    let r = &config.record;
    let fragments = [
        "core",
        match r.profile {
            Profile::Lay => "profile-lay",
            Profile::HealthProfessional => "profile-health-professional",
        },
        match r.number_format {
            NumberFormat::CommaDecimal => "locale-comma-decimal",
            NumberFormat::PointDecimal => "locale-point-decimal",
        },
        if r.git { "git" } else { "no-git" },
        "validator",
    ];
    let text: String = fragments.iter().map(|f| rule(f)).collect();
    render(&text, vars)
}

fn check_language(config: &Config) -> Result<(), Error> {
    let lang = &config.record.language;
    if assets_under(&format!("locales/{lang}")).is_empty() {
        return Err(Error::UnsupportedLanguage(lang.clone()));
    }
    Ok(())
}

/// The managed files for `config` (spec §4.2): rules, skills, guide, git files,
/// format reference, reference tables, templates. Deterministic.
pub fn generate(config: &Config) -> Result<Files, Error> {
    check_language(config)?;
    let locale = format!("locales/{}", config.record.language);
    let mut files = Files::new();
    let requests = prompts(&config.record.language, None)?;
    let vars = placeholders(config, &requests);
    files.insert("AGENTS.md".into(), agents_md(config, &vars).into_bytes());
    files.extend(skills(&vars, &requests));
    files.insert(
        "CLAUDE.md".into(),
        b"@AGENTS.md\n\nAll rules are in AGENTS.md.\n".to_vec(),
    );
    files.insert(
        "README.md".into(),
        asset(&format!("{locale}/README.md")).to_vec(),
    );
    files.insert(".gitignore".into(), asset("root/gitignore").to_vec());
    files.insert(
        ".gitattributes".into(),
        asset("root/gitattributes").to_vec(),
    );
    files.insert(
        ".health/docs/format.md".into(),
        asset(&format!("{locale}/format.md")).to_vec(),
    );
    for (rest, bytes) in assets_under("reference") {
        if rest == LABELS_EN {
            continue; // UI-only table, never written into a record
        }
        files.insert(format!("reference/{rest}"), bytes.to_vec());
    }
    for (rest, bytes) in assets_under(&format!("{locale}/templates")) {
        files.insert(format!("templates/{rest}"), bytes.to_vec());
    }
    Ok(files)
}

/// A short request of the catalog (`prompts.toml`): what the user says to
/// the agent, in the record language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prompt {
    pub key: String,
    /// The skill that answers it (`method/skills/<skill>.md`).
    pub skill: String,
    pub text: String,
    /// One line about what happens.
    pub hint: String,
}

/// The request catalog for `language`, in file order. `person` is the
/// person's display name, added to each text when the record has several
/// people.
pub fn prompts(language: &str, person: Option<&str>) -> Result<Vec<Prompt>, Error> {
    #[derive(Deserialize)]
    struct Catalog {
        prompt: Vec<Prompt>,
    }
    let path = format!("locales/{language}/prompts.toml");
    let bytes = assets()
        .get(&path)
        .copied()
        .ok_or_else(|| Error::UnsupportedLanguage(language.into()))?;
    let mut catalog: Catalog = toml::from_str(std::str::from_utf8(bytes).expect("UTF-8"))
        .expect("embedded prompts.toml parses");
    if let Some(name) = person {
        for p in &mut catalog.prompt {
            p.text = format!("{} ({name})", p.text);
        }
    }
    Ok(catalog.prompt)
}

/// Derives a person id from a display name ("João Pedro" → "joao-pedro").
pub fn person_id_from_name(name: &str) -> String {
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

/// Whether `id` is a valid person id (lowercase ASCII kebab-case).
pub fn is_person_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

/// The skeleton of a new person, under `people/<id>/` (not managed: it is
/// the person's data from then on).
pub fn scaffold_person(config: &Config, id: &str) -> Result<Files, Error> {
    if !is_person_id(id) {
        return Err(Error::InvalidPersonId(id.into()));
    }
    check_language(config)?;
    Ok(assets_under(&format!(
        "locales/{}/templates/person",
        config.record.language
    ))
    .into_iter()
    .map(|(rest, bytes)| (format!("people/{id}/{rest}"), bytes.to_vec()))
    .collect())
}

/// Id of the fictitious person of the demo record.
pub const DEMO_PERSON_ID: &str = "demo";
/// Display name of the demo person in the pt-BR demo.
pub const DEMO_PERSON_NAME: &str = "Ana Demonstração";

/// Display name of the demo person in `language`'s demo (fictitious).
pub fn demo_person_name(language: &str) -> &'static str {
    if language == "en" {
        "Ana Demo"
    } else {
        DEMO_PERSON_NAME
    }
}

/// English labels of the shipped reference ids (`method/reference/labels-en.csv`,
/// roadmap Phase 4C), for the app UI only.
const LABELS_EN: &str = "labels-en.csv";

/// Kind of an English label: an analyte or a measurement metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LabelKind {
    Analyte,
    Metric,
}

/// `(kind, id)` → English label, from the embedded table.
pub fn labels_en() -> BTreeMap<(LabelKind, String), String> {
    let mut reader = crate::csv::Reader::new(asset(&format!("reference/{LABELS_EN}")));
    let mut out = BTreeMap::new();
    let mut header = true;
    while let crate::csv::Read::Record {
        fields: row, err, ..
    } = reader.read()
    {
        assert!(err.is_none(), "labels-en.csv parses");
        if std::mem::take(&mut header) {
            continue;
        }
        let kind = match row[0].as_str() {
            "analyte" => LabelKind::Analyte,
            "metric" => LabelKind::Metric,
            other => panic!("labels-en.csv: unknown kind {other:?}"),
        };
        out.insert((kind, row[1].clone()), row[2].clone());
    }
    out
}

/// The demo person's files (`method/demo/<language>/people/demo/`), under
/// `people/demo/`. Embedded with the method but never part of a generated
/// record (roadmap phase 2 spec §4.4).
pub fn demo_person(language: &str) -> Result<Files, Error> {
    let files: Files = assets_under(&format!("demo/{language}/people/{DEMO_PERSON_ID}"))
        .into_iter()
        .map(|(rest, bytes)| (format!("people/{DEMO_PERSON_ID}/{rest}"), bytes.to_vec()))
        .collect();
    if files.is_empty() {
        return Err(Error::UnsupportedLanguage(language.into()));
    }
    Ok(files)
}

fn write_files(root: &Path, files: &Files) -> io::Result<()> {
    for (rel, bytes) in files {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("files live under the root"))?;
        fs::write(path, bytes)?;
    }
    Ok(())
}

/// Writes `files` under `root`, creating folders; existing files are replaced.
pub fn write_files_under(root: &Path, files: &Files) -> Result<(), Error> {
    Ok(write_files(root, files)?)
}

/// Install steps 1–4 of spec §4.5 into an empty or missing folder: managed
/// files, a skeleton per configured person, `.health/base/`, `config.toml`,
/// `method.toml`, `inbox/`, and the validator binary when one is given.
/// On failure the steps already done are left as they are.
pub fn write_new_record(
    root: &Path,
    config: &Config,
    validator: Option<&Path>,
) -> Result<(), Error> {
    if root.exists() && fs::read_dir(root)?.next().is_some() {
        return Err(Error::NotEmpty(root.display().to_string()));
    }
    let managed = generate(config)?;
    let mut people = Files::new();
    for id in config.people.keys() {
        people.extend(scaffold_person(config, id)?);
    }
    fs::create_dir_all(root.join("inbox"))?;
    write_files(root, &managed)?;
    write_files(root, &people)?;
    let base: Files = managed
        .iter()
        .map(|(p, b)| (format!(".health/base/{p}"), b.clone()))
        .collect();
    write_files(root, &base)?;
    if let Some(bin) = validator {
        let dir = root.join(".health/bin");
        fs::create_dir_all(&dir)?;
        fs::copy(bin, dir.join(VALIDATOR_NAME))?;
    }
    fs::write(root.join(".health/config.toml"), config.to_toml())?;
    // Written last: its presence marks a complete install.
    fs::write(
        root.join(".health/method.toml"),
        MethodManifest::new(&managed).to_toml(),
    )?;
    Ok(())
}
