---
name: recommendations
description: "Write or update health recommendations: prevention (screening, vaccines, check-up) and specific follow-up of existing problems, by specialty. Use when the user asks what exams, vaccines, or visits they need. Example requests: \"atualize minhas recomendações\"."
---

# Recommendations

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Recommendations are analyses of one of two kinds, set in the frontmatter as `kind`:

- `prevention`: screening, vaccines, and check-up for someone without symptoms, by age and sex, adjusted for risk factors in the record (family history, smoking, occupation, pregnancy…). Earlier or more frequent screening because of a risk factor belongs here. File `people/<id>/analyses/YYYY-MM-DD_prevention.md`.
- `specific`: follow-up of what the person already has: problems and findings in `problems.csv`, sequelae of past history, abnormal or borderline exams, and the monitoring the current medications require, by specialty. File `people/<id>/analyses/YYYY-MM-DD_specific.md`.

Each item belongs to one kind only. Before writing, read the latest analysis of the other kind and do not repeat its items; refer to them if needed.

When the user does not say which kind, do both: first `prevention`, then `specific`, as two analyses, each with its own review summary.

1. Write the analysis from `templates/analysis.md`, adding `kind: prevention` or `kind: specific` to its frontmatter, and follow `.agents/skills/analyze/SKILL.md` and **Evidence**.
2. **Specialties:** the main ones for the person's age and sex, plus those tied to `problems.csv` and to the past and family history.
3. Each recommendation becomes an `actions.csv` row, following **One item, one row** in **Problems and actions**: `origin` = `ai`, `status` = `open`, `source` = the analysis file, the usual `category`, and `notes` = `Motivo: <data from the record>. Fonte: <organization, title, year, grade, DOI or link>.`
4. **Refresh:** when an analysis of the same kind already exists, list its open AI actions and propose which to keep, update, or dismiss. Change `status` only after the user confirms.
5. Respect the profile in **Who the user is**. Then present the summary and follow **Saving changes**.
