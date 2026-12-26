---
name: record-visit-or-measurements
description: "Record a medical visit (notes, prescriptions, orders) or home measurements such as weight, blood pressure, and heart rate. Use when the user reports a visit that happened or gives measured values. Example requests: \"registre minha consulta\", \"registre minhas medidas\"."
---

# Record a visit or measurements

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Choose the section by what the user wants to record. Ask only when it is unclear.

## Recording a visit

The user gives notes, prescriptions, or orders from a visit, typed in the chat or as files in `inbox/` (files follow steps 1–2 of `.agents/skills/import-exams/SKILL.md` for the originals).

1. Confirm the person, the date, and the specialty. If the date is unknown, ask.
2. Create `people/<id>/visits/YYYY-MM-DD_<specialty>.md` from `templates/visit.md`, keeping its sections; write only what the user gave, `—` for the rest.
3. Update `04-medications.md` for medications started, stopped, or changed; `problems.csv` for new or changed problems; `actions.csv` for exams, referrals, and follow-ups ordered, with `origin` = `clinician`; `timeline.md` with the visit.
4. Run the validator, present the review summary (what was recorded and the changed files), and follow **Saving changes**.

## Recording measurements

1. Append one row per value to `people/<id>/measurements.csv`, following `.health/docs/format.md`: ISO date, `metric` from `reference/metrics.csv`, value as a number, unit, and `context` when it matters (for example fasting or after exercise).
2. If a metric is not in `reference/metrics.csv`, **propose a new entry** in the review summary; never map to a "close enough" metric.
3. Update `07-measurements.md` when the new values change what it says.
4. Run the validator, present the review summary, and follow **Saving changes**.
