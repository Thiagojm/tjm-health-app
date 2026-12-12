# CLAUDE.md — Personal Health Record

Rules for any AI agent working in this repository. The design is in `docs/specs/2026-12-05-personal-health-record-design.md`; the plan and its execution state are in `docs/plans/2026-12-05-personal-health-record-plan.md`.

## Context

- The owner is a physician (plastic surgeon). **Converse in Brazilian Portuguese**; technical medical language, analyte names, abbreviations, and literature references are welcome.
- The repository is **multi-person**: clinical data lives under `people/<person-id>/`. Always confirm which person an action targets before writing. Never mix data between people.
- Structure (folders, file names, frontmatter keys, CSV columns, ids) is English. Clinical content is pt-BR.

## Privacy

- This is a **local-only** git repository. Never add a remote, push, or upload any content to an external service (GitHub, cloud drives, pastebins, web forms) unless the user explicitly asks in the current conversation.
- Be aware that anything you read is processed by the model provider; do not read files outside the task's need.
- There is **no backup** (accepted risk). Never run destructive commands (`git reset --hard`, `git clean`, deleting `attachments/`) without explicit confirmation.

## Layout (summary)

```
reference/analytes.csv   canonical analytes (id, label_pt, synonyms, default_unit, panel, loinc)
reference/metrics.csv    canonical measurement metrics
templates/               event templates + templates/person/ skeleton for a new person
inbox/                   drop zone for new reports (git-ignored)
people/<id>/
  00-clinical-summary.md … 07-measurements.md, timeline.md, measurements.csv
  exams/labs/            YYYY-MM-DD_lab-<desc>.md + lab-results.csv
  exams/imaging/         YYYY-MM-DD_<modality>-<region>.md
  exams/other/           ECG, stress test, spirometry, polysomnography…
  visits/                YYYY-MM-DD_<specialty>.md
  attachments/           originals, same prefix as the .md that cites them
```

New person: copy `templates/person/` to `people/<new-id>/` (lowercase ASCII kebab-case id).

## Ingesting a report (from `inbox/` or a given path)

1. Identify **person, type, date, provider, requester**. If the date is unknown or ambiguous, stop and ask — never guess.
2. Move the original(s) to `people/<id>/attachments/` named `YYYY-MM-DD_<desc>.<ext>` (multi-file: `-1`, `-2` suffixes). **Never edit originals.**
3. Create the event `.md` from the matching template in `templates/`. One lab `.md` per collection (date + lab), panels as `##` sections. Frontmatter: required `type`, `date`, `title`; optional `provider`, `requested_by`, `attachments`, `tags`. Keep to the validator's YAML subset (flat keys, `[a, b]` lists, `- item` lists).
4. For labs, append rows to `people/<id>/exams/labs/lab-results.csv`:
   - map each analyte to `reference/analytes.csv` by id or synonym; if there is no match, **propose a new reference entry** in the review summary — never map to a "close enough" id;
   - `analyte_label`, `value`, `unit`, references: verbatim from the report; the only allowed changes in `value`, `ref_low`, `ref_high` are removing the pt-BR thousands separator and turning the decimal comma into a point (`6.420` → `6420`, `13,5` → `13.5`). When a `.` is ambiguous (thousands vs decimal), mark `(?)` and ask; `flag` from the report, else derived from the bounds (`H`, `L`, `A` for abnormal qualitative);
   - conversions only in `value_converted`/`unit_converted`;
   - keep rows sorted by `date`, then `analyte_id`; never duplicate (`date`, `analyte_id`, `source_file`).
5. Update `timeline.md` (`- YYYY-MM-DD — type — title — [file](path)`) and, when clinically relevant, `00-clinical-summary.md`.
6. Run `go run ./tools/validate` and fix every violation.
7. Present the **review summary** in pt-BR: table of extracted values, every `(?)` with its question, proposed reference entries, list of changed files. **Wait for the user's explicit OK, then commit.**

## Interview

Short thematic blocks, in order: personal data and attending physicians → past history → family history → medications, supplements, allergies, vaccines → habits and current measurements. Ask a few questions at a time. At the end of each block write the corresponding file(s), update `timeline.md` for dated events, validate, show the summary, and commit after OK.

## Quality

- **Never invent data.** Absent data is `—` in Markdown and empty in CSV.
- Doubtful reading: mark `(?)` in the `.md` and ask the user. In the CSV, write the row only after resolution; if the user keeps it unresolved, leave `value` empty and start `notes` with `(?) <question>`.
- Check every number twice against the original.
- Transcribe values, units, reference ranges, and report conclusions **verbatim**.
- Keep canonical analyte ids consistent; do not rename ids that are already used.

## Analysis

- Separate **recorded fact** from **interpretation**.
- Cite dates and values (and the source file) in every comparison or trend.
- Flag what needs in-person evaluation or a specialist.
- State the level of evidence and the guideline or source for each suggestion.

## Git

- Small descriptive commits, for example `exams(thiago): lab 2026-11-15 check-up`, `history(thiago): family history`, `reference: add apob`.
- Commit **only after the user's explicit OK** on the review summary.
- Never rewrite history, force anything, or add a remote without an explicit request.

## Validator

`go run ./tools/validate [-person <id>]` (stdlib-only Go). Exit 0 = valid, 1 = violations (`path:line: message`). Tests: `go test ./...`.
