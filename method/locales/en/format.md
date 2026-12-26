# Data format (schema v4)

Full reference of this folder's format, for AI agents and for people. Structure (folders, keys, columns, ids) and content are in English.

## General conventions

- Dates `YYYY-MM-DD`.
- Event files: `YYYY-MM-DD_<kebab-description>.md`, description in lowercase ASCII with hyphens (for example `lab-check-up`, `us-abdomen`, `cardiology`). Same date and description: suffixes `-2`, `-3`.
- Attachments share the prefix of the `.md` that cites them (`2026-11-15_lab-check-up.pdf`; several pages: `-1.jpg`, `-2.jpg`).
- CSV: UTF-8, comma-separated, RFC 4180 quoting, LF line endings, required and exact header.
- Missing data: `—` in Markdown, empty in CSV. Uncertain reading: `(?)`.
- Person id (folder in `people/`): lowercase ASCII with hyphens.

## Events

Folders per person and the required `type`:

| Folder | `type` |
|-------|--------|
| `exams/labs/` | `lab` |
| `exams/imaging/` | `imaging` |
| `exams/other/` | `other-exam` |
| `visits/` | `visit` |
| `analyses/` | `analysis` |
| `questions/` | `question` |

Frontmatter:

```yaml
---
type: lab                 # required, matches the folder
date: 2026-11-15          # required, matches the file name prefix
title: Annual check-up    # required
provider: Laboratory X    # optional
requested_by: Dr. Y       # optional
attachments:              # optional; paths relative to the person's folder, must exist
  - attachments/2026-11-15_lab-check-up.pdf
tags: [check-up]          # optional
---
```

Only `key: value` pairs, `[a, b]` lists, and `- item` lists are accepted. Analyses also accept `scope` (list of the areas covered), `generated_by` (agent/model), and `kind` (`prevention` or `specific`, in recommendations). Questions also accept `generated_by`.

## `exams/labs/lab-results.csv`

```
date,analyte_id,analyte_label,value,unit,ref_low,ref_high,ref_text,flag,value_converted,unit_converted,lab,source_file,notes
```

| Column | Rule |
|--------|-------|
| `date` | Required, valid date, equal to the date of `source_file`. |
| `analyte_id` | Required, exists in `reference/analytes.csv`. |
| `analyte_label` | Required, name exactly as in the report. |
| `value` | Required: number, comparator form (`<0.5`), or qualitative text (`Non-reactive`), always as in the report, except for the number normalization described in `AGENTS.md`. Must not contain `(?)`; empty only when `notes` starts with `(?)`. |
| `unit` | Unit from the report; empty for unitless values. |
| `ref_low`, `ref_high` | Numbers, when the report gives them. |
| `ref_text` | Reference text when it does not fit in limits. |
| `flag` | `H`, `L`, `A` (abnormal qualitative), or empty. |
| `value_converted`, `unit_converted` | Optional conversion; both filled or both empty. |
| `lab` | Laboratory. |
| `source_file` | Required; path relative to the person's folder; must exist. |
| `notes` | Free text. |

Unique key: (`date`, `analyte_id`, `source_file`). Rows sorted by `date`, then `analyte_id`.

## `measurements.csv`

```
date,metric,value,unit,context,source,notes
```

Valid `date`; `metric` exists in `reference/metrics.csv`; numeric `value`. Unique key: (`date`, `metric`, `context`).

## `problems.csv`

```
id,title,kind,status,since,resolved,source,notes
```

| Column | Rule |
|--------|-------|
| `id` | Required, `^[a-z0-9-]+$`, unique in the file. |
| `title` | Required. |
| `kind` | `problem` or `finding`. |
| `status` | `active`, `monitoring`, or `resolved`. |
| `since`, `resolved` | Empty, `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`. `resolved` is required when `status` = `resolved` and empty otherwise. |
| `source` | Empty or a path relative to the person's folder, which must exist. |
| `notes` | Free text. |

## `actions.csv`

```
id,created,action,category,priority,due,status,origin,source,problem_id,notes
```

