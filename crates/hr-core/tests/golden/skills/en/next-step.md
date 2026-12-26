---
name: next-step
description: "Look at the health record and suggest the one thing to do next. Use when the user asks what to do now, what is pending, or where to start. Example requests: \"what should I do now?\"."
---

# Suggest the next step

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Suggest **one** step. This skill writes nothing.

1. If the record has more than one person and the user did not say which, ask.
2. Read, for that person: `problems.csv`, `actions.csv`, the names and dates in `analyses/`, the latest dates in `exams/labs/lab-results.csv`, and which of the files `01-…` to `06-…` are still unfilled (only `—` or blank fields, as in `templates/person/`). List `inbox/`, ignoring hidden files. Read nothing else unless it is needed to explain the step.
3. Take the **first** of these that applies:

   | Order | Situation | Step |
   |-------|-----------|------|
   | 1 | An open action with `priority` = `urgent` | Seek medical care for it now; offer to prepare the visit with `.agents/skills/prepare-visit/SKILL.md` |
   | 2 | The record is essentially empty (none of those files is filled) | `.agents/skills/interview/SKILL.md` |
   | 3 | There are files in `inbox/` | `.agents/skills/import-exams/SKILL.md` |
   | 4 | An open action is overdue (`due` before today; a `YYYY-MM` date is overdue when that month has ended) | Say which one is the oldest and what it asks for; offer to prepare the visit with `.agents/skills/prepare-visit/SKILL.md`, or to update its status if it was already done |
   | 5 | Lab results newer than the newest analysis, or lab results and no analysis | `.agents/skills/analyze/SKILL.md` |
   | 6 | Some of those files are still unfilled | `.agents/skills/interview/SKILL.md` |
   | 7 | None of the above | Say that nothing is pending, and that new reports, visits, and measurements can be recorded at any time |

4. Tell the user the step and why, in one or two sentences, and ask whether to start. You may mention how many other items are waiting, without listing them.
5. When the user agrees, read the file of that step and follow it. An action changes `status` only after the user confirms (see **Problems and actions**).
