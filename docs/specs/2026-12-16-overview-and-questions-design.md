# Overview layout and health questions — design

Status: approved by the user on 2026-12-16, after aligning with the project memory docs committed in `b50c0cf` (`AGENTS.md`, `docs/PROJECT_CONTEXT.md`, `docs/DECISIONS.md`, `docs/TODO.md`).

## 1. Context and problem

**Overview layout.** `app/src/lib/components/Overview.svelte` renders "Ações pendentes" and "Problemas e achados" side by side in a `.grid` (`auto-fit, minmax(320px, 1fr)`). The actions panel lists every row of `actions.csv` in full (badge, title, category, priority, due, source, notes). With 41 open actions the left column becomes very tall while the right one holds a single empty state. The full list already exists on the Recommendations tab (`Recommendations.svelte`), so the Overview duplicates it.

**Health questions.** Users want to ask the AI about a sign, a symptom, or any health topic and get an answer personalized with their record (history, allergies, current medications, problems, recent results), and keep a summary of each conversation to read later.

Confirmed constraints (`docs/DECISIONS.md` D1 and D3, `docs/specs/2026-12-12-desktop-app-design.md` §2 and R16):

- The app has no AI and only reads the record folder. The user's agent (Claude Desktop, Codex…) reads and writes files following the generated `AGENTS.md` and the copy-and-paste prompts in `method/locales/<lang>/prompts.toml`.
- The only network use is the update check.
- Event notes live in folders listed in `EVENT_DIRS` (`crates/hr-core/src/load.rs`), each with a required frontmatter `type`. `SCHEMA_VERSION = 2`; schema changes follow the Phase 3 precedent (migration through the upgrade preview; older apps open newer folders read-only).
- At v2, `origin = ai` actions must have a `source` inside `analyses/` or `exams/` (`validate.rs`, `check_actions`). `problems.csv` `source` only has to exist.

## 2. Goals and non-goals

Goals:

1. The Overview shows a short, prioritized action list and balanced columns, with a link to the full list.
2. A "Tirar uma dúvida" / "Ask a health question" prompt lets the user hold the conversation in their agent, which answers using the record and the evidence rules.
3. Each conversation is saved as one file per subject, which the app lists and opens in a new "Dúvidas" / "Questions" tab, and which search and the timeline include.
4. Follow-ups the answer suggests can become rows in `actions.csv` / `problems.csv`, only after the user approves them.

Non-goals:

