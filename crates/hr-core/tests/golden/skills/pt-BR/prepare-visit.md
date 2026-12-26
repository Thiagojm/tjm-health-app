---
name: prepare-visit
description: "Prepare for a medical visit with a short list in the chat, or write and update the saved health summary to print or hand over. Use before a visit that has not happened yet, or when the user asks for the health summary. Example requests: \"prepare minha consulta\", \"atualize meu resumo de saúde\"."
---

# Prepare for a visit or update the health summary

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Choose the section by the request: a list for the next visit, or the saved summary file. Ask only when it is unclear.

## Preparing for a visit

Read the person's record and answer **in the chat** with a short list: current medications, active problems, recent abnormal results with their dates, open actions, and questions to ask at the visit. **Write nothing** unless the user asks to save it; if they do, save it where they say and follow **Saving changes**. For a saved summary to print or hand over, use **Health summary**.

## Health summary

`people/<id>/health-summary.md` is a summary of the record for someone who does not know the person: a new doctor, or a hospital in an emergency, reached through a trusted person. The app shows it, prints it, and asks for an update with a short request.

1. **Emergency fields first.** Read `01-personal-data.md` and list the empty fields among blood type, emergency contact, implanted devices, health insurance, advance directives, and organ donation (an older file may lack the last four rows). Ask for them in one batch. Write the answers to `01-personal-data.md`, adding missing rows, only after the user approves. A field the user declines stays `—`.
2. **Write the whole file** from `templates/health-summary.md`, keeping its sections, its notice, and its frontmatter (`type: health-summary`, `title`, `date` = today). On every update, rewrite the file from the current record; do not append.
3. **Emergency part** (`##` first part): identification, contacts and health insurance, allergies (severe ones first, with the reaction), current medications with dose and frequency (mark high-risk drugs such as anticoagulants, insulin, immunosuppressants, and antiepileptics), critical conditions, implanted devices, advance directives, and organ donation. Keep it to one printed A4 page: short lines, tables, no narrative.
4. **Visit part** (`##` second part): active problems and their follow-up, past history (diseases, surgeries, hospital stays, with dates), relevant family history, relevant recent exams with value and date, vaccines, habits, and open items from `actions.csv`. No questions for the visit: those belong to **Preparing for a visit**.
5. **Use only the record.** Values, units, and dates come verbatim from the source files; absent data is `—` (see **Quality**). Write in Brazilian Portuguese (pt-BR).
6. Run the validator, show the summary and the changed files, and follow **Saving changes**.
