# Personal Health Record Desktop App (Tauri) — Design

- **Status:** Approved by the user on 2026-12-12; amended the same day (public GitHub repository, MIT license, Linux verified via GitHub Actions CI — §10 items 17–19)
- **Date:** 2026-12-12
- **Inputs:** `README.md`; `prototype/docs/specs/2026-12-05-personal-health-record-design.md` (the "prototype spec"); `prototype/CLAUDE.md`; `prototype/tools/validate/main.go` and `main_test.go`; decisions from the 2026-12-12 brainstorming session (§10).

## 1. Context and problem

The user, a physician, runs a working personal health record (the "prototype") in a private repository. It is Markdown event notes with YAML frontmatter plus long-format CSVs (`lab-results.csv`, `measurements.csv`), canonical reference tables (`reference/analytes.csv` with LOINC, `reference/metrics.csv`), and verbatim-transcription rules. An AI agent (Claude Code) follows `CLAUDE.md` to interview the user, ingest lab/imaging reports from `inbox/`, show a review summary before committing, and write analyses that separate fact from interpretation. A stdlib-only Go validator (`prototype/tools/validate`) enforces the data rules (prototype spec §4.8).

The method works, but only for someone who can set up a repository, write agent rules, and read CSVs by hand. The goal is a distributable desktop app for individual use that:

1. **scaffolds** the same method into a folder the user chooses, so the user drives the interview and ingestion with **their own** AI agent (the app has no built-in AI); and
2. then acts as a **read-only dashboard** over that folder: trends, timeline, problems, pending actions, latest analysis.

Fixed constraints (decided before this session, not re-opened): Tauri; Markdown + CSV stay the source of truth (no database); the validator is ported to Rust; this repository is public on GitHub (`Thiagojm/tjm-health-app`, MIT) and is pushed only when the user asks; the prototype's real data (`D:\Projetos\tjm-health\people\`) is never read during development.

Confirmed current state of this repository: `README.md`, `.gitignore`, `.gitattributes`, and `prototype/` (generic method, Go validator with tests and fixtures under `prototype/tools/validate/testdata/valid`, no personal data). One commit. No application code.

## 2. Goals and non-goals

### Goals

1. A Tauri desktop app for **Windows and Linux** (Ubuntu and Omarchy/Arch) that installs the method into a new folder or adopts an existing prototype-format folder.
2. Agent-agnostic rules: `AGENTS.md` (full rules) plus `CLAUDE.md` (imports `AGENTS.md`), generated from install-time settings (language, country, profile, git, person).
3. A Rust crate `hr-core` with a library (shared by the app and the CLI) and a CLI binary `hr-validate`. Before any new rule is added, it must reach output parity with the Go validator.
4. A versioned method (`schema_version`, `method_version`) and an upgrade flow that previews a diff before writing and preserves the user's edits (three-way merge).
5. A file-watching, read-only dashboard: per-analyte charts with reference band and flags, measurements, timeline linking to documents and original attachments, active problems and monitored findings, pending and AI-suggested actions, the latest AI analysis, validation status, and an inbox count.
6. Structured formats for problems, actions (including AI suggestions), and analyses, enforced by the validator.
7. Onboarding for non-technical users: notices, a setup wizard, a first-steps guide for getting an AI agent with file access (Claude Desktop, Code tab, as the primary path), and "copy prompt" buttons.
8. Privacy by construction: everything stays local and there is no telemetry. The only network use is the update check (on by default, can be turned off, disclosed at install).
9. Auto-update through the Tauri updater with a static manifest on GitHub Releases. Its release pipeline is the last phase and needs the user's updater key and an explicit request to create a release.

### Non-goals (v1)