- An in-app chat, LLM API calls, API keys, or any new network use.
- The app writing any file in the record.
- One file per day, or a daily digest.
- Editing or deleting question files from the app.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | Overview "Próximas ações" shows at most 5 open actions, ordered: `urgent` first, then overdue, then priority `high` > `medium` > `low`, then `due` ascending (empty `due` last), then file order. | The frontend has no unit-test runner and adding one is out of scope (new dependency), so: the helper is a small pure function reviewed in code; manual check with the demo record (which has urgent, overdue and dated actions) that the order matches R1; with 41 actions the panel shows 5. |
| R2 | Each item is compact: origin badge, title, one meta line (category · priority · due/late · source link). Notes are not shown. | Visual check; no `notes` text in the panel. |
| R3 | When there are more than 5 actions, the panel ends with "Ver todas (N)" that opens the Recommendations tab. With 0 actions the existing empty state stays. | Click goes to `recommendations`; the link is absent with ≤ 5 actions. |
| R4 | Below the tiles, the Overview uses a main + side layout: a wide main column (about 2/3) with "Próximas ações", the new-labs banner when shown, and "Última análise"; a narrow side column (about 1/3) stacking "Problemas e achados", "Dúvidas recentes" (from Phase C), "Eventos recentes", and "Validação". Columns align to the top and panels never stretch to match heights. Below the breakpoint the layout becomes one column in the order main, then side. | Visual check at 1366 px, at a wide window, and below the breakpoint. |
| R5 | Schema v3: `EVENT_DIRS` gains `("questions", "question")`; files there are validated like other event notes (`type: question`, `date`, `title`). | Validator tests: a valid question file passes; a wrong `type` fails. |
| R6 | Schema v3 allows `origin = ai` with `source` inside `questions/`; at v2 it is still rejected. | Validator tests at v2 and v3. |
| R7 | Migration `2 → 3` runs through the existing upgrade preview: it stamps `schema_version = 3` (as `upgrade.rs` already does for any outdated schema), updates the managed method files, and creates `people/<id>/questions/.gitkeep` for each person when absent (a schema-migration file, allowed by D2). New records and new people get `questions/.gitkeep` from the person skeleton template and are created at v3. | Upgrade test on a v2 fixture: the plan lists `method.toml`, method files and the `.gitkeep` files only; after apply the validator exits 0. |
| R8 | `AGENTS.md` gets a **Questions** section (in `method/rules/core.md`) and `format.md` (pt-BR, en) documents `questions/`. The template `templates/question.md` exists in both locales. | Golden `AGENTS.md` files updated; the prompt-sections test passes. |
| R9 | `prompts.toml` (pt-BR, en) gains `key = "question"`, group `routine`, `sections = ["Questions", "Evidence", "Privacy"]`. | Prompt-sections test; the prompt appears in the catalog and on the Questions tab. |
| R10 | `PersonData` gains `questions: Vec<TimelineItem>` (newest first); questions also appear in `timeline` with kind `question` and are indexed by search. | Dashboard test with a `questions/` file; search test finds text from a question file. |
| R11 | New "Dúvidas" tab (health group, after Recommendations): copy-prompt button, list of questions (date · title, newest first), opening a file shows it in the existing document view; empty state when none. | Manual test with the demo record. |
| R12 | Overview "Dúvidas recentes": the 3 newest questions as links, plus the copy-prompt button; empty state with the button when none. | Manual test. |
| R13 | Demo records (pt-BR, en) contain one question file, which also illustrates a linked action. | Demo loads with 0 violations. |

## 4. Chosen approach

### 4.1 Phase A — Overview layout (frontend only)

- New pure helper `topActions(actions, n)` in `app/src/lib/recommendations.ts` implementing the R1 order; `Overview.svelte` renders its result with the compact item from R2.
- `ov-actions` panel ends with a `link` button "Ver todas (N)" → `ontab("recommendations")`.
- Replace both `.grid` blocks and the loose sections below the tiles with one `.layout` grid: `grid-template-columns: minmax(0, 2fr) minmax(16rem, 1fr)`, `align-items: start`, gap `1rem`. Below a breakpoint of `64rem` (checked against the content width the Overview already gets through the `wide` page class in `Shell.svelte`) it becomes one column.
- `.main` (a flex column): `ov-actions`, the new-labs banner (unchanged condition), and the latest-analysis panel (unchanged content).
- `.side` (a flex column): `ov-problems`, `ov-questions` (Phase C), recent events (the first 5 timeline items, as today), and validation (as today, including the inbox link). Side panels use slightly tighter padding than main panels; the stat tiles keep scrolling to `ov-actions` and `ov-problems`.
- New i18n keys in `pt-BR.ts` and `en.ts`: `overview.next_actions` ("Próximas ações" / "Next actions"), `overview.see_all_actions` ("Ver todas ({count})" / "See all ({count})").

### 4.2 Phase B — Record format, agent rules, prompt

Folder and file: `people/<id>/questions/YYYY-MM-DD_<topic>.md`, one file per subject. Folder and type are named `questions` / `question` (English, like `analyses`, `visits`); the word "consulta" is avoided because it already means a visit (`visits/`, "Resumo para consulta").

Template `method/locales/<lang>/templates/question.md` (pt-BR shown; en mirrors it):

```markdown
---
type: question
date: YYYY-MM-DD
title: —
generated_by: —
---

# Dúvida — <assunto>

> Resposta gerada por IA a partir dos registros desta pasta. Não substitui avaliação médica.

## Pergunta
## Contexto do prontuário usado
<!-- Medicações, alergias, antecedentes, problemas e resultados que mudaram a resposta, com link para o arquivo. -->
## Resposta
## Sinais de alerta — quando procurar atendimento
## Próximos passos
<!-- Ids criados em actions.csv / problems.csv após aprovação, ou "nenhum". -->
## Fontes e nível de evidência
---
_Esta resposta não substitui avaliação médica._
```

