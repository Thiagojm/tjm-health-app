# Overview Layout and Health Questions — Implementation Plan

- Spec: [`docs/specs/2026-12-16-overview-and-questions-design.md`](../specs/2026-12-16-overview-and-questions-design.md) (approved 2026-12-16)
- Date: 2026-12-16

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-16 ("veja se isso altera algo no nossa spec, senão está aprovada"; the spec was aligned with the memory docs from `b50c0cf` with no change to any decision). Phase A authorized 2026-12-16 ("Implementar Fase A"); the user chose to commit the spec and plan on `main` before creating the worktree. |
| Authorized phase | Phases A, B and C (2026-12-16, "Vou testar tudo no fim, faça todas as fases sem parar, apenas commite entre elas"); user validation deferred to the end. |
| Completed phases | Phases A (`b7cb615`), B (`a852c7b`) and C implemented in worktree `feat/overview-questions`. Phase A choice: the one-column breakpoint is a container query on the Overview content width (52rem) instead of a 64rem viewport media query. Phase B choices: the `question` prompt text names all three sections (Questions, Evidence, Privacy), as the prompt-sections test requires; it is listed first in the routine group. Phase C choices: questions use the AI color tokens of analyses in the timeline and the `MessageCircleQuestionMark` icon; the Questions tab shows its own AI banner (`questions.banner`) instead of the analysis wording; the Overview shows the 3 newest questions; the demo question (fictitious headache, 2026-07-12) also adds a timeline line and the `headache-diary` action. |
| Verification status | Phase A: `npm run check` 0/0, `npm run build` OK. Phase B: `cargo fmt`, `cargo clippy -D warnings` and `cargo test --workspace` clean (new `schema_v3.rs`, upgrade 2→3 test, regenerated goldens). Phase C: `npm run check` 0/0, `npm run build`, `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` (incl. new dashboard and search tests, demo validation) clean; User validated Phases A–C in the running app on 2026-12-16 ("Ok, testado."), after the dev worktree got a validator rebuilt with `node app/scripts/sidecar.mjs` (a stale copied sidecar had rejected schema v3; installers rebuild it, so releases are unaffected). |
| Blockers | None. |
| Next action | None: merged into `main` locally on 2026-12-16 (worktree and branch removed). Release only on request. |

## Goal

The Overview has a main + side layout with a short, prioritized action list (spec R1–R4); the record format, agent rules and prompt support health questions saved in `questions/` at schema v3 (R5–R9); and the app lists questions in a "Dúvidas" tab, the Overview, the timeline and search, with a demo example (R10–R13).

## Out of scope

In-app chat, LLM calls, API keys or any new network use; the app writing record content; one file per day; editing or deleting questions in the app; a frontend unit-test runner; version bump, release, merge or push unless the user asks.

## Prerequisites

1. **Planning files reach the worktree.** Either the user asks to commit the spec and this plan on `main` first (`docs(plan): overview layout and health questions`), or the implementer copies both files into the worktree right after creating it. Ask the user which before creating the worktree.
2. **Worktree** — create it with the `tjm-worktree` skill: sibling folder next to the repository, branch `feat/overview-questions` from `main`. All implementation happens there. Finishing (local merge through `tjm-worktree` or a PR, per `AGENTS.md`) only on the user's request.
3. In the worktree: `cd app && npm ci`; `cd app && npm run build` before `cargo test --workspace` (the app embeds the frontend).
4. Test data: the demo record (pt-BR and en), the user's own record (41 actions; opened read-only by the user, never copied into the repository), and a freshly created record.

## Decision authority

- **Resolved (spec):** main + side layout and its panel order; R1 sort order; 5 actions and 3 questions on the Overview; folder `questions/`, type `question`, UI name "Dúvidas" / "Questions"; template sections; Questions rules 1–8; prompt key, group, sections and text; schema v3 rules and migration; tab placement.
- **Delegated:** helper and CSS class names, exact spacing and padding, the Lucide icon for `question` (for example `MessageCircleQuestion`), wording of new UI strings beyond those in the spec (pt-BR and en in the same tone as existing strings), demo question content (fictitious, consistent with the demo person), test names.
- **Needs renewed approval:** any new dependency (including a test runner), any app write into `people/**` beyond the migration `.gitkeep`, changes to the Evidence or Urgent findings sections, changing the schema rules beyond R5–R7.

