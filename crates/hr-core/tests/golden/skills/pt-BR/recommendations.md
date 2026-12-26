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

1. Write the analysis from `templates/recommendations.md`, keeping its sections, their order, and its disclaimer, with `kind: prevention` or `kind: specific` in its frontmatter. Follow **Evidence** and, for a critical value or a finding that needs prompt care, **Urgent findings**.
2. **Specialties:** consider the main ones for the person's age and sex, plus those tied to `problems.csv` and to the past and family history. Organize the text by subject, not by specialty.
3. **Subjects:** body areas or themes in everyday words (kidneys, vaccines, sleep), not specialties or diagnoses. Reuse the names already in open actions and in the latest analysis of the other kind.
4. Write the **Reading part** and the **Technical part** below.
5. Each recommendation under "what to do" becomes an `actions.csv` row, following **One item, one row** and the notes format in **Problems and actions**: `origin` = `ai`, `status` = `open`, `source` = the analysis file, and the usual `category`.
   - An item with a known future date, even years ahead (a screening that starts at a certain age, a test to repeat in three years), is an action with that `due`. When there is nothing to do about it in the coming year, its line in the text goes in the "no action for now" section, with the date, instead of under "what to do".
   - An item that depends on a condition not met yet, or that was considered and ruled out, is not an action: it gets only a line in the "no action for now" section, with the condition or reason.
   - When something must happen before a dated event in the record (for example before restarting a medication or before a procedure), `due` is a full date no later than that event, and it is the first priority in the summary.
6. **Refresh:** when an analysis of the same kind already exists, write a new file and leave the old one as it is; if the latest one has today's date, rewrite that file instead, after the user confirms. List its open AI actions and propose which to keep, update, conclude, or dismiss, including those that no longer count as actions under step 5. For the ones that stay, propose the new title and notes when they do not follow **Problems and actions** yet. Change existing rows only after the user confirms.
7. Respect the profile in **Who the user is**. Then present the summary and follow **Saving changes**.

## Reading part

The sections from the summary to "no action for now". In every profile:

- It makes sense alone, for someone who has not seen the exams, and follows the plain-language rule of **Problems and actions**.
- Per subject, at most about 120 words of explanation (the situation and when to seek help), and one or two short sentences per action, citations aside. Subjects that need attention come first; leave out a subject with nothing to do and nothing to explain.
- At most two values per subject, only when they help, each with its meaning.
- No action ids, and no comments on the search or on earlier versions.
- Say what needs an in-person evaluation or a specialist.
- Uncertainty or disagreement that changes the advice is said here, in plain words.

## Technical part

The sections after that, for checking. One block per subject that needs it, with **recorded facts** (dates, values, and links to the source files) apart from **interpretation** (reasoning, calculations, disagreement between sources). Do not repeat the reading part. The changes since the last analysis and the notes on which sources could not be read go only here.
