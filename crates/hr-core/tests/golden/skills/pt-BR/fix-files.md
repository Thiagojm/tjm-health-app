---
name: fix-files
description: "Fix the problems the validator finds in the record files. Use when the app or the validator reports violations. Example requests: \"corrija os arquivos\"."
---

# Fix the files

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

1. Run the validator from the record root (see **Validator**). Each violation is listed as `path:line: message`.
2. Work out the fix for each violation, without writing yet, following the rules that cover that file. The format of every file is in `.health/docs/format.md`; the procedures are:
   - `exams/` and `lab-results.csv`: `.agents/skills/import-exams/SKILL.md`;
   - `01-…` to `06-…` files: `.agents/skills/interview/SKILL.md`;
   - `visits/`, `measurements.csv`, and `07-measurements.md`: `.agents/skills/record-visit-or-measurements/SKILL.md`;
   - `analyses/`: `.agents/skills/analyze/SKILL.md` and `.agents/skills/recommendations/SKILL.md`;
   - `questions/`: `.agents/skills/health-question/SKILL.md`;
   - `health-summary.md`: `.agents/skills/prepare-visit/SKILL.md`;
   - `problems.csv` and `actions.csv`: **Problems and actions**.
3. Never invent data to silence a violation; ask the user instead.
4. Show every fix as `path:line`, before → after, and follow **Saving changes**: it says whether the user's OK comes before the files are changed or before the commit.
5. After writing, run the validator again, and repeat from step 2 until it exits 0. If it exits 2, follow **Validator** and stop.