## Phase A — Overview layout (spec R1–R4)

Goal: balanced Overview with a short action list. Frontend only; no record or schema change.

### A1. Sort helper

- File: `app/src/lib/recommendations.ts`.
- Add `topActions(actions: ActionView[], n: number): ActionView[]`: stable sort by (urgent first) → (overdue first) → priority rank `high` < `medium` < `low` (any other value after `low`) → `due` ascending with empty last (compare `YYYY-MM` and `YYYY-MM-DD` as strings; a month sorts before days of the same month) → original index; return the first `n`.
- Acceptance: pure function, no Svelte imports; `npm run check` passes.

### A2. Overview restructure

- Files: `app/src/lib/components/Overview.svelte`, `app/src/lib/i18n/pt-BR.ts`, `app/src/lib/i18n/en.ts`.
- Replace the two `.grid` blocks and the loose sections below the tiles with `.layout` → `.main` and `.side` (spec §4.1):
  - `.main`: `#ov-actions` titled `overview.next_actions`, rendering `topActions(data.actions, 5)` with the compact item (origin badge, title, meta line; no notes); if `data.actions.length > 5`, a `button.link` `overview.see_all_actions` with `{count}` → `ontab("recommendations")`; empty state unchanged. Then the new-labs banner (unchanged condition and content), then the latest-analysis panel (unchanged).
  - `.side`: `#ov-problems` (unchanged content), recent events (unchanged content), validation (unchanged content).
- CSS: `.layout { display: grid; grid-template-columns: minmax(0, 2fr) minmax(16rem, 1fr); gap: 1rem; align-items: start; }`, `.main, .side { display: flex; flex-direction: column; gap: 1rem; min-width: 0; }`, one-column below `64rem` (media query; if the sidebar makes the viewport query misleading, use a container query on `.layout`). Remove now-unused rules (`.grid`, per-panel margins). Tokens only (D8).
- Remove the now-unused `overview.actions` key from both dictionaries only if nothing else uses it (grep).
- Acceptance: `npm run check` 0 errors, 0 warnings; `npm run build` passes.

### A3. Verification

- Automated: `cd app && npm run check`, `npm run build`.
- Agent manual check (`npm run tauri dev`, demo record): order matches R1, link absent with ≤ 5 actions, tiles still scroll to `#ov-actions` / `#ov-problems`.

### Phase A user validation gate

Report changes, checks run, and what was not seen. User tests:

1. Open your record: the Overview shows "Próximas ações" with 5 items, urgent and overdue first, and "Ver todas (41)" opens Recomendações.
2. The side column shows Problemas, Eventos recentes and Validação; no panel stretches.
3. Narrow the window: the page becomes one column (main first).
4. Dark theme and English UI still look right.

Stop. Phase B starts only after the user's explicit authorization.

## Phase B — Record format, agent rules, prompt (spec R5–R9)

Goal: a v3 record where the agent can save questions and link actions to them. No app UI change beyond what follows automatically (timeline items of kind `question` may already appear with the generic icon).

### B1. Schema v3 and validator

- Files: `crates/hr-core/src/load.rs`, `crates/hr-core/src/validate.rs`.
- `SCHEMA_VERSION = 3`; `EVENT_DIRS` gains `("questions", "question")`.
- `check_actions`: when `self.schema >= 3`, `allowed` also accepts `points_into("questions", &r.source)`; the message lists `analyses/, exams/ or questions/` at v3, keeping the v1 and v2 messages unchanged.
- Tests (unit tests in `validate.rs` and/or `crates/hr-core/tests/schema_v2.rs` → new `schema_v3.rs` following its pattern): question file with `type: question` passes; wrong `type` fails; `origin = ai` with `source = questions/x.md` passes at v3 and fails at v2; existing v1/v2 tests unchanged.

