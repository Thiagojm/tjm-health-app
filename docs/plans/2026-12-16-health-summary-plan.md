# Health Summary to Carry — Implementation Plan

- Spec: [`docs/specs/2026-12-16-health-summary-design.md`](../specs/2026-12-16-health-summary-design.md) (approved 2026-12-16)
- Date: 2026-12-16

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-16 ("Aprovo a spec"). Spec and plan committed on `main` (`7d41b26`) at the user's request ("Commit no main e depois faça o worktree"). Phase A authorized 2026-12-16 ("Começar a Fase A"); Phase B authorized with testing deferred ("Testo depois, siga até completar"); both phases validated by the user 2026-12-16 ("Testei, funcionou"). |
| Authorized phase | Phases A and B (2026-12-16, "Testo depois, siga até completar. commit a cada fasae"); user validation deferred to the end; one commit per phase. |
| Completed phases | Phase A committed on `feat/health-summary` (`85a0160`). Phase B implemented: tabbed view in `ConsultSummary.svelte` (full tab, automatic tab unchanged), `newestRecordDate` / `isoDate` in `app/src/lib/summary.ts`, i18n keys, fictitious demo summaries, project memory. Choices where the plan was silent: the validator has no clock, so a small `utc_date()` helper (no new dependency) gives today's UTC date and the future-date rule allows one day of slack; `Person` gains `health_summary: Option<Event>`, loaded only when the file exists; the template lists directives and organ donation as list items; the prompt sits right after `prepare_visit`; the full tab is one branch of `ConsultSummary.svelte` (no new component); the empty state uses the Overview icon; demo summaries are dated 2026-07-15, after the newest demo item (2026-07-12), and list the 12 mm lung nodule as a critical condition. |
| Verification status | Phases A and B: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `npm run build`, `cargo test --workspace` (includes the demo validation test, confirmed to check the summary by a temporary future date) and `npm run check` (0/0) clean. R13 diff review: no change to capabilities, dependencies or write commands. Not run by the agent: the `tauri dev` manual check (tabs, default tab, print page break, clipboard), the upgrade notice on a real v3 record, and the agent flow in Claude Desktop; the user deferred testing to the end. |
| Blockers | None. |
| Next action | Done: user validated Phases A and B on 2026-12-16 ("Testei, funcionou. Commit, push, merge e nova release"); merged into `main` and released as 0.6.0. |

## Goal

At schema v4, the user's agent can write a validated `people/<id>/health-summary.md` (an emergency part first, then a part for the visit) through a new prompt, asking for missing emergency fields that now exist in `01-personal-data.md` (spec R1–R6). The app shows that file in a "Completo (agente)" tab next to today's automatic summary, with update date, out-of-date notice, update prompt, print and copy, and the demo has an example (R7–R13).

## Out of scope

The app writing, editing or deleting the summary; a version history in the app; sharing by link, cloud, QR code or e-mail; a wallet-card layout or an in-app PDF writer; visit questions in the summary; a frontend unit-test runner; version bump, release, merge or push unless the user asks.

## Prerequisites

1. **Planning files reach the worktree.** Either the user asks to commit the spec and this plan on `main` first (`docs(plan): health summary`), or the implementer copies both files into the worktree right after creating it. Ask the user which before creating the worktree.
2. **Worktree:** create it with the `tjm-worktree` skill: sibling folder, branch `feat/health-summary` from `main`. All implementation happens there. Finishing (local merge through `tjm-worktree` or a PR) only on the user's request.
3. In the worktree: `cd app && npm ci`; `cd app && npm run build` before `cargo test --workspace` (the app embeds the frontend).
4. For manual tests in `tauri dev`, rebuild the validator sidecar with `node app/scripts/sidecar.mjs` after the schema bump (a stale sidecar rejected the new schema during the v3 work).

## Decision authority

- **Resolved (spec):** file path and frontmatter (`type: health-summary`, `title`, `date`); schema v4 with a version-only migration; the §4.2 structure (H2 parts "Emergência" / "Para a consulta", H3 subsections); the four new `01-personal-data.md` rows; agent rules (ask in one batch, save only after approval, rewrite the whole file, `—` for unknowns); prompt key, group and sections; button rename; two tabs with the default-tab rule; out-of-date rule from timeline and measurement dates; page break before the second part; copy behavior.
- **Delegated:** helper, component and i18n key names; whether the automatic tab becomes its own component or stays a branch of `ConsultSummary.svelte`; tab control styling with existing tokens; exact wording of the new UI strings, prompt `when` / `expect` / `text` and template hints (pt-BR and en, in the tone of existing strings); placement of the prompt inside the `routine` group; demo content (fictitious, consistent with the demo person); test names.
- **Needs renewed approval:** any new dependency, plugin or capability; any app write into `people/**`; changes to the **Quality**, **Privacy**, **Urgent findings** or **Evidence** sections; validator rules beyond R1; listing the summary as a timeline event.

## Phase A — Format, agent rules and prompt (spec R1–R6)