New `AGENTS.md` section **Questions** (`method/rules/core.md`), rules:

1. **Red flags first.** Before answering, check the question for warning signs that need immediate care (for example chest pain, shortness of breath, neurological deficit, severe bleeding, suicidal thoughts). If present, tell the user to seek emergency care now ({{country}} emergency number where known) before any other content, and record that in the file.
2. **Use the record.** Read `00-clinical-summary.md`, medications, allergies, past history, `problems.csv`, and recent results relevant to the question. Say which facts changed the answer; check interactions with current medications and allergies before suggesting any drug or supplement.
3. **No diagnosis.** Explain possibilities and what would distinguish them; say what needs in-person evaluation.
4. **Evidence** applies to recommendations in the answer; general explanations need no citation. **Privacy** applies to web searches.
5. **Conversation.** Ask short clarifying questions when needed (duration, intensity, associated symptoms). The conversation may take several turns.
6. **Saving.** When the subject is closed (or the user asks), show the summary and save it to `questions/YYYY-MM-DD_<topic>.md` from the template after the user's OK. A follow-up on a subject already in `questions/` appends a dated section to that file instead of creating a new one. A new subject in the same conversation gets its own file.
7. **Follow-ups.** If the answer suggests something to do or monitor, propose the exact rows (`actions.csv` with `origin = ai`, `source` = the question file; or `problems.csv` with `kind = finding`, `status = monitoring`, `source` = the question file), following **Problems and actions** (one item, one row). Write them only after the user approves, and list the ids under "Próximos passos".
8. **Urgent findings** rules apply unchanged when the conversation reveals one.

`prompts.toml` entry (pt-BR text; en mirrors it):

- `label = "Tirar uma dúvida"`, `when = "Para perguntar sobre um sinal, sintoma, medicação ou qualquer assunto de saúde, com resposta que considera o seu prontuário."`, `expect = "Uma conversa no agente. No fim, um resumo em questions/ e, se você aprovar, pendências em actions.csv."`, `text` = "Quero tirar uma dúvida de saúde de {{name}} (people/{{person}}/). Siga a seção Questions do AGENTS.md: verifique sinais de alerta primeiro, use o prontuário, e ao fim mostre o resumo e espere o meu OK antes de salvar. Minha dúvida: " (ends open so the user types after pasting).

Schema v3 in `hr-core`: `SCHEMA_VERSION = 3`; `EVENT_DIRS` gains `questions`; in `check_actions`, `allowed` also accepts `points_into("questions", …)` when `schema >= 3`, and the error message lists the folders for the schema in effect; migration `2 → 3` in `plan.rs` adds a step to `migrates()` for `/questions/.gitkeep` (like the `0 → 1` step for `/analyses/.gitkeep`); `method/locales/{pt-BR,en}/templates/person/questions/.gitkeep` is added to the skeleton. `format.md` (both locales) and the base spec §4.3 document v3.

### 4.3 Phase C — App surfaces

- `dashboard.rs`: `PersonData.questions` built like `analyses` (filter kind `question`, not from `timeline.md`, newest first). `KIND_ICON.question` and `label("kind", "question")` in the frontend. `api.ts` type updated.
- `search.rs` already walks the whole person folder, so question files are searchable without a code change; add a search test with a `questions/` file and give results from `questions/` the `question` kind label/icon if search shows kinds.
- New `app/src/lib/components/Questions.svelte` and a `questions` nav entry in `Shell.svelte` (health group, after Recommendations, page header description key). Opening a file uses the existing `onopen` document view.
- Overview `ov-questions` panel (R12) in the side column.
- Demo: one question file per locale (for example a headache question that references current medications), plus one linked `origin = ai` action; demo `method.toml` at v3.

## 5. Alternatives considered