### B2. Migration 2 → 3 and person skeleton

- Files: `crates/hr-core/src/plan.rs` (`migrates()` gets `(2, &["/questions/.gitkeep"])` with a comment), `method/locales/pt-BR/templates/person/questions/.gitkeep`, `method/locales/en/templates/person/questions/.gitkeep`.
- Check how the skeleton and the embedded method list files (`method.rs`, `build.rs`); add the new file wherever `analyses/.gitkeep` is listed.
- Tests: extend `crates/hr-core/tests/upgrade.rs` with `schema_v2_folder_is_upgraded_to_v3` mirroring `schema_v1_folder_is_upgraded_to_v2`: the plan contains `method.toml`, method files and `people/<id>/questions/.gitkeep` only; after apply `schema_version = 3` and the validator exits 0. Update `migration_steps` in `plan.rs`. New-record and add-person tests (wherever `analyses/.gitkeep` is asserted) also assert `questions/.gitkeep`.

### B3. Agent rules, template, format docs

- Files: `method/rules/core.md` (new `## Questions` section after `## Recommendations` or after `## Analysis` — place it where it reads best, keeping the order of existing sections), `method/locales/{pt-BR,en}/templates/question.md`, `method/locales/{pt-BR,en}/format.md` (`questions/` section and v3 note), the Layout summary in `core.md` (add `questions/`), and the `origin` bullet in **Problems and actions** (`source` into `analyses/`, `exams/` or `questions/`).
- Content as in spec §4.2 (rules 1–8, template sections, disclaimer). Rule 1 uses `{{country}}` only if the rule renderer substitutes it in `core.md` (it does in **Evidence**; confirm).
- Base spec `docs/specs/2026-12-12-desktop-app-design.md` §4.3: add a short "Schema v3" subsection like the v2 one.
- Regenerate goldens: `UPDATE_GOLDEN=1 cargo test -p hr-core --test method agents_md_golden`, then review the diff of `crates/hr-core/tests/golden/**/AGENTS.md` (only the new section and changed bullets).

### B4. Prompt

- Files: `method/locales/pt-BR/prompts.toml`, `method/locales/en/prompts.toml`.
- New `[[prompt]] key = "question"`, `group = "routine"`, `label`, `when`, `expect`, `sections = ["Questions", "Evidence", "Privacy"]`, `text` as in spec §4.2 (en translated in the same style). Place it first in the `routine` group.
- Tests: the existing prompt-sections test passes; the prompt key parity between locales (if tested) passes.

### B5. Verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cd app && npm run build`, `cargo test --workspace`, `cd app && npm run check`.
- The upgrade from v2 is covered automatically by the B2 upgrade test. Seeing the upgrade notice in the app on a real v2 record is a user-gate check; report it as not seen by the agent.

### Phase B user validation gate

Report changes, checks, and limitations. User tests:

1. Open a record created by v0.4.0: the app offers the upgrade; the preview lists `method.toml`, method files and `questions/.gitkeep`; apply it.
2. In Claude Desktop (Code tab, record folder), use the prompt "Tirar uma dúvida" (copied from Primeiros passos / catalog) with a real question: the agent checks red flags, cites your medications/allergies, asks before saving, saves `questions/…md`, and proposes an action that appears in Recomendações after approval.
3. The validator shows 0 violations.

Stop. Phase C starts only after the user's explicit authorization.

## Phase C — App surfaces and demo (spec R10–R13)

Goal: questions are visible in the app.

### C1. Backend data

- Files: `app/src-tauri/src/dashboard.rs`, `app/src/lib/api.ts`.
- `PersonData.questions: Vec<TimelineItem>`, built in `timeline()` like `analyses` (kind `question`, not from `timeline.md`, newest first); update `api.ts`.
- Tests in `dashboard.rs` (module tests) or `app/src-tauri/tests/dashboard.rs`: a `questions/` file appears in `questions` and in `timeline` with kind `question`; a search test in `search.rs` finds text in a `questions/` file.

