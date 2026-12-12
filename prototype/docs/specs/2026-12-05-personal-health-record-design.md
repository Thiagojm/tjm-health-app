# Personal Health Record (Markdown + CSV, local git) — Design

- **Status:** Draft — awaiting user approval
- **Date:** 2026-12-05
- **Source:** `HANDOFF-prontuario-pessoal.md` (sections 1–9) plus decisions taken in the 2026-12-05 brainstorming session.

## 1. Context and problem

The user (physician, pt-BR speaker, comfortable with Go/SQLite/git) wants a personal health record kept as Markdown files plus CSV tables, versioned with git, maintained with the help of a local AI agent (Claude Code) that:

- interviews the user to build the clinical history;
- extracts data from exam reports (PDF/images) without inventing values;
- produces analyses (trends, overdue screenings, interactions) from the consolidated history.

Data must be structured and machine-parseable from day one so a later visualization script or Go + SQLite app can consume it.

Current state: `D:\Projetos\tjm-health` contains only the handoff document. It is not a git repository. Installed tooling confirmed: git 2.55, Go 1.27, Python 3.15.

## 2. Goals and non-goals

### Goals
1. A local-only git repository at `D:\Projetos\tjm-health` with a multi-person folder layout.
2. Fixed file conventions, templates, and data schemas (event frontmatter, lab CSV, measurements CSV, canonical analyte and metric references).
3. A `CLAUDE.md` that encodes the agent's ingestion, quality, analysis, and git rules.
4. A stdlib-only Go validator that checks the structured data.
5. A defined workflow for later operational phases (interview, exam import, consolidation).

### Non-goals (now)
- Any remote: no GitHub, no `git push`, no cloud sync.
- Encryption (git-crypt, age) and backup automation (explicitly deferred by the user; accepted risk, see §7).
- Visualization, dashboards, apps, MCP server, lab or wearable integrations.
- Image compression or resizing of originals (originals are never edited).
- Git LFS.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance criterion |
|---|-------------|----------------------|
| R1 | Local-only repository | `git remote -v` prints nothing; `CLAUDE.md` forbids adding a remote or pushing without an explicit user request. |
| R2 | Multi-person layout | All clinical data lives under `people/<person-id>/`; shared assets (`reference/`, `templates/`, `tools/`) live at the root. Adding a person means copying `templates/person/` to `people/<new-id>/`. |
| R3 | English names | Folders, file names, frontmatter keys, CSV headers, and IDs are English, lowercase, ASCII, kebab-case (files/folders) or snake_case (keys/columns). Clinical content stays in pt-BR. |
| R4 | Event frontmatter | Every file in `exams/**` and `visits/` starts with YAML frontmatter containing the required keys `type`, `date`, `title`; the validator rejects missing keys. |
| R5 | One lab file per collection | One `.md` per collection date + lab, with panel subsections inside. |
| R6 | Lab CSV per person | `people/<id>/exams/labs/lab-results.csv` follows the schema in §4.5; the validator enforces it. |
| R7 | Canonical analytes | Every `analyte_id` in a lab CSV exists in `reference/analytes.csv`. LOINC is optional and only filled when certain. |
| R8 | Measurements CSV | `people/<id>/measurements.csv` (long format) follows §4.6; every `metric` exists in `reference/metrics.csv`. |
| R9 | Fidelity | Values and units are transcribed exactly as in the report. Missing data is `—` in Markdown and empty in CSV. Uncertain readings are marked `(?)` and raised to the user before commit. |
| R10 | Originals preserved | Originals are moved (not edited) into `people/<id>/attachments/` with the same prefix as the `.md` that cites them. |
| R11 | Review before commit | The agent shows a summary (extracted values, open `(?)` items, changed files) and commits only after explicit user OK. |
| R12 | Validator | `go run ./tools/validate` exits 0 on a valid tree and non-zero with a file:line message for each violation listed in §4.8. |

## 4. Chosen approach

### 4.1 Repository layout