| Column | Rule |
|--------|-------|
| `id` | Required, `^[a-z0-9-]+$`, unique in the file. |
| `created` | Required, `YYYY-MM-DD`. |
| `action` | Required, in the imperative. |
| `category` | `screening`, `exam`, `visit`, `medication`, `lifestyle`, or `other`. |
| `priority` | `urgent` (only for urgent findings), `high`, `medium`, or `low`. |
| `due` | Empty, `YYYY-MM`, or `YYYY-MM-DD`. |
| `status` | `open`, `done`, or `dismissed`. Changes only with the user's confirmation. |
| `origin` | `ai` (suggested in an analysis or a health question, or an urgent finding of a report), `user`, or `clinician` (ordered at a visit). |
| `source` | Path that must exist. Required when `origin` = `ai`, and then it points to `analyses/`, `exams/`, or `questions/` (`questions/` since schema v3). |
| `problem_id` | Empty or an `id` from `problems.csv`. |
| `notes` | Free text (level of evidence or guideline, in AI suggestions; see below). |

Notes of actions with `origin` = `ai`, except urgent findings: one line, fields separated by ` | `, with these exact labels, which the app reads: `Subject: … | Why: … | How: … | Data: … | Source: …`. `Subject`, `Why`, and `Source` are required; `How` and `Data` are omitted when empty. No field contains ` | `. The validator does not check this format, and older notes remain valid.

## `analyses/YYYY-MM-DD_<topic>.md`

Sections of the `templates/analysis.md` template: `## Recorded facts` (dates, values, and links to the sources), `## Interpretation`, `## Suggestions` (each one also in `actions.csv`), `## Sources and level of evidence`, and the fixed notice line.

Recommendations are analyses with `kind` in the frontmatter: `kind: prevention` in `YYYY-MM-DD_prevention.md` (screening, vaccines, and check-up) and `kind: specific` in `YYYY-MM-DD_specific.md` (follow-up by specialty). Any other `kind` value is a violation. They follow the `templates/recommendations.md` template: first the reading part (`## Summary`, `## By subject` with one `### <Subject>` per subject, `## No action for now`), then the technical part (`## Technical details`, `## What changed since the last one`, `## Sources and level of evidence`). The app reads `## Summary` and `## By subject`: do not change these headings.

## `questions/YYYY-MM-DD_<topic>.md`

Health questions answered by an AI agent, one file per subject (schema v3). Sections of the `templates/question.md` template: `## Question`, `## Record context used`, `## Answer`, `## Warning signs — when to seek care`, `## Next steps` (ids created in `actions.csv` or `problems.csv` after approval), `## Sources and level of evidence`, and the fixed notice line. A follow-up on the same subject appends a dated section to the same file.

## `health-summary.md`

Optional summary of the record to carry to a visit or hand over in an emergency, written by an AI agent from `templates/health-summary.md` (schema v4). Frontmatter `type: health-summary`, `title` and `date` (the day of the last update, not in the future) are required. Two parts: `## Emergency` (identification, contacts, allergies, current medications, critical conditions, implanted devices, directives and organ donation) and `## For the visit` (active problems, past and family history, recent exams, vaccines, habits, open items). Every update rewrites the whole file.

`01-personal-data.md` holds the emergency fields the summary uses: blood type, emergency contact, implanted devices, health insurance, advance directives, and organ donation.

## `timeline.md`

One line per event, in chronological order: `- YYYY-MM-DD — type — title — [file](path)`.

## Reference tables

`reference/analytes.csv` (`id,label_pt,synonyms,default_unit,panel,loinc`) and `reference/metrics.csv` (`id,label_pt,default_unit`): `id` in `^[a-z0-9_]+$`, unique; `synonyms` separated by `|`; `loinc` only when the code is certain. `label_pt` is the Portuguese name; when adding an entry, fill it with the English name.

## Validation

`./.health/bin/hr-validate[.exe] [-person <id>]` from the root. Exit 0 = valid; 1 = violations (`file:line: message`); 2 = could not validate.
