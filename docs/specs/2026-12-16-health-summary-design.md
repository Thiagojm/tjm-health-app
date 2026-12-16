# Health summary to carry — design

Status: approved by the user on 2026-12-16 ("Aprovo a spec"). Implementation plan: [`docs/plans/2026-12-16-health-summary-plan.md`](../plans/2026-12-16-health-summary-plan.md).

Decisions in §9 were made by the user in conversation on 2026-12-16.

## 1. Context and problem

The user wants a practical summary of their health record to take to a new doctor, or to leave with a trusted person who may have to hand it to a hospital if something happens to them.

Confirmed current behavior:

- The Overview has a "Resumo para consulta" button (`app/src/lib/components/Shell.svelte`, `summary` state) that opens `ConsultSummary.svelte`. The app builds that summary itself from the loaded data (`app/src/lib/summary.ts`, roadmap phase 3 spec §4.5): medications and allergies (`04-medications.md`, `05-allergies-vaccines.md` rendered as-is), active problems, abnormal labs from the last 12 months, latest measurements, open actions, and the dates of the newest recommendation analyses. It offers "Imprimir" (`window.print()` with a print stylesheet) and "Copiar como texto" (Markdown to the clipboard).
- That summary leaves out identification, blood type, emergency contact and attending physicians (`01-personal-data.md`), past history (`02-past-history.md`) and family history (`03-family-history.md`). Its order is not designed for an emergency reader.
- The "Preparar para uma consulta" prompt (`prepare_visit`, `AGENTS.md` section **Preparing for a visit**) asks the agent for a short list in the chat and writes nothing.
- `01-personal-data.md` has no fields for implanted devices, health insurance, advance directives or organ donation.
- The validator ignores unknown files at the root of `people/<id>/`. `load_event` reads the frontmatter `type` and `date`, and `read_document` returns them as `Document.kind` / `Document.date`.
- `SCHEMA_VERSION = 3` (`crates/hr-core/src/load.rs`). Migrations are listed in `migrates()` in `crates/hr-core/src/plan.rs`. A folder with a newer schema opens read-only in an older app.