```
tjm-health/
├── CLAUDE.md                     # agent rules (§4.9)
├── README.md                     # overview, conventions, how to add a person/exam, validator usage
├── .gitignore
├── .gitattributes
├── go.mod                        # module for tools/ only, stdlib only
├── docs/
│   ├── specs/                    # design docs (this file)
│   └── plans/                    # implementation plans
├── inbox/                        # drop zone for new reports; git-ignored; agent empties it on import
├── reference/
│   ├── analytes.csv              # canonical analyte list (§4.7)
│   └── metrics.csv               # canonical measurement metrics (§4.7)
├── templates/
│   ├── lab.md
│   ├── imaging.md
│   ├── other-exam.md
│   ├── visit.md
│   └── person/                   # full skeleton copied to people/<id>/ for a new person
├── tools/
│   └── validate/main.go
└── people/
    └── thiago/
        ├── 00-clinical-summary.md      # 1 page: active problems, meds, allergies, pending items, key results
        ├── 01-personal-data.md         # birth date, blood type, height, attending physicians, emergency contact
        ├── 02-past-history.md          # diseases, surgeries, hospitalizations, trauma, procedures
        ├── 03-family-history.md        # per relative: condition, age at diagnosis, death/cause/age
        ├── 04-medications.md           # current (dose, regimen, indication, start), previous (stop reason), supplements
        ├── 05-allergies-vaccines.md    # allergies/adverse reactions; vaccination record
        ├── 06-habits.md                # sleep, exercise, diet, alcohol, tobacco, other substances
        ├── 07-measurements.md          # current snapshot + link to measurements.csv
        ├── measurements.csv
        ├── timeline.md                 # every health event, chronological, linking to its source file
        ├── exams/
        │   ├── labs/
        │   │   ├── YYYY-MM-DD_lab-<desc>.md
        │   │   └── lab-results.csv
        │   ├── imaging/                # YYYY-MM-DD_<modality>-<region>.md
        │   └── other/                  # ECG, stress test, spirometry, polysomnography…
        ├── visits/                     # YYYY-MM-DD_<specialty>.md
        └── attachments/                # originals: YYYY-MM-DD_<desc>.<ext>; -1/-2 suffix for multi-file originals
```

The person ID is a lowercase ASCII slug (`thiago`). All paths inside a person's files are relative to that person's folder, so a person folder is self-contained.

### 4.2 Naming conventions

- Dates: `YYYY-MM-DD` everywhere.
- Event files: `YYYY-MM-DD_<kebab-desc>.md`; `<kebab-desc>` is ASCII and may be Portuguese words without accents (for example `lab-check-up`, `us-abdomen`, `cardiologia`). The *structural* vocabulary (folders, keys, type values) is English; descriptive slugs may stay in Portuguese.
- Same date + same description collision: append `-2`, `-3`.
- Attachments share the exact prefix of the `.md` that cites them (`2026-11-15_lab-check-up.pdf`; multi-page images `2026-11-15_lab-check-up-1.jpg`, `-2.jpg`).

### 4.3 Event frontmatter

```yaml
---
type: lab            # required: lab | imaging | other-exam | visit
date: 2026-11-15     # required: collection/exam/visit date, YYYY-MM-DD
title: Check-up anual   # required: short human title (pt-BR allowed)
provider: Laboratório X       # optional: lab / clinic / hospital
requested_by: Dr(a). Y        # optional
attachments:                  # optional list, paths relative to the person folder
  - attachments/2026-11-15_lab-check-up.pdf
tags: [check-up]              # optional
---
```

Rules: `date` must match the file-name prefix; `type` must match the folder (`exams/labs`→`lab`, `exams/imaging`→`imaging`, `exams/other`→`other-exam`, `visits`→`visit`); every listed attachment must exist. Other keys are allowed and ignored by the validator. The validator parses only flat `key: value`, inline lists `[a, b]`, and block lists `- item` — templates must stay within that subset.

### 4.4 Event body templates