- **In-app chat calling an LLM API.** Better experience, but sends health data off the device, adds key management, cost, streaming, and file writing to an app that only reads. Rejected by the user for now; the `questions/` format would still serve it later.
- **One file per day.** Mixes unrelated subjects and gives titles that are only dates. Rejected by the user.
- **Overview with an internal scroll on the actions panel.** Keeps the duplication with Recommendations and the empty right column. Rejected.
- **Two equal columns with a short action list.** Smaller change, but column heights still depend on how many problems and questions exist. Rejected by the user in favor of main + side.
- **A single column.** Never unbalanced, but long and wasteful for small panels. Rejected by the user.
- **Reusing `analyses/` for questions.** Would mix questions into analysis lists and the "latest analysis" panel. Rejected.

## 6. Failure and edge cases

- 0 actions: empty state, no "Ver todas". Exactly 5: no link.
- Ties in R1 keep file order (stable sort).
- A v2 folder opened by this build: the upgrade notice offers `2 → 3`. `EVENT_DIRS` is schema-independent, so question files are loaded and validated at v2 too, but an `origin = ai` action pointing into `questions/` stays a v2 violation until the folder is upgraded. The new `AGENTS.md` (with the Questions section) only reaches the folder through that same upgrade, so the agent writes question files only after it.
- An older app opening a v3 folder: read-only, as today.
- Question file with invalid frontmatter: listed by the validator like any event note; the tab still lists files the loader returns.
- The user never confirms saving: nothing is written; the app shows nothing.

## 7. Cross-cutting concerns

- **Contracts (`docs/DECISIONS.md`):** D1 and D3 hold (no AI or network in the app); D2 holds (the app writes no clinical content; the only new writes are schema-migration `.gitkeep` files through the upgrade preview); D4 is extended with schema v3; D5 is followed (the prompt points to the new `AGENTS.md` section); D6 (strings in both typed dictionaries); D8 (design tokens only, no color literals).
- **Privacy:** no new network use; web searches follow the existing Privacy section.
- **Safety:** red-flag rule and fixed disclaimer in the template; the tab shows the same AI banner as analyses (`ai_banner`).
- **Compatibility:** schema bump whose migration only stamps the version and adds `.gitkeep` files; golden `AGENTS.md` files and prompt-section tests updated.
- **i18n:** every new string in `pt-BR.ts` and `en.ts`; `en` is typed `Record<Key, string>`, so `npm run check` catches a missing key.
- **Project memory:** at the end of Phase C, update `docs/PROJECT_CONTEXT.md` (record layout and schema v3), `docs/DECISIONS.md` D4 (schema v3) and `docs/TODO.md`.

## 8. Validation strategy

- Rust: validator tests (R5, R6), upgrade test (R7), golden `AGENTS.md` (R8), prompt sections (R9), dashboard and search tests (R10), demo validation (R13). The CI set from `AGENTS.md`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (after `cd app && npm run build`).
- Frontend: `npm run check` (types and i18n keys); manual check of the R1 order.
- Manual: Overview with the user's record (41 actions) and the demo; full question flow in Claude Desktop with the demo record: paste prompt, ask, approve save and one action, see it in the tab, Overview, timeline, search, and Recommendations.

## 9. Decisions and assumptions

Decided with the user (2026-12-16): conversation happens in the user's agent; one file per subject; follow-ups are written to `actions.csv` / `problems.csv` only after approval; the Overview uses a main + side layout (about 2/3 and 1/3); implementation happens in a git worktree created with the `tjm-worktree` skill (sibling folder next to the repository, its own branch from `main`), and finishing it happens only when the user asks. `AGENTS.md` says feature branches merge through a PR, while `tjm-worktree` can merge locally; the user picks the route when finishing.

Decided in this spec (can be changed at review): folder `questions/` and type `question`; UI name "Dúvidas" / "Questions"; Overview shows 5 actions and 3 questions; phases A (layout), B (format and rules), C (app surfaces), each with a user validation gate.

Confirmed in code: the loader iterates `EVENT_DIRS` (`load.rs`), the dashboard takes each item's kind from its frontmatter `type`, and search walks the whole person folder, so adding `questions` needs no other loader or search change.