Goal: a v4 record where the agent can create and update a valid health summary. No app UI change yet; the existing "Resumo para consulta" keeps working.

### A1. Schema v4 and validator

- Files: `crates/hr-core/src/load.rs`, `crates/hr-core/src/validate.rs`, `crates/hr-core/src/plan.rs`.
- `SCHEMA_VERSION = 4`.
- `validate.rs`: when `self.schema >= 4` and `people/<id>/health-summary.md` exists, parse its frontmatter with the existing frontmatter helper and report: `type` not `health-summary`; empty or missing `title`; missing or invalid `date`; `date` after today (use the same "today" source the validator already uses for dates, if any; otherwise the local date). Absence of the file is not a violation.
- `plan.rs`: no new `migrates()` entry; add a comment "3 → 4 creates no file" beside the `1 → 2` comment. Update the `migration_steps` test if it enumerates steps.
- Tests: new `crates/hr-core/tests/schema_v4.rs` following `schema_v3.rs`: valid file passes at v4; wrong `type`, missing `title`, missing date, invalid date and future date each fail at v4; the bad file produces no violation at v3; a person without the file passes.
- Acceptance: R1.

### A2. Migration 3 → 4

- Files: `crates/hr-core/tests/upgrade.rs`.
- Add `schema_v3_folder_is_upgraded_to_v4` mirroring the 2 → 3 test: the plan lists only `method.toml` and method files (no person file); after apply, `schema_version = 4` and the validator exits 0. Adjust any existing test that asserts the current schema number for new records.
- Acceptance: R2.

### A3. Templates

- Files: `method/locales/{pt-BR,en}/templates/person/01-personal-data.md` (four new rows after "Contato de emergência" / its en equivalent: "Dispositivos implantados", "Plano de saúde", "Diretivas antecipadas", "Doação de órgãos" and "Implanted devices", "Health insurance", "Advance directives", "Organ donation"); new `method/locales/{pt-BR,en}/templates/health-summary.md` with the spec §4.2 structure, frontmatter placeholders and the disclaimer footer.
- Check how templates are embedded and listed (`method.rs`, `build.rs`). `health-summary.md` is a template the agent copies, not part of the person skeleton: place it next to `templates/question.md` / `templates/analysis.md`, not under `templates/person/`.
- Acceptance: R4 (templates); new-person tests still pass and show the new rows.

### A4. Agent rules and format docs

- Files: `method/rules/core.md`, `method/locales/{pt-BR,en}/format.md`, `docs/specs/2026-12-12-desktop-app-design.md` §4.3.
- `core.md`: new `## Health summary` section after `## Preparing for a visit` with the rules of spec §4.2; Layout summary lists `health-summary.md`; the **Interview** personal-data block names the four new fields; **Preparing for a visit** gets one sentence pointing to the health summary when the user wants a saved document.
- `format.md` (both locales): `health-summary.md` (frontmatter, parts, optional) and the new `01-personal-data.md` rows; a "Schema v4" note like the v3 one.
- Base spec §4.3: a short "Schema v4" subsection.
- Regenerate goldens: `UPDATE_GOLDEN=1 cargo test -p hr-core --test method agents_md_golden`. Review that the diff of `crates/hr-core/tests/golden/**/AGENTS.md` is limited to the new section and the changed lines.
- Acceptance: R3, R4 (interview), R6.

### A5. Prompt

- Files: `method/locales/pt-BR/prompts.toml`, `method/locales/en/prompts.toml`.
- New `[[prompt]] key = "health_summary"`, `group = "routine"`, labels per spec §4.3, `sections = ["Health summary"]`, `when`, `expect`, `text` naming `{{name}}` and `people/{{person}}/` and pointing to the section, in the style of `prepare_visit`.
- Acceptance: R5; the prompt-sections test and any locale-parity test pass.

### A6. Verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cd app && npm run build`, `cargo test --workspace`, `cd app && npm run check`.
- Seeing the upgrade notice in the app on a real v3 record is a user-gate check; report it as not seen by the agent.

### Phase A user validation gate

Report changes, checks passed and not run, and limitations. User tests:

1. Rebuild the sidecar (`node app/scripts/sidecar.mjs`) and run `cd app && npm run tauri dev`. Open a test record created by v0.5.0 (not your real record first): the app offers the upgrade; the preview lists `method.toml` and method files only; apply it.
2. In Claude Desktop (Code tab, record folder), paste the new prompt "Criar ou atualizar o resumo de saúde" (from the prompt catalog): the agent lists missing emergency fields, asks for them in one batch, adds the rows to `01-personal-data.md` only after your OK, writes `health-summary.md` with both parts, runs the validator and follows the saving rules.
3. Read the file: emergency part short enough for one page, no invented data, `—` where unknown.
4. The validator shows 0 violations.

Stop. Phase B starts only after the user's explicit authorization.

## Phase B — App view and demo (spec R7–R13)

Goal: the summary is visible, printable and refreshable in the app.

### B1. Tabs and automatic tab