- **lab.md:** frontmatter → one `##` section per panel (Hemograma, Lipídios, …), each with table `Analito | Resultado | Unidade | Referência | Flag` (verbatim from the report) → `## Observações do laudo` (verbatim) → `## Pendências (?)` (only while unresolved).
- **imaging.md:** frontmatter → `## Técnica` → `## Achados principais` (summary) → `## Conclusão` (literal transcription, quoted) → `## Medidas relevantes` → `## Comparação com exame anterior` (link to previous file or `—`).
- **other-exam.md:** frontmatter → `## Exame` (method) → `## Resultados` → `## Conclusão` (literal) → `## Comparação`.
- **visit.md:** frontmatter (`title` = specialty + reason) → `## Motivo` → `## Achados / Exame físico` → `## Hipóteses / Diagnósticos` → `## Conduta` (meds started/changed, exams requested) → `## Retorno`.

### 4.5 `lab-results.csv` (per person)

UTF-8, comma-separated, RFC 4180 quoting, LF line endings, header required:

```
date,analyte_id,analyte_label,value,unit,ref_low,ref_high,ref_text,flag,value_converted,unit_converted,lab,source_file,notes
2026-11-15,ldl_c,Colesterol LDL,128,mg/dL,,130,"<130 desejável",,,,Laboratório X,exams/labs/2026-11-15_lab-check-up.md,
```

| Column | Rule |
|--------|------|
| `date` | Required, valid `YYYY-MM-DD`, equals the source file date. |
| `analyte_id` | Required, exists in `reference/analytes.csv`. |
| `analyte_label` | Required, name exactly as printed in the report. |
| `value` | Required. Exact report text: a number (the **only** allowed transformations are: remove the pt-BR thousands separator `.` and normalize the decimal comma `,` to `.` — e.g. `6.420` → `6420`, `13,5` → `13.5`; the same applies to `ref_low`/`ref_high`; approved 2026-12-05), a comparator form like `<0.5`, or qualitative text (`Não reagente`). Must not contain `(?)`. |
| `unit` | Exact report unit; empty for unitless/qualitative. |
| `ref_low`, `ref_high` | Numeric bounds when the report states them; empty otherwise. |
| `ref_text` | Reference text verbatim when not reducible to bounds (or in addition to them). |
| `flag` | `H`, `L`, `A` (abnormal qualitative) or empty. Taken from the report when it flags; otherwise derived from bounds. |
| `value_converted`, `unit_converted` | Optional conversion; both filled or both empty. |
| `lab` | Lab/provider name. |
| `source_file` | Path relative to the person folder; must exist. |
| `notes` | Free text. An unresolved doubt that the user chose to keep is written as `(?) <question>` here. |

Uniqueness key: (`date`, `analyte_id`, `source_file`) — prevents double import of the same report while allowing two labs on the same day. Rows are kept sorted by `date`, then `analyte_id`.

### 4.6 `measurements.csv` (per person)

```
date,metric,value,unit,context,source,notes
2026-11-20,weight,82.4,kg,manhã em jejum,balança doméstica,
2026-11-20,bp_systolic,124,mmHg,sentado repouso,,
```

`date` and `metric` required; `metric` exists in `reference/metrics.csv`; `value` numeric; `source` is free text or a relative path to an event file. Uniqueness key: (`date`, `metric`, `context`).

### 4.7 Reference tables (shared)

`reference/analytes.csv`:
```
id,label_pt,synonyms,default_unit,panel,loinc
ldl_c,Colesterol LDL,LDL|LDL-c|LDL colesterol,mg/dL,lipids,
```
- `id`: snake_case ASCII, unique. `synonyms`: `|`-separated, used by the agent for mapping. `loinc`: optional; filled only when the code is certain — never guessed.
- Seeded in Phase 1 with common check-up analytes (CBC, lipids, glucose/HbA1c, renal, hepatic, thyroid, iron studies, vitamins B12/D, PSA, urinalysis basics, CRP). The list grows during imports; a new entry is proposed to the user in the pre-commit summary.

