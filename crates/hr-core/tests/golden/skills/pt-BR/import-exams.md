---
name: import-exams
description: "Import exam reports (lab, imaging, other) from inbox/ or a given path into the health record. Use when the user has new reports to record. Example requests: \"importe meus exames\"."
---

# Import exams

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Files in `inbox/` may have been copied there by the app; the user's original stays where it was.

1. Identify **person, type, date, provider, requester**. If the date is unknown or ambiguous, stop and ask — never guess.
2. Move the original(s) to `people/<id>/attachments/` named `YYYY-MM-DD_<desc>.<ext>` (multi-file: `-1`, `-2` suffixes). **Never edit originals.**
3. Create the event `.md` from the matching template in `templates/`. One lab `.md` per collection (date + lab), panels as `##` sections. For imaging, name the file `YYYY-MM-DD_<modality>-<region>.md` (for example `2026-03-10_us-abdomen.md`) and reuse the `<modality>-<region>` of earlier reports of the same exam, so they can be compared. Frontmatter: required `type`, `date`, `title`; optional `provider`, `requested_by`, `attachments`, `tags`. Keep to the validator's YAML subset (flat keys, `[a, b]` lists, `- item` lists).
4. For labs, append rows to `people/<id>/exams/labs/lab-results.csv`:
   - map each analyte to `reference/analytes.csv` by id or synonym; if there is no match, **propose a new reference entry** in the review summary — never map to a "close enough" id;
   - `analyte_label`, `value`, `unit`, references: verbatim from the report, except for the number normalization in **Number format** below; `flag` from the report, else derived from the bounds (`H`, `L`, `A` for abnormal qualitative);
   - conversions only in `value_converted`/`unit_converted`;
   - keep rows sorted by `date`, then `analyte_id`; never duplicate (`date`, `analyte_id`, `source_file`).
5. Update `timeline.md` (`- YYYY-MM-DD — type — title — [file](path)`), `problems.csv` and `actions.csv` when the report adds or changes a problem or a pending item (an action changes `status` only after the user confirms), and, when clinically relevant, `00-clinical-summary.md`. If the report has a critical value or a finding that needs prompt care, follow **Urgent findings** before continuing.
6. Run the validator (see **Validator**) and fix every violation.
7. Present the **review summary** in Brazilian Portuguese (pt-BR): table of extracted values, every `(?)` with its question, proposed reference entries, list of changed files. Then follow **Saving changes**.
