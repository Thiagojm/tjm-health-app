# Readable recommendations — design

Status: approved by the user on 2026-12-26 ("Aprovo a spec"). The user approved the direction in conversation on 2026-12-26: change the skill, the citation rule and the screen together, without changing the data format. Revised the same day after the user's feedback: the two analysis documents also need better text and a prominent place on the screen, since they may be the most important part.

All clinical examples here are fictitious.

## 1. Context and problem

The user finds the Recomendações screen confusing: loose data, little context for each subject, and abbreviations that are hard to understand. It should be organized, clear and practical.

Confirmed in the code and in one real record (39 open AI actions, health-professional profile):

- **The notes format produces dense text.** `method/skills/recommendations.md` asks for `{{reason}}: <data from the record>. {{source}}: <organization, title, year, grade, DOI or link>.` Nothing asks for an explanation of the subject or for practical instructions. In the real record the notes average 336 characters.
- **The screen prints the notes in full** under every action (`Recommendations.svelte`, `item` snippet).
- **Nothing groups actions by subject.** The screen groups them only by analysis kind. `problem_id` cannot do it: `problems.csv` may be empty, as in the real record.
- **Near and distant items look alike.** An exam due next month and a vaccine due in eight years share one list. Conditional items whose condition is not met are also listed as open actions.
- **Useful conclusions stay buried in the analysis**, such as "one blood draw covers five items", or a check that must happen before a dated event but has a month-long `due`.
- **The health-professional profile welcomes jargon everywhere**, including titles and summaries.
- **The analysis splits each subject over three sections** (facts, interpretation, suggestions), with full citations in the middle of the text. In the real record the two documents have about 5,400 words together. They open with a long list of values, name actions by id (`some-action-id`), and mix the advice with the change log of the previous version and notes on which sources could be read.
- **The analyses are hard to find.** On the screen, each one is only a small "Abrir análise" link in a muted line above a long list.

## 2. Goals and non-goals

Goals:

1. The two analyses are documents a person can read from start to end and understand, and the first thing offered on the screen.
2. The screen answers, in order: what matters most now, what to do for each subject, why, and how.
3. Titles, reasons and instructions are plain in every profile.
4. Every recommendation keeps its data, source, year and grade, one click away.

Non-goals:

- A schema change, new CSV columns or a new validator rule.
- The app interpreting data, or rewriting existing notes.
- Weaker evidence rules: sources, order of preference and grades stay as they are.
- Editing or completing actions in the app.
- Changes to Início, the health summary or the visit list, beyond the plainer action titles they already show.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|---|---|
| R1 | AI actions use one labelled notes format (§4.1). | The generated `AGENTS.md` defines it in both languages; the demo follows it. |
| R2 | Action titles, summary, situation, reason and instructions use plain language in every profile (§4.2). | Both profile rules say so; golden files show it. |
| R3 | A recommendation analysis has a plain reading part, organized by subject, followed by a technical part, from its own template (§4.3). | `templates/recommendations.md` is generated in both languages and used by the skill. In the test with the real record, the reading part follows every rule of §4.3. |
| R4 | Citations stay with each recommendation, on one separate line after its text, as a link. | The Evidence rule says so; the template shows it. |
| R5 | Conditional items with an unmet condition, and items considered and ruled out, are not actions. Items with a known future date are. | The skill says so and proposes dismissing the existing ones, with the user's confirmation. |
| R6 | Time-critical checks have a `due` no later than the event they must precede, and come first in the summary. | The skill says so. |
| R7 | The screen shows open non-urgent actions in three sections: "Próximos 3 meses", "Hábitos e itens sem prazo" and "Mais tarde", each grouped by subject (§4.4). | Every open non-urgent action of the selected view appears exactly once. |
| R8 | Each action shows title, due date, reason and instructions. Data and sources are collapsed. | With the demo, no citation is visible until "Dados e fontes" is opened; links work inside it. |
| R9 | The newest analysis of each kind has its own card at the top, with its summary and a primary "Ler análise completa" button (§4.4). | Demo: both cards are visible without scrolling at 1100 × 700, with no urgent item; the button opens the document. |
| R10 | Records written by earlier versions stay complete and readable. | An action with old notes appears under "Outros assuntos", with its whole notes under "Dados e fontes". |
| R11 | Urgent actions keep their block at the top, with their notes fully visible. | Demo: the urgent item looks as it does today. |
| R12 | New text is in both catalogs; keyboard, 480 px width and dark theme work. | `npm run check` passes; visual check. |
| R13 | The cards' summary and each subject's situation come from those analyses. | Demo: both are visible. Analysis without those sections: the card still shows its title, date and button, and there is no error. |