`reference/metrics.csv`:
```
id,label_pt,default_unit
weight,Peso,kg
```
Seeded with: `weight`, `height`, `bmi`, `waist`, `bp_systolic`, `bp_diastolic`, `heart_rate`, `body_fat_pct`, `lean_mass`, `spo2`.

### 4.8 Validator (`tools/validate`)

Go, standard library only, run as `go run ./tools/validate` from the repo root (optional flag `-person <id>`). Checks:

1. Reference CSVs: exact headers, unique `id`s, ids match `^[a-z0-9_]+$`.
2. For each `people/<id>/`:
   - `lab-results.csv` and `measurements.csv` (if present): exact header, column count per row, valid dates, ids exist in reference, uniqueness keys, `flag` domain, converted pair consistency, `value` without `(?)`, `source_file` exists, row date equals source file date.
   - Event files under `exams/**` and `visits/`: file name matches `^\d{4}-\d{2}-\d{2}_[a-z0-9-]+\.md$`; frontmatter present with `type`, `date`, `title`; `date` equals the file prefix; `type` matches the folder; listed attachments exist.
3. Output: one line per violation `path:line: message`; summary count; exit code 1 if any violation, 0 otherwise.

Templates under `templates/` are excluded from event checks. The validator never modifies files.

### 4.9 `CLAUDE.md` content (final text to be created in Phase 1)

The file will contain, in English (conversation with the user stays in pt-BR):

- **Context:** physician user, converse in pt-BR, technical medical language allowed. Multi-person repo; always confirm which `people/<id>/` an action targets.
- **Privacy:** local-only repository. Never add a remote, push, or upload content to any external service unless the user explicitly asks in the current conversation. Note that content read by the agent is processed by the model provider.
- **Ingesting a report (from `inbox/` or a given path):**
  1. Identify person, type, date, provider, requester.
  2. Move the original(s) to `people/<id>/attachments/` with the standard prefix; never edit originals.
  3. Create the `.md` from the matching template.
  4. For labs: map each analyte to `reference/analytes.csv` via id/synonyms; propose new reference entries instead of guessing; append CSV rows without violating the uniqueness key.
  5. Update `timeline.md` and, when clinically relevant, `00-clinical-summary.md`.
  6. Run `go run ./tools/validate`.
  7. Present the review summary: extracted values (table), every `(?)` with its question, new reference entries, files changed. Wait for explicit OK, then commit.
- **Interview:** short thematic blocks (personal data → past history → family history → meds/allergies/vaccines → habits/measurements); write the block's file at the end of each block and review before commit.
- **Quality:** never invent; `—` for absent data; `(?)` plus a question for doubtful readings; check every number twice against the original; transcribe values and units verbatim; conversions only in the conversion columns.
- **Analysis:** separate recorded fact from interpretation; cite dates and values; flag what needs in-person or specialist evaluation; state the level of evidence of suggestions.
- **Git:** small descriptive commits (`exams(thiago): lab 2026-11-15 check-up`, `history(thiago): family history`); commit only after user OK; never rewrite history without request.

### 4.10 Git configuration files

- `.gitignore`: `inbox/`, OS/editor junk (`Thumbs.db`, `desktop.ini`, `.DS_Store`, `.vscode/`), `*.tmp`.
- `.gitattributes`: `* text=auto eol=lf`; `*.pdf *.jpg *.jpeg *.png *.heic *.tif *.tiff *.dcm binary`.

## 5. Alternatives considered

- **GitHub private repo, plain or git-crypt:** rejected for now by the user; local-only removes third-party storage. Revisit together with backup.
- **Single root layout (single person):** rejected; user wants multi-person from the start.
- **Global lab CSV with `person` column:** rejected; per-person CSVs keep each person self-contained and avoid cross-person mistakes.
- **Portuguese structural names:** rejected; user chose English for alignment with future code.
- **Rich per-type frontmatter:** rejected as premature; optional keys allowed, so it can grow without breaking.
- **Measurements as a Markdown table:** rejected; CSV is directly chartable.
- **One file per panel:** rejected; one file per collection mirrors the original report.
- **Python validator:** viable, but Go matches the planned app stack and runs stdlib-only without extra packages.

