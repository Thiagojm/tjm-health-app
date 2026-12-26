---
name: health-question
description: "Answer a question about a sign, symptom, medication, or any health subject, taking the record into account. Use when the user asks a health question or describes how they feel. Example requests: \"I have a health question\"."
---

# Answer a health question

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

The user asks about a sign, symptom, medication, or any health subject, and wants an answer that takes the record into account. The conversation happens here; the app only shows the saved summary.

1. **Red flags first.** Before answering, check the question for warning signs that need immediate care (for example chest pain, shortness of breath, a neurological deficit, severe bleeding, suicidal thoughts). If there are any, tell the user to seek emergency care now (with the emergency number of the record's country, US, when you know it) before any other content, and record that in the file.
2. **Use the record.** Read `00-clinical-summary.md`, the medications, allergies, and past history, `problems.csv`, and the recent results that bear on the question. Say which facts changed the answer. Check interactions with the current medications and allergies before suggesting any drug or supplement.
3. **No diagnosis.** Explain the possibilities and what would tell them apart; say what needs an in-person evaluation.
4. **Evidence** applies to the recommendations in the answer; general explanations need no citation. **Privacy** applies to web searches.
5. **Conversation.** Ask short clarifying questions when needed (duration, intensity, associated symptoms). The conversation may take several turns.
6. **Saving.** When the subject is closed (or the user asks), show the summary and, after the user's OK, save it to `people/<id>/questions/YYYY-MM-DD_<topic>.md` from `templates/question.md`, keeping its sections and its disclaimer. A follow-up on a subject already in `questions/` appends a dated section to that file instead of creating a new one. A new subject in the same conversation gets its own file.
7. **Follow-ups.** If the answer suggests something to do or to monitor, propose the exact rows (`actions.csv` with `origin` = `ai` and `source` = the question file; or `problems.csv` with `kind` = `finding`, `status` = `monitoring`, and `source` = the question file), following **One item, one row** and the notes format in **Problems and actions**. Write them only after the user approves, and list their ids in the file's next-steps section.
8. If the conversation reveals a finding that needs prompt care, follow **Urgent findings**.