## 4. Chosen approach

### 4.1 Notes format

Defined once, in **Problems and actions** of `method/rules/core.md`, for every `origin = ai` action except urgent findings, which keep their current rule. One line, fields separated by ` | `:

```text
Assunto: Fígado | Por quê: o ultrassom mostrou um pouco de gordura no fígado, e vale ver se isso mudou. | Como: ultrassom de abdome, em jejum. Dá para marcar junto com a consulta de rotina. | Dados: esteatose leve em 2026-02-20. | Fonte: Sociedade X, Diretriz de esteatose, 2025, recomendação forte, https://…
```

| Field | pt-BR | en | Content |
|---|---|---|---|
| subject | `Assunto` | `Subject` | Short everyday name, spelled the same in every action and as the heading in the analysis. |
| why | `Por quê` | `Why` | One or two plain sentences: what it is for and why it applies to this person. |
| how | `Como` | `How` | What to do in practice: who to see, preparation, what can be done together. |
| data | `Dados` | `Data` | Values and dates from the record. |
| source | `Fonte` | `Source` | Citation as in **Evidence**; several separated by `;`. |

`subject`, `why` and `source` are required; `how` and `data` are omitted when empty. A field's text never contains ` | `. The labels are placeholders in `method.rs`; `reason` is replaced by `why`.

The `recommendations`, `analyze` and `health-question` skills point to this definition instead of repeating it. `format.md` describes it in both languages.

### 4.2 Plain language

In **Problems and actions**, for every profile:

- The action title says what to do in everyday words, with the technical name in parentheses when the person will need it to book or ask for it: "Medir a albumina na urina (relação albumina/creatinina)".
- No unexplained abbreviation in the title, `subject`, `why` or `how`.
- No action id, grade or citation in those fields.

`profile-health-professional.md` keeps technical language welcome in conversation, data, interpretation and sources, and states that the fields above and the summary stay plain. `profile-lay.md` is unchanged.

### 4.3 Recommendations analysis

New managed template `templates/recommendations.md`, used only by the `recommendations` skill. `templates/analysis.md` is unchanged. The document has two parts: the first is for reading, the second for checking.

```text
── reading part ──
## Resumo                      / ## Summary
   Up to 3 priorities, then what can be done together.
## Por assunto                 / ## By subject
### <Assunto>
   Situation: one short paragraph. What was found, what it means, whether it is good, stable or needs attention.
   **O que fazer**             / **What to do**
   - **<title>** — até <month/year>. <why>. <how>.
     Fonte: [<organization>, <title>, <year>](<link>), <grade>
   **Procure ajuda se**        / **Seek care if**      — only when it applies
## Sem ação por enquanto       / ## No action for now  — conditional and dropped items, one line each, with the reason

── technical part ──
## Detalhes técnicos           / ## Technical details
### <Assunto>
   **Fatos registrados**       / **Recorded facts**    — values, dates, links to the reports
   **Interpretação**           / **Interpretation**    — reasoning, calculations, disagreement between sources
## O que mudou desde a última  / ## What changed since the last one
## Fontes e nível de evidência / ## Sources and level of evidence — table, and what could not be read or checked
```

The template keeps the notice and the disclaimer of `analysis.md`.

Rules for the reading part, in every profile:

- It makes sense alone, for someone who has not seen the exams.
- Per subject, at most about 120 words of explanation (the situation and when to seek help), and one or two short sentences per action, citations aside. Subjects that need attention come first; a subject with nothing to do and nothing to explain is left out.
- At most two values per subject, only when they help, each with its meaning ("1,17, dentro do normal").
- **Plain language** (§4.2) applies. No action ids, and no comments on the search or on earlier versions.
- What it says is never repeated in full in the technical part, which adds the numbers and the reasoning.
- Uncertainty that changes the advice is said here in plain words, not only in the technical part.