## 6. Failure and edge cases

- **Illegible or ambiguous value:** mark `(?)` in the `.md`, ask the user; the CSV row is written only after resolution, or with `value` empty and `notes` = `(?) …` if the user chooses to keep it unresolved.
- **Analyte not in reference:** agent proposes a new `analytes.csv` entry in the review summary; never maps to a "close enough" id silently.
- **Same analyte, different units across labs:** keep each row verbatim; optional conversion columns allow comparable series.
- **Report spanning several dates (e.g., serial cultures):** one `.md` per collection date, all citing the same attachment.
- **Exam with unknown date:** stop and ask; no file is created with a guessed date.
- **Multi-file original (photos of pages):** numbered suffixes `-1`, `-2` in `attachments/`.
- **Duplicate import:** blocked by the uniqueness key; validator reports it.
- **Wrong person:** agent confirms the person before writing; files are isolated per folder.

## 7. Cross-cutting concerns

- **Privacy:** no remote and no encryption. Data rests in plain text on the local disk; Windows account security and disk encryption (BitLocker) are the effective protection. Content the agent reads is sent to the model provider during sessions.
- **Data loss (accepted risk):** no backup by user decision. Disk failure loses everything. Recommendation recorded: revisit backup after the first exam import batch (Phase 3).
- **Future compatibility:** stable English keys, ISO dates, long-format CSVs, and canonical ids map directly to SQLite tables (`lab_results`, `measurements`, `analytes`, `metrics`, `events`).
- **Repository size:** binaries in plain git are acceptable locally; no LFS.

## 8. Validation strategy

| Requirement | Validation |
|-------------|------------|
| R1 | `git remote -v` empty after Phase 1. |
| R2, R3 | Tree inspection against §4.1; validator file-name regex. |
| R4, R5, R10 | Validator frontmatter/attachment checks on a fictitious lab and imaging exam. |
| R6, R7, R8 | Validator passes on the fictitious data; deliberately broken fixtures (bad date, unknown analyte, duplicate row, missing source) each produce one expected error. |
| R9, R11 | Phase 1 dry run: agent ingests a fictitious report from `inbox/`, shows the review summary with at least one `(?)`, and waits for OK before committing. |
| R12 | Exit codes 0/1 observed on valid/broken trees. |

## 9. Decisions and assumptions

### Resolved decisions (handoff §8)
1. **Privacy:** local-only git repo; no GitHub; no encryption.
2. **Binaries:** plain git; no LFS; originals not resized.
3. **Where the AI reads:** local Claude Code agent only.
4. **Frontmatter:** yes; required `type`, `date`, `title`; optional `provider`, `requested_by`, `attachments`, `tags`.
5. **CSV schema:** §4.5; LOINC in the reference table only (optional); separate long-format `measurements.csv`.
6. **Canonical analytes:** `reference/analytes.csv` with synonyms and optional LOINC.
7. **Granularity:** one `.md` per collection, panels as sections.
8. **Scope:** multi-person, `people/<id>/`, one lab CSV per person.
9. **Naming language:** English for structure (folders, files, keys, columns, ids); content in pt-BR.
10. **Review flow:** summary + explicit OK before every commit.
11. **Backup:** none for now (accepted risk).

### Implementer-chosen details (open to user objection at spec review)
- Repo root is `D:\Projetos\tjm-health`; the handoff file stays there (moved to `docs/` in Phase 1).
- `inbox/` git-ignored drop zone.
- Validator in Go, stdlib only.
- Lab uniqueness key (`date`, `analyte_id`, `source_file`).
- Numeric normalization in CSV `value`, `ref_low`, `ref_high` is limited to removing the pt-BR thousands separator and converting the decimal comma to a point (user-approved 2026-12-05); the `.md` keeps the report's original formatting.
- Event-file description slugs may use accent-free Portuguese words.