Binding contracts: D1 (no AI in the app; intelligence comes from the user's agent through copied prompts), D2 (the app never writes `people/**` beyond the skeleton and migration files), D3 (no network use, no data leaves the computer), D4 (format changes bump the schema and go through the upgrade preview), D5 (rules live in `AGENTS.md`; prompts point to sections), D6 (UI strings only in the i18n catalogs).

## 2. Goals and non-goals

Goals:

1. The user's agent writes and keeps a **health summary**, `people/<id>/health-summary.md`, readable by someone who does not know the person. Its first part serves an emergency (one printed page), and its second part a visit with a new doctor.
2. The app shows that file, prints it (including "Save as PDF" in the system dialog), copies it as text, says how old it is, and offers an "Atualizar" button that copies the prompt to refresh it.
3. The app keeps today's automatic summary next to it, in a second tab.
4. The emergency items the record lacks today (implanted devices, health insurance, advance directives, organ donation) become fields of `01-personal-data.md`. The agent asks for missing ones while building the summary and saves them only after the user approves.

Non-goals:

- The app generating, editing or deleting the health summary (D1, D2).
- A version history of the summary inside the app (git already keeps one when enabled).
- Sharing by link, cloud, QR code or e-mail (D3). Sharing means handing over the printout or the PDF.
- A wallet-size card layout, or a PDF writer inside the app.
- Questions to ask at the visit. They change with every visit and remain the job of `prepare_visit`.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | Schema v4 recognizes the optional `people/<id>/health-summary.md`. When present, its frontmatter must have `type: health-summary`, a `title`, and a valid `date` (`YYYY-MM-DD`, the date it was last updated, not in the future). At v3 and below the file is ignored, as today. | Validator tests: a valid file passes at v4; a wrong `type`, a missing or invalid `date`, or a future `date` fails at v4; the same bad file is not reported at v3. |
| R2 | Migration `3 → 4` is version-only: the upgrade preview stamps `schema_version = 4` and updates the managed method files; it creates no person file. New records are created at v4. | Upgrade test on a v3 fixture: the plan lists only `method.toml` and method files; after apply, validator exit 0. |
| R3 | `AGENTS.md` gets a **Health summary** section (in `method/rules/core.md`) defining the file, its structure (§4.2), the rule to ask for missing emergency fields and save them in `01-personal-data.md` after approval, and the rule to rewrite the whole file on every update. | Golden `AGENTS.md` files updated in every variant. |
| R4 | `templates/person/01-personal-data.md` (pt-BR, en) gains the rows "Dispositivos implantados / Implanted devices", "Plano de saúde / Health insurance", "Diretivas antecipadas / Advance directives" and "Doação de órgãos / Organ donation". The **Interview** section's personal-data block asks for them. A template `templates/health-summary.md` exists in both locales. | Template files present in both locales; golden files show the interview change. |
| R5 | `prompts.toml` (pt-BR, en) gains `key = "health_summary"`, group `routine`, `sections = ["Health summary"]`. | The prompt-sections test passes; the prompt appears in the catalog. |
| R6 | `format.md` (pt-BR, en) documents `health-summary.md` and the new `01-personal-data.md` rows. | Text present in both locales. |
| R7 | The Overview button becomes "Resumo de saúde" / "Health summary" and opens a view with two tabs: "Completo (agente)" / "Full (agent)" and "Automático" / "Automatic". The full tab is selected when the file exists, otherwise the automatic one. | Manual test with and without the file. |
| R8 | The full tab renders `health-summary.md` with the existing `Markdown` component and shows "Atualizado em <date>". When the file is missing it shows an empty state that explains the summary and offers the copy-prompt button. | Manual test with the demo record and with a person without the file. |
| R9 | The full tab shows a "pode estar desatualizado" / "may be out of date" notice when the newest date among the person's timeline items and measurement rows is after the summary's `date`. Every state of the full tab has an "Atualizar" / "Update" button that copies the `health_summary` prompt. | Manual test: add a dated measurement after the summary date and the notice appears; copy the prompt from the button. |
| R10 | "Imprimir" prints only the active tab. For the full tab, the second part (§4.2) starts on a new page. "Copiar como texto" copies the active tab: for the full tab, the file body without frontmatter; for the automatic tab, today's Markdown. | Manual test of the print preview (Windows; Linux when available) and of the clipboard content. |
| R11 | The automatic tab is today's summary, unchanged. | Visual comparison with v0.5.0. |
| R12 | Demo records (pt-BR, en) contain a fictitious `health-summary.md` that follows §4.2, plus the new `01-personal-data.md` rows. | Demo loads with 0 violations. |
| R13 | No new capability, plugin, dependency, write path or network host. | Diff review. |

## 4. Chosen approach

### 4.1 Format and validator (schema v4)

- `SCHEMA_VERSION = 4`. `validate.rs` gets a check for `people/<id>/health-summary.md` that runs only at v4 or later (the same pattern as the v2 and v3 rules): frontmatter `type: health-summary`, non-empty `title`, `date` valid and not after today.
- `migrates()` gets no new file entry. A comment records that `3 → 4` creates no file, like `1 → 2`.
- The file is optional. Its absence is never a violation.
- It is not an event: it is not added to `EVENT_DIRS` and does not appear in the timeline.

### 4.2 Structure of `health-summary.md`

From `templates/health-summary.md` (pt-BR headings shown; en uses the matching English headings):

```markdown
---
type: health-summary
title: Resumo de saúde — <name>
date: YYYY-MM-DD
---

# Resumo de saúde — <name>

## Emergência

### Identificação
Name, date of birth and age, sex, blood type.

### Contatos
Emergency contact(s) and attending physicians, with phone numbers. Health insurance.

### Alergias
Severe allergies first, with the reaction.

### Medicações em uso
Drug, dose, frequency. High-risk drugs (anticoagulants, insulin, immunosuppressants, antiepileptics, and similar) are marked.

### Condições críticas
Conditions a first responder must know (for example diabetes, epilepsy, heart disease, chronic kidney disease).

### Dispositivos implantados
Pacemaker, prosthesis, stent, and similar.

### Diretivas e doação de órgãos

## Para a consulta

### Problemas ativos e acompanhamento
### Antecedentes pessoais
### Antecedentes familiares
### Exames recentes relevantes
### Vacinas
### Hábitos
### Pendências

---
Generated from the health record by the user's AI agent on <date>. Disclaimer.
```

Rules for the agent (the **Health summary** section):

- Use only what is in the record. Absent data is `—` ("Never invent data", section **Quality**).
- Keep the **Emergência** part to one printed A4 page: short lines, no narrative, tables where they help.
- Before writing, list the emergency fields that are empty in `01-personal-data.md` (blood type, emergency contact, the four new rows) and ask the user for them in one batch. Write the answers to `01-personal-data.md` (adding a missing row to an older file) only after the user approves. A field the user declines stays `—`.
- Rewrite the whole file on every update, set `date` to today, run the validator, show the summary, and follow **Saving changes**.
- Write in the record language. Exact values, units and dates come from the source files.

### 4.3 Prompt

`health_summary` in `prompts.toml` (pt-BR label "Criar ou atualizar o resumo de saúde", en "Create or update the health summary"), group `routine`, `sections = ["Health summary"]`. Its text names the person and points to the section, following the pattern of the other prompts. `when` and `expect` explain that it writes `health-summary.md`, and that the agent may ask for missing emergency data.

### 4.4 App

- `Shell.svelte`: the Overview button text becomes `summary.open` = "Resumo de saúde" / "Health summary". The existing `summary` state and the back button stay.
- `ConsultSummary.svelte` becomes a tabbed view. The current content moves, unchanged, into the automatic tab (a component such as `AutoSummary.svelte`, or a branch in the same file; the implementer chooses). The full tab:
  - reads `people/<id>/health-summary.md` through the existing `api.readDocument` (missing file → empty state);
  - renders it with `Markdown`; header line "Atualizado em <fmtDate(date)>";
  - computes `newest = max(timeline item dates, measurement row dates)` from `PersonData`; if `newest > date`, shows the out-of-date notice;
  - shows an "Atualizar" button that copies the `health_summary` prompt, using the existing copy-prompt component and the catalog the app already loads.
- Print: the existing print stylesheet stays. The inactive tab is not rendered, so it is not printed. In the full tab, the second `h2` of the document gets `break-before: page` in print.
- Copy: the full tab copies `Document.body` (frontmatter already stripped); the automatic tab keeps `summaryMarkdown`.
- New i18n keys in `pt-BR.ts` and `en.ts` (identical keys): tab labels, "Atualizado em", the out-of-date notice, the empty-state text, the update button. No hard-coded text.
- The file watcher already refreshes when the agent writes the file; the full tab reloads it when `data` changes.

## 5. Alternatives considered

- **Extend the app's automatic summary only** (with personal data and history files). The user rejected this: the summary should be written by the agent and saved, so the app can show and print it later.
- **Reuse `00-clinical-summary.md`.** That file is the agent's working narrative, updated on every import. Changing its template does not reach existing people, and it would mix two roles. Rejected.
- **Save it as a dated analysis in `analyses/`.** It would keep a history, but it would mix the summary with interpretive analyses and need a new analysis `kind`. Rejected.
- **No schema bump**, since older apps ignore the file. Rejected: a validator rule for the file is a format change, and D4 requires the bump. The cost, that an older app opens a v4 folder read-only, is the accepted precedent.
- **Out-of-date check by file modification time.** It would also catch medication edits without a dated event. Rejected: mtimes change on git clone, restore and copy, so the notice would be unreliable. The date in the file plus the record's dated items is predictable, and the notice is only a hint next to the date.

## 6. Failure and edge cases

- File missing → the full tab shows the empty state and prompt; the automatic tab works as today.
- File present but invalid (wrong `type`, bad `date`) → the validator reports it as usual. The full tab still renders the body; with an invalid date it hides "Atualizado em" and the out-of-date notice.
- Folder at v3 (not yet upgraded) with a `health-summary.md` → the app renders it the same way. The validator ignores it until the upgrade.
- Folder at v4 opened by an older app → read-only, per D4.
- Demo record → read-only; the "Atualizar" button still copies the prompt, as other prompts do in the demo.
- Medication or allergy edits without any dated item → no out-of-date notice. This is a documented limit; the visible date is the main signal.
- Very long first part → printing does not enforce one page; the rule in `AGENTS.md` asks the agent to keep it short.

## 7. Cross-cutting concerns

- **Privacy (D3).** The summary holds contacts and insurance data, but it stays in the record folder like the rest. The app adds no network use. Printing or exporting a PDF is the user's own action. The method's web-search rule (section **Privacy**) is unchanged; the prompt needs no web search.
- **Write boundary (D2).** Unchanged: the agent writes the file and the `01-personal-data.md` rows; the app only reads.
- **Compatibility.** Templates change only for new people. Existing people get the new `01-personal-data.md` rows from the agent, during the summary flow or the interview.
- **Method upgrade.** Changes to `core.md`, templates, `format.md` and `prompts.toml` reach existing records through the normal upgrade preview together with the schema bump.

## 8. Validation strategy

- Rust: validator tests for R1 at v3 and v4; upgrade test for R2; golden `AGENTS.md` files for R3 and R4; the existing prompt-sections test for R5; a demo-load test with 0 violations for R12 (`cargo test --workspace`).
- Frontend: `npm run check` with 0 errors and 0 warnings; i18n key parity, as the catalogs are typed.
- Manual (user): with the demo record, check R7–R11 (tabs, date, notice after adding a measurement, print preview with the page break, copy). On a real test folder, upgrade to v4, paste the prompt in the agent, and check that it asks for missing emergency fields, saves them only after approval, and writes a valid file.
- Diff review for R13.

## 9. Decisions and assumptions

Decisions (user, 2026-12-16):

1. A single document for both uses, emergency data first.
2. The agent writes and saves the summary; the app shows it, prints it and offers a prompt to update it.
3. A dedicated file, `people/<id>/health-summary.md`.
4. The automatic summary stays, as a second tab.
5. Missing emergency fields become rows of `01-personal-data.md`; the agent asks for them and saves them after approval.

Design choices in this spec, approved with it:

- Schema v4 with a version-only migration (§4.1).
- Out-of-date notice from dated record items, not from file times (§4.4, §5).
- Button renamed to "Resumo de saúde"; the "Emergência" / "Para a consulta" parts are H2, subsections H3; page break before the second part when printing.
- No questions for the visit in the summary (§2).

Assumptions the implementation must preserve:

- Each new item is optional for the agent: an unknown field is written as `—`, never inferred.
- The prompt-sections test keeps passing: `Health summary` exists in every generated `AGENTS.md` variant.