### C2. Kind label and icon

- Files: `app/src/lib/icons.ts` (`KIND_ICON.question`, and `NAV_ICON.questions`), `pt-BR.ts` / `en.ts` (`kind.question` = "dúvida (IA)" / "question (AI)").
- Check `Timeline.svelte`, `SearchResults.svelte` and `ConsultSummary.svelte` for kind switches that need the new kind (for example whether the visit summary should skip or include questions — default: treat like analyses wherever analyses are special-cased; report the choice).

### C3. Questions tab

- Files: new `app/src/lib/components/Questions.svelte`; `app/src/lib/components/Shell.svelte` (nav entry `questions`, health group, after `recommendations`; `page.questions.desc`; route block); i18n keys (`tab.questions`, `page.questions.desc`, `questions.empty`, …).
- Content: `ai_banner` warning; `CopyPrompt` for `prompt("question")`; list of `data.questions` (date · title, `onopen(path)`); `EmptyState` with the copy button when empty.

### C4. Overview questions panel

- File: `Overview.svelte` (+ props from `Shell.svelte`, which already passes `analysis`; pass the `question` prompt the same way).
- `#ov-questions` in `.side` after `#ov-problems`: up to 3 newest questions as links, `CopyPrompt` button, "Ver todas" link to the tab when more than 3; compact empty state with the button.

### C5. Demo

- Files: `method/demo/{pt-BR,en}/people/demo/questions/<date>_<topic>.md` (fictitious, following the template), one `actions.csv` row per locale with `origin = ai` and `source` pointing to it, `timeline.md` line if the demo timeline lists AI items; demo `method.toml`/install at v3 (check `demo.rs` and `method::demo_person`).
- Test: the existing demo validation test passes with 0 violations.

### C6. Project memory

- Files: `docs/PROJECT_CONTEXT.md` (record layout with `questions/`, schema v3), `docs/DECISIONS.md` D4 (schema v3 line), `docs/TODO.md` (Active → state of this work).

### C7. Verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cd app && npm run build`, `cargo test --workspace`, `cd app && npm run check`.
- Agent manual check in `tauri dev` with the demo (pt-BR and en): tab, Overview panel, timeline icon, search hit, Recommendations shows the linked action with a working "fonte" link.

### Phase C user validation gate

Report changes, checks, and limitations. User tests:

1. Demo (pt-BR and en): "Dúvidas" tab lists the example; opening it shows the document; the Overview side column shows "Dúvidas recentes".
2. Your record (after a Phase B question): the question appears in the tab, Overview, Linha do tempo and the search.
3. Copy the prompt from the tab and from the Overview.

Stop. Merge, release or push only on the user's request.

## Test plan (summary)

| Check | Command / method | Expected |
|-------|------------------|----------|
| Types and i18n keys | `cd app && npm run check` | 0 errors, 0 warnings |
| Frontend build | `cd app && npm run build` | passes |
| Format and lint | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Rust tests | `cargo test --workspace` | all pass (validator v3, upgrade 2→3, goldens, prompt sections, dashboard, search, demo) |
| Overview order and layout | manual, demo + user record | R1–R4 |
| Agent flow | manual, Claude Desktop with a v3 record | rules 1–8 followed; file saved only after OK |

## Risks and safeguards

- **Golden churn:** regenerate goldens only after reviewing that the diff is limited to the new section and the changed bullets.
- **Upgrade surprises on real records:** the migration only adds `.gitkeep` and stamps the version; the upgrade preview and backup already protect the user. Test on the v2 fixture before the user's record.
- **Narrow layout:** the sidebar reduces content width; if a viewport media query misbehaves, switch to a container query (delegated).
- **Agent safety:** red flags come first in the rules and in the prompt text; the template keeps the fixed disclaimer.
