---
name: analyze
description: "Interpret the results and trends in the health record and write an analysis. Use when the user wants to understand their exams or how the results relate to their problems and medications. Example requests: \"analise meus exames\"."
---

# Analyze the record

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

An analysis interprets the record: results, trends, and how they relate to the problems and medications. Screening, vaccines, check-ups, and the follow-up plan of each problem by specialty belong to `.agents/skills/recommendations/SKILL.md`; when the analysis shows that one of those is missing or outdated, say so and suggest running the matching recommendation instead of listing it here.

- Write each analysis to `people/<id>/analyses/YYYY-MM-DD_<topic>.md` from `templates/analysis.md`, keeping its sections and its disclaimer.
- Separate **recorded fact** from **interpretation**.
- Cite dates and values (and the source file) in every comparison or trend.
- Flag what needs in-person evaluation or a specialist.
- Support each suggestion as in **Evidence**: the source, its year, and its level of evidence.
- Mirror every suggestion as an `actions.csv` row with `origin` = `ai`, `status` = `open`, and `source` pointing to the analysis file, with the notes format and plain language of **Problems and actions**.
- If the analysis finds a critical value or a finding that needs prompt care, follow **Urgent findings**.