- Any built-in AI, model API calls, OCR, or PDF text extraction in the app.
- Editing clinical data in the app (all edits are made by the user's agent). The only data write is copying files into `inbox/` (§4.8).
- macOS builds; mobile; multi-user or server sync; cloud backup; encryption at rest. (A local zip backup was added later: [`2026-12-13-roadmap-phase1-design.md`](2026-12-13-roadmap-phase1-design.md) §4.3.)
- Languages other than pt-BR in templates and UI (the structure is ready for more; §4.3).
- Code signing (the app ships unsigned; SmartScreen warns on first install).
- Launching or controlling the user's AI agent.
- Database or index files; caches that are not rebuilt from the files on every load.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance criterion |
|---|-------------|----------------------|
| R1 | Scaffold a new folder | Running the wizard on an empty folder produces the tree in §4.2. `hr-validate` reports 0 violations on it. `AGENTS.md` reflects the chosen language, country, profile, git choice, and validator path. |
| R2 | Adopt an existing folder | Opening a prototype-format folder (has `reference/` and `people/`, no `.health/`) shows a preview of files to add and files that differ. Nothing is written before confirmation. Existing `people/**`, `reference/**` rows, `docs/`, `tools/`, and `go.mod` are never modified or deleted. |
| R3 | Agent-agnostic rules | `AGENTS.md` holds the complete rules. `CLAUDE.md` contains `@AGENTS.md` plus one sentence and no other rules. |
| R4 | Profile | `lay` (default) and `health-professional` profiles generate different tone blocks. Switching the profile in settings goes through the upgrade preview (§4.6). |
| R5 | Validator CLI in the folder | `.health/bin/hr-validate[.exe]` exists for the OS on which the folder was installed or opened. Run from the folder root, it exits 0/1/2 with the same semantics as the Go validator. |
| R6 | Parity | For every case in the parity corpus (§4.4.3), `hr-validate` and `go run ./tools/validate` produce identical exit codes and stdout, byte for byte (the documented deviations in §4.4.3 item 5 are kept out of the corpus). Holds on Windows (locally and in CI) and Linux (GitHub Actions `ubuntu-latest`). |
| R7 | Shared parser | The dashboard's data and its validation panel come from `hr-core`. The violation list shown in the app equals the CLI output for the same tree. |
| R8 | Schema v1 additions | `problems.csv`, `actions.csv`, and `analyses/*.md` (§4.3) are validated by `hr-core`, with one test per rule. |
| R9 | Versioned method and upgrade | `.health/method.toml` records `schema_version`, `method_version`, and a manifest of managed files with hashes. When a newer app opens the folder, it shows the per-file plan (§4.6) with diffs. It writes only after confirmation, with a backup, and never discards a user edit silently. |
| R10 | Newer schema protection | A folder whose `schema_version` is greater than the app supports opens in read-only mode with a banner. Upgrade and inbox copy are disabled. The CLI exits 2 with a clear message. |
| R11 | Dashboard | For the fixture person, the app shows: lab charts with reference band and flag markers; measurement charts; timeline entries that open the rendered Markdown and the original attachment; open actions sorted by overdue, due date, and priority, with origin badges; active problems and monitored findings; the latest analysis rendered with an AI banner; validation status; inbox count. |
| R12 | Live update | An external edit to any CSV or `.md` in the folder is reflected in the dashboard within 2 s without restarting the app. |
| R13 | Inbox copy | Dropping files on the app copies them into `inbox/` without altering or moving the source. A name collision gets a ` (2)` suffix. Nothing else in the folder is written by the dashboard. |
| R14 | Onboarding | The first-steps screen offers "Abrir pasta", a guide for Claude Desktop (Code tab) and for other agents, and copy-prompt buttons (interview, import inbox, analysis) filled in with the selected person. |
| R15 | Notices | Before the first folder is created or adopted, the user must accept the notices in §4.9. The dashboard shows a permanent "não substitui avaliação médica" footer and an AI banner on analyses. |
| R16 | Privacy | With the update check disabled, the app makes no network request (verified with a traffic capture). With it enabled, the only host contacted is the GitHub Releases URL. No telemetry or crash reporting exists. |
| R17 | git (optional) | When git is installed, the wizard's "versionar com git" box is checked by default. If kept checked: `git init`, an initial commit, a git-specific rules block, and app commits limited to the files the app itself changed (§4.6). Without git, the rules say to show the review summary and skip commits. |
| R18 | Packaging | Windows NSIS installer (per-user, no admin); Linux AppImage and `.deb`, built in GitHub Actions. The Windows installer installs and launches on Windows 11; the Linux artifacts install and launch on the user's Omarchy machine; the Ubuntu build passes CI and a headless launch smoke test (`xvfb-run`). |
| R19 | Auto-update | When a release pipeline exists, an installed build detects a higher version in the `latest.json` on GitHub Releases, asks the user, verifies the updater signature, and updates. Updates cover Windows (NSIS) and Linux (AppImage only). |

## 4. Chosen approach

### 4.1 Repository layout (this repo)

```
tjm-health-app/
├── Cargo.toml                 # workspace: crates/hr-core, app/src-tauri
├── crates/hr-core/
│   ├── src/lib.rs             # model, loader, validator, method generation, merge planning
│   ├── src/bin/hr-validate.rs # CLI
│   └── tests/                 # ported Go tests, schema-v1 tests, parity harness
├── method/                    # installable assets, embedded into the binaries at build time
│   ├── rules/                 # English rule fragments (core, profile-*, locale-*, git, no-git)
│   ├── locales/pt-BR/         # templates/, README.md (user guide), prompts.toml, format.md
│   └── reference/             # analytes.csv, metrics.csv (seed)
├── app/                       # Tauri v2 app: src-tauri/ (Rust) + src/ (Svelte 5 + TS)
├── prototype/                 # Go reference; kept until parity is accepted (§4.4.3)
└── docs/specs, docs/plans
```

`method/` is embedded in the binaries with `include_dir`, so the installed content is deterministic for a given app version, and the upgrade base can be regenerated exactly.

### 4.2 Installed folder layout

```
<record-root>/
├── AGENTS.md                 # managed, generated (§4.5)
├── CLAUDE.md                 # managed: "@AGENTS.md" + one sentence
├── README.md                 # managed: pt-BR user guide
├── .gitignore                # managed: inbox/, .health/backups/, .health/bin/, OS junk, *.tmp
├── .gitattributes            # managed: as prototype spec §4.10
├── .health/
│   ├── config.toml           # user settings (edited by the app's settings screen)
│   ├── method.toml           # schema_version, method_version, app_version, managed-file manifest (path, sha256)
│   ├── base/                 # pristine managed files as generated at the installed version (upgrade base)
│   ├── docs/format.md        # managed: full data-format reference for agents and humans
│   ├── bin/hr-validate.exe   # Windows binary (managed, always replaced on upgrade; git-ignored)
│   ├── bin/hr-validate       # Linux binary (added when the folder is opened on Linux; git-ignored)
│   └── backups/<timestamp>/  # pre-upgrade copies (git-ignored)
├── inbox/                    # drop zone (git-ignored)
├── reference/analytes.csv, metrics.csv   # managed with row-level merge (§4.6)
├── templates/                # managed: event templates + person/ skeleton (pt-BR)
└── people/<id>/              # prototype layout (prototype spec §4.1) plus:
    ├── problems.csv
    ├── actions.csv
    └── analyses/YYYY-MM-DD_<topic>.md
```

`config.toml`:

```toml
[record]
language = "pt-BR"            # conversation and content language; v1 offers only pt-BR
country = "BR"                # drives the report number format
number_format = "comma-decimal"  # derived from country; "comma-decimal" | "point-decimal"
profile = "lay"               # "lay" | "health-professional"
git = true

[people.ana]
name = "Ana"                  # display name; the id is the folder name
```

App-level state (recent folders, update-check toggle, last check time) lives in the OS app-config directory, not in the record folder.

### 4.3 Data format: schema v1

Schema v1 is the prototype format (prototype spec §4.2–4.7, unchanged, including the `label_pt` column), plus the following.

**`people/<id>/problems.csv`** — active problems and findings under follow-up.

```
id,title,kind,status,since,resolved,source,notes
hypertension,Hipertensão arterial,problem,active,2019,,,
thyroid-nodule-r,Nódulo tireoidiano à direita (TI-RADS 3),finding,monitoring,2025-11-03,,exams/imaging/2025-11-03_us-thyroid.md,
```

| Column | Rule |
|--------|------|
| `id` | Required, `^[a-z0-9-]+$`, unique within the file. |
| `title` | Required. |
| `kind` | `problem` or `finding`. |
| `status` | `active`, `monitoring`, or `resolved`. |
| `since`, `resolved` | Empty, `YYYY`, `YYYY-MM`, or `YYYY-MM-DD` (valid calendar value). `resolved` is required when `status` = `resolved` and must be empty otherwise. |
| `source` | Empty or a path relative to the person folder that exists. |
| `notes` | Free text. |

**`people/<id>/actions.csv`** — pending items and AI suggestions in one table.

```
id,created,action,category,priority,due,status,origin,source,problem_id,notes
colonoscopy-2027,2026-12-12,Agendar colonoscopia de rastreamento,screening,medium,2027-03,open,ai,analyses/2026-12-12_check-up-review.md,,USPSTF 2021 (grau A, 45–75 anos)
```

| Column | Rule |
|--------|------|
| `id` | Required, `^[a-z0-9-]+$`, unique within the file. |
| `created` | Required, `YYYY-MM-DD`. |
| `action` | Required, imperative text. |
| `category` | `screening`, `exam`, `visit`, `medication`, `lifestyle`, or `other`. |
| `priority` | `high`, `medium`, or `low`. |
| `due` | Empty, `YYYY-MM`, or `YYYY-MM-DD`. |
| `status` | `open`, `done`, or `dismissed`. |
| `origin` | `ai` (suggested by an analysis), `user`, or `clinician` (ordered at a visit). |
| `source` | Path that must exist. Required when `origin` = `ai` and must then point into `analyses/`. Optional otherwise. |
| `problem_id` | Empty or an `id` present in `problems.csv`. |
| `notes` | Free text (evidence level or guideline for AI suggestions). |

**`people/<id>/analyses/YYYY-MM-DD_<topic>.md`** — an event folder with `type: analysis`. Frontmatter: the required keys (`type`, `date`, `title`), plus optional `scope` (list of covered areas) and `generated_by` (agent/model as stated by the agent). Body sections from the template: `## Fatos registrados` (with dates, values, source links), `## Interpretação`, `## Sugestões` (each mirrored as an `actions.csv` row with `origin: ai` and `source` pointing to this file), `## Fontes e nível de evidência`, and the fixed disclaimer line.

**`timeline.md`** keeps the prototype line format `- YYYY-MM-DD — type — title — [file](path)`. The dashboard reads it as a secondary source (§4.7). It is not validated beyond what the prototype validated (nothing).

**i18n readiness:** templates, user guide, prompts, and number-format rules come from `method/locales/<language>/` and `method/rules/locale-*.md`. Adding a language later means adding a locale folder. Adding label columns to `analytes.csv` would require a schema migration (§4.6), which is deliberately not done in v1.

#### Schema v2 (roadmap Phase 3, 2026-12-14)

Schema v2 is v1 plus three relaxations; a folder below v2 keeps the v1 rules ([Phase 3 spec](2026-12-13-roadmap-phase3-design.md) §4.1):

- `actions.csv` `priority` also accepts `urgent` (urgent findings only).
- Analyses accept an optional frontmatter `kind` ∈ `prevention`, `specific` (recommendation analyses); any other value is a violation.
- `origin = ai` accepts a `source` pointing into `analyses/` **or** `exams/`.

The `1 → 2` migration changes only `schema_version` in `.health/method.toml`: applying any upgrade plan stamps the build's version, and `upgrade::status` offers the plan when a folder's `schema_version` is below the build's. New records are created at v2. An app built before v2 opens a v2 folder read-only.

#### Schema v3 (overview and questions, 2026-12-16)

Schema v3 is v2 plus health questions ([overview and questions spec](2026-12-16-overview-and-questions-design.md) §4.2):

- New event folder `people/<id>/questions/` with `type: question` (`YYYY-MM-DD_<topic>.md`, one file per subject, from `templates/question.md`).
- `origin = ai` also accepts a `source` pointing into `questions/`.

The `2 → 3` migration stamps `schema_version` and creates `people/<id>/questions/.gitkeep` for each person when absent. New records and new people are created at v3. An app built before v3 opens a v3 folder read-only.

#### Schema v4 (health summary, 2026-12-16)

Schema v4 is v3 plus the optional `people/<id>/health-summary.md` ([health summary spec](2026-12-16-health-summary-design.md) §4.1), written by the agent from `templates/health-summary.md`. When present, its frontmatter needs `type: health-summary`, a `title` and a valid `date` that is not in the future. It is not an event and does not appear in the timeline.

The `3 → 4` migration only stamps `schema_version`. New records are created at v4. An app built before v4 opens a v4 folder read-only.

### 4.4 `hr-core` and `hr-validate`

#### 4.4.1 Library API (conceptual)

- `load(root) -> Record`: reference tables, people discovered under `people/`, and per person the parsed lab rows, measurements, events (all event folders, including `analyses/`), problems, actions, and timeline entries. Parsing is lenient: unusable rows and files are skipped and reported.
- `validate(root, person: Option<&str>) -> Result<Vec<Violation>, FatalError>`: the full rule set. It is implemented by running checks over the same parsed structures that `load` returns, so the app and the CLI share one parser.
- `Violation { path, line, msg }` with the Go `String()` format (`path:line: msg`, or `path: msg` when `line` = 0). Violations are stably sorted by path and then line, with insertion order within ties exactly as in Go.
- Method generation and merge planning (§4.5, §4.6), so they can be unit-tested without the UI.

#### 4.4.2 CLI

`hr-validate [--root <dir>] [--person <id>]`. The output is identical to Go: one line per violation, then `N violation(s)`. Exit 0 when clean, 1 when there are violations, 2 when validation could not run. Exit 2 also covers a folder whose `schema_version` is newer than the binary supports. The CLI also accepts the Go-style single-dash flags (`-root`, `-person`), so the parity harness can drive both validators with the same arguments.

#### 4.4.3 Parity strategy (Go remains the reference until accepted)

1. **Port the tests:** every Go test (`TestValidTree`, `TestUnresolvedValueAllowedWithNote`, all 25 `TestBrokenCases`, `TestUTF8BOMAccepted`, `TestPersonFilter`) is ported to Rust against the same fixture tree. During parity the fixture is read in place from `prototype/tools/validate/testdata/valid`. It is copied into `crates/hr-core/tests/fixtures/` when the Go code is retired.
2. **Parity harness:** a Rust integration test, ignored by default and run with `cargo test -p hr-core --test parity -- --ignored`. It requires Go. For each case it builds the mutated tree in a temp dir, runs the Go validator and `hr-validate -root <dir>`, and compares exit code and stdout. The Go binary is built once with `go build` (from `prototype/`), because `go run` turns every non-zero exit code into 1.
3. **Corpus:** the Go cases plus extra edge cases that target known semantic traps:
   - CRLF files; a BOM in a CSV and in frontmatter;
   - quoted CSV fields with commas, newlines, and `""`; a bare `"` in an unquoted field (Go rejects it);
   - a trailing empty line; empty files;
   - frontmatter comments, quoted values, inline and block lists, an indented key, a duplicate key, unclosed frontmatter;
   - numbers such as `1e3`, `inf`, `NaN`, `0x1p-2`, `+5`, ` 5`;
   - dates such as `2024-02-29`, `2023-02-29`, `2026-1-05`;
   - Unicode digits in file names (Go's RE2 `\d` is ASCII-only, so Rust must use `[0-9]`);
   - a person folder with uppercase letters; the `-person` filter; a missing `people/` directory.
4. **Semantics mirrored deliberately:** strict RFC 4180 reading as Go's `encoding/csv` does with `LazyQuotes` off and `FieldsPerRecord = -1` (a small hand-written reader, not the lenient `csv` crate defaults); `FieldPos` line numbers for multi-line records; Go `strconv.ParseFloat` acceptance for `isNumber`, including `inf`/`nan`/hex floats; `time.Parse("2006-01-02")` calendar validation; directory iteration in byte-sorted name order.
5. **No normalization; documented deviations.** The CSV reader reproduces Go's parse-error text, so stdout is compared byte for byte. Deviations, kept out of the corpus and documented in `tests/parity.rs`: (a) a CSV parse error in the *first* field of a data row makes the Go validator panic (`FieldPos(0)` on an empty record); `hr-validate` reports `CSV parse error` at the record's line instead; (b) invalid UTF-8 bytes are replaced with U+FFFD before quoting, while Go prints `\xNN`; (c) a CSV path that is a directory or unreadable yields OS-specific error text.
6. **Exit criterion:** zero diffs across the corpus on Windows and Linux, plus all ported tests green. Then the user decides whether to retire `prototype/tools/validate` and `go.mod` (the fixtures move into the crate). Until then, any behavior difference is fixed on the Rust side.
7. **After parity:** the schema v1 additions (§4.3) are Rust-only. Number strictness (for example, rejecting `inf`) may be tightened later only through an explicit spec change.

### 4.5 Method generation (scaffolding)

The inputs are `config.toml` and the embedded `method/`. The outputs are the managed files. Generation is a pure function `generate(method_version, config) -> Map<path, bytes>`.

- **`AGENTS.md`** (English, like the prototype) concatenates rule fragments with placeholders filled in:
  - `core`: the prototype `CLAUDE.md` rules generalized as listed below;
  - `profile-lay` or `profile-health-professional`;
  - `locale-pt-BR`: conversation language and the number-format normalization rule for `comma-decimal` reports;
  - `git` or `no-git`;
  - `validator`: the commands for both OSes: `./.health/bin/hr-validate.exe` and `./.health/bin/hr-validate`.
- **Generalizations from the prototype:**

  | Prototype rule | Generated rule |
  |----------------|----------------|
  | "Owner is a physician; converse in pt-BR; technical language welcome." | Profile block plus `language`. `lay` tells the agent to use plain language, explain terms, never suggest starting, stopping, or changing medication, recommend discussing every finding with a physician, and tell the user to seek care promptly when a value is flagged as critical in the report. `health-professional` restores the prototype tone. |
  | pt-BR thousands and decimal normalization | Locale block selected by `number_format`. |
  | `go run ./tools/validate` | `.health/bin/hr-validate`. |
  | Commit after OK; local-only git | Git block, or a no-git block that says to show the review summary and wait for OK. |
  | Example ids such as `thiago` and commit scopes | Placeholders resolved from `config.toml` people. |
  | Pointers to the prototype spec and plan | Pointer to `.health/docs/format.md`. |

- **New rules in `core`:**
  - maintain `problems.csv` and `actions.csv`;
  - write each analysis to `analyses/` and mirror its suggestions into `actions.csv` with `origin: ai`;
  - never change `status` of actions without the user's confirmation;
  - keep `00-clinical-summary.md` as a narrative consistent with `problems.csv`/`actions.csv`;
  - files in `inbox/` may have been copied there by the app.
- **`CLAUDE.md`** is `@AGENTS.md` plus the line "All rules are in AGENTS.md." It relies on Claude Code's import syntax. Other agents read `AGENTS.md` directly.
- **Person skeleton:** `templates/person/` from the prototype, plus empty `problems.csv` and `actions.csv` with headers and an `analyses/` folder. Templates: the prototype's four event templates plus `analysis.md`.
- **Adding a person** after install is a scaffolding action in the app ("Adicionar pessoa"). It copies the skeleton to `people/<id>/`, adds the person to `config.toml`, and regenerates `AGENTS.md` through the upgrade plan (normally auto-apply, because the user has not edited it).
- **Install sequence:**
  1. create the folders;
  2. write the managed files and the skeleton for the first person;
  3. write `.health/base/` and `method.toml`;
  4. copy the validator binary;
  5. run validation and expect zero violations;
  6. if git is chosen: `git init`, write the config needed for the commit only when the user has no git identity (wizard asks for name/email in that case), and create the initial commit `chore: initialize health record`.

  On any failure, the steps already done are reported and the folder is left as is. Nothing is deleted.

### 4.6 Versioning and upgrade

- `schema_version` (integer, data format; v1 at release) and `method_version` (= app semver) live in `.health/method.toml`, together with a manifest of managed files and their sha256.
- When a folder is opened: if `method_version` < app version, or config changed (profile, person added), the app computes an **upgrade plan**. For each managed file it compares base (B, from `.health/base/`), current (C, on disk), and new (N, generated):

  | Condition | Action |
  |-----------|--------|
  | C = N | Nothing. |
  | C = B ≠ N | Replace with N (auto). |
  | B = N ≠ C | Keep C: the user edited it and the method did not change. |
  | All differ, line-based 3-way merge clean | Propose the merged text (shown as a C→merged diff). |
  | All differ, merge conflicts | User chooses: keep mine (N written as `<file>.new` for the agent to merge), take new (C backed up), or keep both (same as keep mine). |
  | C missing | User chooses: restore N or keep deleted. A deleted file is recorded in the manifest and not offered again. |

- **Adoption (no base exists):** a managed file that is absent is created. A managed file that exists (for example, the prototype's own `CLAUDE.md`, `README.md`, `templates/`) is treated as "all differ, merge conflicts", without auto-merge. For reference CSVs, only ids missing from the user's file are appended, and existing rows are kept as they are.
- **Reference CSVs** are merged by `id`:
  - new ids are appended;
  - a row the user left unchanged (C row = B row) takes the new row;
  - user-modified rows and user-added ids are kept;
  - rows are never removed;
  - the result is shown as a row diff.
- The **validator binary** is always replaced and is not user-editable.
- **Data migrations** (when `schema_version` increases) are explicit Rust functions, one per step. Each produces a previewable file-level change set. v1 ships with migration "0 → 1" for adopted prototype folders: it creates `problems.csv`, `actions.csv`, and `analyses/` per person and touches nothing else.
- **Preview UI:** a file list with an action badge, a side-by-side diff per file, and Apply/Cancel. Apply:
  1. copies every file to be changed into `.health/backups/<timestamp>/`;
  2. writes the files;
  3. updates `.health/base/` and `method.toml`;
  4. runs validation;
  5. if git is enabled and installed, commits only the paths the app changed (`git commit -m "chore: method <old> -> <new>" -- <paths>`).

  A git failure is reported and does not roll back the files.
- **Cancel** leaves the folder untouched. The dashboard remains usable on the old method version, with a non-blocking banner.

### 4.7 Dashboard

The dashboard is read-only and rebuilt from the files on every load.

- **Shell:**
  - folder picker with a recent-folders list (one folder open at a time);
  - person selector (ids from `people/`, names from `config.toml`);
  - permanent footer disclaimer.
- **Overview:**
  - open actions sorted by overdue first, then due date, then priority; each with an origin badge (IA/usuário/médico) and a source link;
  - problems with `active` and `monitoring` status;
  - the latest analysis, rendered, with an AI banner and a list of earlier analyses;
  - validation status (count plus an expandable `path:line: msg` list);
  - inbox file count;
  - the five most recent timeline entries.
- **Labs:**
  - analytes grouped by `panel` from the reference table;
  - per analyte, a chart (ECharts) of numeric values by date;
  - **reference band:** drawn from each row's own `ref_low`/`ref_high`, stepped between points when bounds change; a one-sided bound is drawn as a threshold line;
  - **flags:** markers colored by the recorded `flag` (`H`, `L`, `A`). The app never derives flags.
  - **comparators:** values like `<0.5` are plotted as hollow markers at the bound. Qualitative values appear only in the table below the chart.
  - **units:** the main unit is the analyte's `default_unit` if present in the rows, otherwise the most frequent unit. Rows in another unit use `value_converted` when `unit_converted` equals the main unit. Otherwise they are listed in the table with "unidade diferente — fora do gráfico".
  - **table:** every row verbatim (label, value, unit, reference text, lab, source link).
- **Measurements:** per-metric line charts, with `bp_systolic` and `bp_diastolic` combined in one chart. The table shows context and source.
- **Timeline:**
  - entries from event files (`exams/**`, `visits/`, `analyses/`, sorted by date);
  - plus `timeline.md` lines matching the prototype format whose link does not point to an event file already listed;
  - clicking an entry opens the rendered Markdown in-app; each attachment opens in the OS default app.
- **Rendering:** Markdown is rendered to HTML and sanitized (DOMPurify), with no remote resources. Relative links open in-app; external links open in the system browser.
- **Watching:**
  - the `notify` crate watches the root recursively, ignoring `.git/` and `.health/backups/`;
  - changes are debounced for 500 ms, then the affected person (or everything, for `reference/` and `.health/` changes) is reloaded and an event is sent to the UI;
  - a file caught mid-write shows up as a transient violation and clears on the next event.

### 4.8 App writes and security boundary

- **Writes the app performs:**
  - install;
  - adopt (after preview);
  - upgrade (after preview);
  - add person;
  - settings changes (via upgrade preview when managed files change);
  - copy into `inbox/`;
  - a backup `.zip` of the whole record, to a destination outside the root chosen in a native dialog opened by the backend (added by [`2026-12-13-roadmap-phase1-design.md`](2026-12-13-roadmap-phase1-design.md) §4.3);
  - restore of such a `.zip` into a new folder, never an existing one nor inside a record; the zip and the place are chosen in native dialogs opened by the backend (added 2026-12-26 at the user's request);
  - `git init`/commits limited to the paths above.
- **The app never writes:** `people/**` content other than a new person's skeleton and the schema-migration files listed in §4.6.
- **Backend commands:** all file access goes through Tauri commands in Rust that resolve paths against the opened root, canonicalize them, and reject anything outside the root (including `..` and symlinks that escape the root).
- **Frontend:**
  - no direct fs plugin access;
  - opening an attachment is a backend command that validates the path and then calls the opener;
  - strict CSP, no remote scripts.
- **Network:** the only network capability is the updater endpoint.

### 4.9 Onboarding, notices, and privacy

- **Wizard:**
  1. Welcome and notices (checkbox to accept).
  2. Create new folder or open an existing one. Warn, without blocking, when the path is inside a known sync folder (OneDrive, Dropbox, Google Drive, iCloud): "seus dados sairão deste computador".
  3. First person: name, with the id slugified from it and editable (`^[a-z0-9-]+$`).
  4. Language (pt-BR only), country (BR), profile (lay/health-professional).
  5. git checkbox: checked and enabled when git is detected, otherwise disabled with a hint.
  6. Summary, then install, then the first-steps screen.
- **First steps:**
  - "Abrir pasta" button;
  - a pt-BR guide for getting an agent with file access (Claude Desktop → Code tab → open this folder; other agents read `AGENTS.md`);
  - copy-prompt buttons (from `prompts.toml`, filled in with person name and id): start the interview (recommended first), import reports from the inbox, write an analysis;
  - order guidance: interview first, then ingestion, then analysis.
- **Notices (pt-BR, accepted at install, always available under "Sobre"):**
  1. The app organizes your records. It does not diagnose and does not replace medical evaluation. AI analyses may contain errors.
  2. Everything stays in this folder on this computer. The app has no telemetry.
  3. Documents your AI agent reads are sent to the AI provider you chose, under that provider's terms.
  4. The app checks GitHub for updates (on by default; can be disabled in settings). No health data is sent.
  5. The app does not encrypt your data. Use disk encryption (BitLocker/LUKS) and make backups under Settings. (Amended by [`2026-12-13-roadmap-phase1-design.md`](2026-12-13-roadmap-phase1-design.md) §4.3; until that ships: no backup by the app.)
- **Regulatory items for legal review** (no conclusions are claimed here):
  - **LGPD art. 11:** health data is sensitive data. Assess whether the developer has any controller or operator role when no data ever reaches the developer, and what the terms of use and privacy notice must say.
  - **ANVISA RDC 657/2022** (software as a medical device): assess whether the app, or the installed rules that direct an AI to produce analyses and suggestions, could fall within its scope, and how product wording affects that.
  - The license and terms under which the app and the method are distributed.

### 4.10 Distribution and updates

- **Targets:** Windows x86_64 (NSIS, per-user; WebView2 bootstrap) and Linux x86_64 (AppImage and `.deb`). Linux artifacts are built and tested in GitHub Actions (`ubuntu-latest`); no WSL is used. The user tests the Linux artifacts manually on Omarchy. Omarchy (Hyprland/Wayland) is in the test matrix; a known WebKitGTK Wayland/NVIDIA rendering issue is documented with the `WEBKIT_DISABLE_DMABUF_RENDERER=1` workaround.
- **Unsigned:** no Authenticode signing; the README and guide explain the SmartScreen prompt.
- **Updater:**
  - the Tauri v2 updater plugin with a static manifest at `https://github.com/<owner>/<repo>/releases/latest/download/latest.json`;
  - artifacts signed with a Tauri updater key pair. The private key is kept by the user, offline and backed up; losing it breaks updates for existing installs;
  - on by default: checks at every startup (the original limit of once per 24 h was removed by the user on 2026-12-26); asks before downloading and installing;
  - AppImage installs update in place; `.deb` installs show "nova versão disponível" with a link instead.
  - The release pipeline (`tauri-action` in GitHub Actions producing installers, `.sig` files, and `latest.json`) is a separate phase, the last one. The repository is already public; the phase still needs the user's updater key pair and an explicit request to create a release. Until a release exists, the updater check fails quietly (logged locally, no UI error).

## 5. Alternatives considered

- **Single-person folder:** rejected. Multi-person matches the prototype and the validator, and serves families.
- **Validator on PATH, or app-only validation:** rejected. PATH is unreliable for agents on Windows, and app-only validation removes the agent's validate-and-fix loop.
- **Upgrade without a base copy, or separate app/user rule files:** rejected. Without a base, the app cannot tell a user edit from a method change. Separate files rely on the agent respecting the split.
- **Problems and actions as tables inside `00-clinical-summary.md`:** rejected as fragile to parse and hard to validate.
- **App edits action status:** rejected. A second writer would compete with the agent on the same CSV.
- **React, or vanilla TS with uPlot:** viable. Svelte 5 is smaller for an app of this size, and ECharts provides reference bands and markers.
- **Updater off by default, or manual updates:** rejected by the user in favor of on-by-default with disclosure.
- **Lenient `csv` crate:** rejected for parity. Go rejects inputs the crate accepts by default.

## 6. Failure and edge cases

- **Folder chosen for install is not empty:** offer "adopt" if it is prototype-format, otherwise refuse and ask for an empty or new folder.
- **Folder deleted, moved, or on an unplugged drive while open:** watcher error, then a banner and a return to the folder picker. Recent entries that no longer exist are greyed out.
- **Newer `schema_version`:** read-only mode (R10).
- **Missing `.health/` in a folder that has been opened before** (for example, the user deleted it): treat it as adoption.
- **Missing validator binary for this OS:** copied on open (a managed file, auto action).
- **Agent writes invalid data:** the dashboard shows what parsed. Violations are listed and never hidden. Rows with the wrong field count are excluded from charts.
- **Mixed units, comparator values, qualitative values:** §4.7 rules.
- **Huge folder or many attachments:** attachments are never read by the dashboard, only stat-ed and opened. Data files are expected in the hundreds; a full person reload stays under 200 ms on the fixture scale (measured in the test plan).
- **Concurrent upgrade and agent edits:** the plan is recomputed right before Apply. If any planned file's hash changed since the preview, Apply aborts and asks the user to review again.
- **Interrupted upgrade:** backups exist, and `method.toml` is written last. On next open, the plan recomputes from the actual state.
- **git missing at upgrade time although `git = true`:** files are written and a warning tells the user to commit via the agent.
- **Inbox copy of a very large file or a duplicate name:** stream copy; ` (2)` suffix; any error is shown per file.
- **Same folder opened by two app instances:** single-instance plugin focuses the existing window.

## 7. Cross-cutting concerns

- **Privacy:** no network except the updater; no logs containing clinical content (local logs record only app events and paths relative to the root); no crash reporter. The sync-folder warning is in the wizard.
- **Security:** §4.8 path confinement, CSP, sanitized Markdown, minimal Tauri capabilities, updater signature verification.
- **Compatibility:** the prototype folder is adoptable without modification of existing data. Schema v1 is a strict superset of the prototype format; the Go validator still passes on it, since it ignores the new files and `analyses/`.
- **Performance:** full reparse per person, debounced; no cache to invalidate.
- **Portability:** paths are handled with `std::path`; managed text files use LF line endings; the Windows and Linux validator binaries can coexist in `.health/bin/`.
- **Observability:** a local log file in the OS app-data directory (rotating, no clinical content), shown via "Sobre → abrir log".

## 8. Validation strategy

| Requirement | Validation |
|-------------|------------|
| R1, R3, R4, R5 | `hr-core` unit tests for `generate()` (golden files per profile/git combination); an integration test that installs into a temp dir and runs `validate()` with zero violations; a manual wizard run on Windows and Linux. |
| R2 | Integration test that adopts a copy of `prototype/` (method files plus fixture `people/`) and asserts the byte-identity of pre-existing data files; manual adoption of the user's real folder by the user (the developer agent never opens it). |
| R6 | Parity harness with zero diffs on Windows and Linux; ported Go tests green. |
| R7 | Test that `load()` + `validate()` on the fixture equal the CLI output; manual comparison in the app. |
| R8 | One positive and one negative test per new rule (`problems.csv`, `actions.csv`, `analysis` events). |
| R9, R10 | Unit tests for every row of the §4.6 table and for the reference CSV merge; a test for the hash-changed-since-preview abort; manual upgrade between two local builds with deliberate user edits. |
| R11, R12, R13 | Fixture person extended with problems, actions, analyses, mixed units, comparators, and flags; manual checklist in the app; a watcher test that edits a CSV and observes a reload event within 2 s; an inbox-copy test that asserts the source is unchanged and the collision suffix is applied. |
| R14, R15 | Manual checklist (copy buttons fill in person data; notices block until accepted; footer and AI banner always present). |
| R16 | Traffic capture (Wireshark/`ss`) with the update check off shows no connections; with it on, only GitHub hosts (github.com and its release-asset download host). |
| R17 | Integration test with git present (init, initial commit, upgrade commit limited to changed paths) and with git absent (no-git rules block). |
| R18 | Install and launch on Windows 11 and Omarchy (manual); CI build plus `xvfb-run` smoke launch on Ubuntu. |
| R19 | After the release phase: publish two versions and observe update detection, signature verification, and install (Windows NSIS, Linux AppImage). |

## 9. Rollout

Phased implementation, with a user validation gate after each phase (see the plan): validator port and parity → schema v1 and method generation → app shell with wizard, adoption, and onboarding → dashboard → upgrade flow → packaging → updater and release pipeline (needs the user's updater key). A CI workflow (Windows + Linux) is added in the first phase. The user is the first real user, adopting their own folder after the dashboard phase.

## 10. Decisions and assumptions

### Resolved decisions (user, 2026-12-12)

1. Multi-person layout `people/<id>/`; the wizard creates one person.
2. pt-BR only in v1; locale-ready structure; `language` and `country` stored in config.
3. Validator binary copied into the folder (`.health/bin/`); called by relative path.
4. git optional; checked by default when git is installed.
5. Upgrade by three-way merge with preview, backups, and per-file choices; reference CSVs merged by id.
6. New structured files `problems.csv` and `actions.csv`; analyses in `analyses/` with frontmatter.
7. Onboarding: guide (Claude Desktop Code tab as primary) plus copy-prompt buttons and "Abrir pasta"; the app never launches an agent.
8. Platforms: Windows and Linux (Ubuntu, Omarchy) in v1.
9. No code signing.
10. Auto-update through the Tauri updater on GitHub Releases, on by default, can be disabled.
11. Linux packages: AppImage (auto-updating) plus `.deb`.
12. Install-time profile: `lay` (default) or `health-professional`.
13. The app writes to the data folder only to copy files into `inbox/` (besides install, adopt, upgrade, add-person scaffolding).
14. The app can adopt an existing prototype-format folder.
15. Frontend: Svelte 5 + TypeScript + ECharts.
16. Pre-existing: Tauri; Markdown + CSV, no database; validator in Rust with Go as reference until parity; no built-in AI.
17. The repository is public on GitHub as `Thiagojm/tjm-health-app`; commits use the GitHub noreply e-mail.
18. License: MIT.
19. No WSL. Linux builds and tests run in GitHub Actions; the user tests Linux artifacts on Omarchy.

### Implementer-chosen details (open to objection at spec review)

- Crate `hr-core`, binary `hr-validate`, metadata folder `.health/`, method assets embedded with `include_dir`.
- `AGENTS.md` in English; `CLAUDE.md` imports it with `@AGENTS.md`.
- The data-format reference is installed at `.health/docs/format.md`.
- Windows installer NSIS, per-user.
- The update check runs at every startup (changed 2026-12-26; originally at most once per 24 h).
- Person display names live in `.health/config.toml`.
- "Adicionar pessoa" is an app scaffolding action.

### Decisions deferred to the user (non-blocking for the first phases)

- Product name and icon: decided 2026-12-14. The product is **Anamnesis** (`productName`; the repository, cargo package, binary, and app identifier keep `tjm-health-app` / `io.github.thiagojm.tjmhealth`), and the icon is a white folder with a heartbeat line on a teal tile (source `app/src-tauri/icons/app-icon.svg`).
- Updater key custody (the user generates and keeps the private key).
- Legal review of the §4.9 items before any public distribution.
- Retiring the Go validator after parity.