- Files: `app/src/lib/components/ConsultSummary.svelte` (and optionally a new `AutoSummary.svelte`), `app/src/lib/components/Shell.svelte`, `app/src/lib/i18n/pt-BR.ts`, `app/src/lib/i18n/en.ts`.
- `summary.open` becomes "Resumo de saúde" / "Health summary".
- Top bar keeps "Voltar", "Imprimir", "Copiar como texto" and adds a tab control ("Completo (agente)" / "Full (agent)", "Automático" / "Automatic"), hidden in print.
- The current summary content moves unchanged into the automatic tab; only the active tab is rendered.
- Default tab: full when `health-summary.md` was read successfully, otherwise automatic; decided once per opening, after the read resolves.
- Acceptance: R7, R11.

### B2. Full tab

- Files: `ConsultSummary.svelte` (or a new `HealthSummary.svelte`), `Shell.svelte` (pass the `health_summary` prompt and `onseen` the same way `Questions` gets its prompt), a small pure helper (for example in `app/src/lib/summary.ts`) for the newest record date.
- Read `people/<id>/health-summary.md` with `api.readDocument` (error → missing), re-read when `data` changes (the watcher already refreshes `data`).
- Render with `Markdown`; line "Atualizado em {date}" when `Document.date` is a valid `YYYY-MM-DD`.
- Helper `newestRecordDate(data)`: max of `data.timeline[].date` and every `data.measurements[].rows[].date`, comparing ISO strings; show the out-of-date notice when it is greater than the summary date (no notice when the date is invalid).
- "Atualizar" / "Update" button: `CopyPrompt` with the `health_summary` prompt, in every state of the tab (including the empty state).
- Empty state (`EmptyState`): what the summary is, and the button.
- Acceptance: R8, R9.

### B3. Print and copy

- Files: `ConsultSummary.svelte` (styles).
- Print: the existing print rules stay; add a print-only rule so the second `h2` inside the full-tab article has `break-before: page`.
- Copy: full tab copies `Document.body`; automatic tab keeps `summaryMarkdown(s)`. Buttons disabled while the active tab is loading; in the full tab, disabled when there is no file.
- Acceptance: R10.

### B4. Demo

- Files: `method/demo/{pt-BR,en}/people/demo/health-summary.md` (fictitious, §4.2 structure, `date` after the newest demo item so no out-of-date notice appears), `method/demo/{pt-BR,en}/people/demo/01-personal-data.md` (new rows filled with fictitious values or `—`). Check the demo install uses schema v4 (`demo.rs`, `method::demo_person`).
- Test: the existing demo validation test passes with 0 violations.
- Acceptance: R12.

### B5. Project memory

- Files: `docs/PROJECT_CONTEXT.md` (record layout with `health-summary.md`, schema v4, summary view), `docs/DECISIONS.md` D4 (schema v4 line), `docs/TODO.md` (Active → state of this work).

### B6. Verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cd app && npm run build`, `cargo test --workspace`, `cd app && npm run check`.
- Diff review for R13: no change to `tauri.conf.json` capabilities, `Cargo.toml` / `package.json` dependencies, or write commands.
- Agent manual check in `tauri dev` with the demo (pt-BR and en): tabs, default tab, date line, print preview page break, copy content.

### Phase B user validation gate

Report changes, checks passed and not run, and limitations. User tests:

1. Demo (pt-BR and en): "Resumo de saúde" opens on "Completo (agente)" with the date and no notice; "Automático" shows the old summary unchanged.
2. Print preview of the full tab: the visit part starts on page 2; "Salvar como PDF" works. Copy as text and paste somewhere.
3. Test record from Phase A: the full tab shows your agent's file. Add a dated measurement through the agent: the out-of-date notice appears; "Atualizar" copies the prompt; after the agent rewrites the file the notice disappears.
4. A person without the file: the view opens on "Automático"; the full tab shows the empty state with the button.

Stop. Merge, release or push only on the user's request.

## Test plan (summary)

| Check | Command / method | Expected |
|-------|------------------|----------|
| Types and i18n keys | `cd app && npm run check` | 0 errors, 0 warnings |
| Frontend build | `cd app && npm run build` | passes |
| Format and lint | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Rust tests | `cargo test --workspace` | all pass (validator v4, upgrade 3 → 4, goldens, prompt sections, demo) |
| Agent flow | manual, Claude Desktop with a v4 test record | asks in one batch, saves only after OK, valid file |
| View, print, copy | manual, demo and test record | R7–R11 |

## Risks and safeguards

- **Golden churn:** regenerate goldens only after checking that the diff is limited to the intended lines.
- **Stale sidecar in dev:** rebuild it after the schema bump (prerequisite 4); installers rebuild it, so releases are unaffected.
- **Users on v0.5.0 after the upgrade:** a v4 folder opens read-only in older apps (D4 precedent); mention it in the release notes when the user releases.
- **Print variance on Linux:** the page break uses standard CSS; if WebKitGTK ignores it, report it at the gate rather than adding workarounds.
- **Personal data in the repository:** demo values are fictitious; never use the user's record for fixtures.