Example (fictitious):

> ### Fígado
> O ultrassom mostrou um pouco de gordura no fígado. É comum, está estável e não causou alteração nos exames de sangue. Vale acompanhar, sem urgência.
>
> **O que fazer**
> - **Repetir o ultrassom de abdome** — até fevereiro de 2027. Mostra se a gordura diminuiu ou aumentou. Precisa de jejum; dá para marcar junto com a consulta de rotina.
>   Fonte: [Sociedade X, Diretriz de esteatose, 2025](https://example.org), recomendação forte

Skill changes:

- Reuse the subject names already in open actions and in the other kind's analysis. Use body areas or themes ("Rins", "Vacinas", "Sono"), not specialties or diagnoses.
- An item that depends on an unmet condition goes to "Sem ação por enquanto", with the condition, and gets no action. An item with a known future date is an action with that `due`; when nothing is to be done in the coming year, its line also goes in that section, with the date.
- When something must happen before a dated event in the record, `due` is a full date no later than that event, and it is the first priority of the summary.
- On refresh, propose the new title and notes for the open AI actions of that kind, together with what to keep, conclude or dismiss. Write after the user confirms.

**Evidence** item 5 changes from "next to each suggestion" to "on its own line right after each suggestion", with the link on the source name; the rest of the item stays. This keeps D5 (a citation per item).

### 4.4 Screen

```text
[ Todas | Prevenção e checkup | Específicas ]
notice
Urgente                                        ← unchanged, only when there are any

┌ Prevenção e checkup ───────────┐ ┌ Específicas ───────────────────┐
│ Análise de 10/05/2026          │ │ Análise de 05/07/2026          │
│ [Desatualizada]                │ │                                │
│ <summary of the analysis>      │ │ <summary of the analysis>      │
│ [ Ler análise completa ]       │ │ [ Ler análise completa ]       │
└────────────────────────────────┘ └────────────────────────────────┘

O que fazer
Próximos 3 meses
  Fígado
  <situation>
    Repetir o ultrassom de abdome                          até 02/2027
    Por quê: …
    Como: …
    ▸ Dados e fontes
Hábitos e itens sem prazo
  …
▸ Mais tarde (13)                              ← collapsed
Problemas e achados                            ← unchanged
```

- **Analysis cards.** They come before the actions: side by side from 900 px, stacked below that, and only the selected kind when a view is chosen. The whole summary is shown, not cut. "Ler análise completa" is a `primary` button. When the analysis is stale, the card also shows today's hint, and the button stays.
- **Reading the document.** It opens in the existing document view, which returns to Recomendações when closed.
- **Sections.** No `due`: "Hábitos e itens sem prazo". `due` more than 3 months after today: "Mais tarde"; a `YYYY-MM` counts from its first day. Everything else, overdue included: "Próximos 3 meses". Empty sections are hidden.
- **Subjects.** Grouped by the `subject` text, ignoring case and surrounding spaces. Their order is the order of their first action, since the backend already sorts by overdue, priority and due date. "Outros assuntos" comes last.
- **Views.** The selector stays and filters by the kind of the action's source analysis. "Todas" also includes the actions of neither kind, which replaces the "Outras pendências" block.
- **Situation.** Shown under the first occurrence of the subject on the screen. If both kinds have one, the newer analysis wins; on the same date, `specific` wins.
- **Item.** Title and due date first. Origin, priority, category and the source link move into "Dados e fontes", with two exceptions that stay visible: "prioridade alta", and the origin when it is not `ai`.
- **Collapsing** uses native `<details>`.

### 4.5 Components and data

- **`app/src/lib/recNotes.ts` (new, pure, type imports only, so Node can test it):**
  - `parseNotes(notes)`: splits on ` | ` and accepts the labels of both languages, whatever the UI language. It returns the fields only when the first one is `subject` and every part has a known label; otherwise `null`, meaning old or free text.
  - `section(markdown, headings)`: the text under the first matching heading, up to the next heading of the same or a higher level.
  - `situation(markdown, subject)`: the first paragraph under `### <subject>` inside the "By subject" section only, since the technical part repeats the headings.
  - `bucket(due, today)`: `now`, `undated` or `later`.
- **`recommendations.ts`:** groups by section and subject. `recBlock` keeps finding the newest analysis and its staleness.
- **`Recommendations.svelte`:** reads the newest analysis of each visible kind with the existing `api.readDocument`, and renders each card's summary with the existing sanitized Markdown component.
- **Backend:** no change.
- **Demo:** both recommendation analyses and their AI actions are rewritten in the new format, in both languages.

### 4.6 Superseded text

Roadmap phase 3 spec §4.2 (notes format) and §4.3 (one block per kind). Its urgent block, staleness rule, disclaimer and privacy note stay.

## 5. Alternatives considered

- **Skill only:** text improves, but the screen still shows one long list with every citation open.
- **New columns in `actions.csv`:** sturdier than labels, but it bumps the schema, and older apps would open the record read-only (D4).
- **Situation stored in the notes:** repeated in every action of a subject, and it would drift between them.
- **Switching the user to the lay profile:** removes some jargon, but no grouping, summary or practical instructions.
- **The app showing only the analysis file:** good reading, but due dates and status live in `actions.csv`.
- **Hiding the technical part in `<details>` inside the document:** depends on the agent writing HTML correctly and prints badly; a second part after the reading part is plain Markdown.
- **A link from each subject to its place in the document:** needs anchors in the document view. Left out; the cards already make the documents easy to reach.
- **A new menu entry for the analyses:** D8 keeps seven entries.

## 6. Failure and edge cases

- **Old or malformed notes:** shown whole under "Dados e fontes"; nothing is discarded. For `user` and `clinician` actions, free notes stay visible under the title.
- **Subject spelled differently in the analysis:** the actions still group; only the situation is missing.
- **Analysis cannot be read:** the screen works without summary and situation, and keeps the card with its button.
- **Selection or person changes while an analysis loads:** the late answer is ignored.
- **No open actions of a kind:** its card stays, with "Nenhuma recomendação em aberto".
- **No analysis of a kind:** its card shows today's empty state.
- **Old analysis, without a summary:** the card has title, date and button only. The text improves when the user asks for an update; the app never rewrites it.
- **Untranslated content:** the text is in the record's language; only the labels follow the UI.

## 7. Cross-cutting concerns

- **Upgrade:** `AGENTS.md`, three skills, `format.md` and one new template reach existing records through the normal preview. `SCHEMA_VERSION` stays 4. Existing actions change only when the user asks the agent for an update.
- **Older apps** show the new notes as plain text.
- **Privacy and security:** no new command, capability, network use or file access. No real record data enters the repository, tests or demo.
- **Dependencies:** none.

## 8. Validation strategy

| Requirement | Validation |
|---|---|
| R1–R6 | Reviewed golden diff; `cargo test -p hr-core`; demo passes the validator. |
| R7–R10, R13 | Node unit tests: labels in both languages, old notes, malformed notes, missing sections, `bucket` at the 3-month limit, `YYYY-MM`, overdue and empty. |
| R8, R9, R11–R13 | Demo in the development window at normal and 480 px width, light and dark, keyboard only. |
| Whole result | The user upgrades a **copy** of their record, asks for "atualize minhas recomendações" and judges the text and the screen. Findings adjust the skill before release. |
| Regressions | `npm run check`, `npm test`, `cargo test --workspace`, `cargo fmt`, `cargo clippy`. |

Text quality depends on the user's agent, so golden files alone cannot prove it; the test with the real record is the acceptance test.

## 9. Decisions and assumptions

- User: change the skill, the rule and the screen together, with no format change.
- User: the two analysis documents must read better and be more visible.
- User: a real record guides the design; it is read, never copied here.
- Assumption: plain titles and reasons also suit health professionals, who keep the technical details one click away.
- Assumption: three months is the horizon for "now".
- Assumption: old notes are collapsed right after the app update, so the screen gets shorter even before the recommendations are refreshed.
