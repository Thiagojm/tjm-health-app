# Roadmap Phase 3 — Implementation Plan

Spec: [`docs/specs/2026-12-13-roadmap-phase3-design.md`](../specs/2026-12-13-roadmap-phase3-design.md) (approved 2026-12-13). Requirement ids (R1–R13) refer to its §3.

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-13. Plan written 2026-12-14. Phase 3A authorized 2026-12-14 ("Implementar 3A aqui"); Phase 3B authorized 2026-12-14 ("Commit e siga para 3B, testo tudo no fim"): the user tests every sub-phase together at the end of Phase 3, so the per-sub-phase gates become checkpoints. The user decided on 2026-12-14 that `feat/roadmap` is merged into `main` only after Phase 3 works ("vamos fazer o merge com tudo junto, já funcionando"). |
| Authorized phase | 3C (authorized 2026-12-14: "Commit e siga para 3C"); Phase 3 complete and validated |
| Completed phases | 3A implemented and committed 2026-12-14 (`a0b9ebc`); 3B implemented and committed 2026-12-14 (`21e1556`); 3C implemented and committed 2026-12-14 (pushed with the memory sync); user tests of 3A–3C passed 2026-12-14 (Phase 3 validated). Phases 1 and 2 end at `67cf555` on `feat/roadmap` (pushed; not on `main`). |
| Verification status | 3A: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check` (0 errors, 0 warnings), `npm run build` passed. New tests: `tests/schema_v2.rs` (`v1_fixture_is_valid_at_v2`, `urgent_priority`, `analysis_kind`, `ai_source_in_exams`) and `upgrade::schema_v1_folder_is_upgraded_to_v2`; tests that pinned `schema_version = 1` now use `SCHEMA_VERSION` (`method.rs`, `plan.rs`, `schema_v1.rs`, app `ops.rs`). Golden diff reviewed in all 4 variants: only the step-5 pointer, `## Urgent findings`, the `priority`/`origin` lines, the Analysis pointer, `## Recommendations`, and the lay-profile sentence. User tests: deferred to the end of Phase 3; test record `target/phase3a-v1` (scaffolded, `schema_version` set to 1). Implementation notes: the urgent rule is its own `## Urgent findings` section referenced from `Ingesting a report` step 5 and from `Analysis`, rather than repeated in both; `## Recommendations` uses a new `{{country}}` placeholder filled from `config.record.country`; both new prompts name the `Privacy` section in their text (the section test requires it); a list or empty `kind` reports `kind "[…]" must be prevention or specific`; the base spec §4.3 gained the "Schema v2" subsection and `format.md` is titled schema v2. 3B: the same full suite passed (`cargo test --workspace` no failures; `npm run check` 0 errors, 0 warnings; `npm run build` ok). New tests: `dashboard::tests::open_actions_order` and `analysis_kind`; `demo_record_validates_clean` now asserts 3 imaging reports, a prevention analysis older than the newest lab, a specific one newer, and exactly one open urgent action citing `exams/`. The Recommendations tab, the alert, and print were not run in the app; that is part of the end-of-phase user test. 3B consequential choices (plan silent; not yet user-approved): (1) a 3A gap — `METHOD_VERSION` stays 0.1.0, so a v1 folder showed "método 0.1.0 → 0.1.0", the alert said "configurações mudaram", and the outdated-method warning for the new prompts (spec §6) never showed; fixed by `upgrade::Status.schema_outdated` (also in TS `UpgradeStatus`), which selects `shell.schema_new` for the alert, `upgrade.schema` on the Upgrade screen, and sets FirstSteps `outdated` — the alternative, a `METHOD_VERSION` bump, needs approval; (2) urgent actions appear only in the Urgente block, not also in the prevention/specific block of their source analysis; (3) the demo urgent finding is a new fictitious chest X-ray `exams/imaging/2026-06-30_rx-torax.md` (12 mm pulmonary nodule) with a matching `lung-nodule` finding in `problems.csv`; it is dated before the specific analysis (2026-07-05) so that block stays fresh, and its `due` (2026-06-30) makes it also overdue, so the demo shows both the urgent and the overdue alert; (4) staleness compares lab-results rows, `lab`/`imaging` timeline items, and imaging reports against the analysis date, and "older than 12 months" is same-day-last-year. 3C: full suite passed again (`cargo fmt --check`, clippy, `cargo test --workspace` no failures, `npm run check` 0 errors 0 warnings, `npm run build` ok); `capabilities/`, `tauri.conf.json`, `Cargo.toml`/`Cargo.lock`, `package.json`/`package-lock.json` unchanged (R13). There is no JS test runner, so `summary.ts` has no automated test; the heading demotion was checked by hand on the demo `05` file. 3C.1 print spike: NOT run as a separate spike — the agent cannot see the native print dialog; Windows printing is verified in user test 3C-2. No Linux desktop was available, so the first build hid "Imprimir" on Linux (R12's recommended default). On 2026-12-14 the user decided against it ("Não esconda"): "Imprimir" is shown on every platform; printing on Linux is still unverified and is left to the user's Linux tests. **User validation 2026-12-14:** the user ran the 3A, 3B and 3C user tests on Windows and confirmed they work ("O resto está funcionando, testei agora"); 3B-5 was run on `target/phase3a-v1` with a test `urgent` action (alert appeared, and disappeared after `status = done`: "Funcionou"). 3A-4 (open in v0.1.1) was not reported separately. The consequential 3B/3C choices listed above stand as validated. 3C choices (plan silent): the summary replaces the Overview content ("Voltar" returns; switching tabs closes it); the person files are read from `people/<id>/` with their own H1 dropped and other headings demoted two levels; problems listed are `active` and `monitoring` only; abnormal labs use the newest flagged row per analyte dated on or after the same day last year; measurements show the newest row per metric label (systolic and diastolic separately); the copied text uses the same catalog strings as the view. |
| Blockers | None. |
| Next action | On request: PR or merge of `feat/roadmap` into `main` (Phases 1–3 together; CI green on windows-latest and ubuntu-latest). Then Phase 4 (plan not written yet). |

## Goal

Ship roadmap Phase 3 as three gated sub-phases: 3A schema v2 (validator, migration, upgrade detection), the `## Recommendations` and urgent-finding agent rules, and two new prompts; 3B the "Recomendações" tab, the `urgent` alert, the new open-action order, and the demo data that shows them; 3C the printable "Resumo para consulta" with copy as text. Phase 3 is done when the user validates all three; then `feat/roadmap` is ready to merge with Phases 1–3 together.

## Out of scope (spec §2)

Any analysis, search, or decision made by the app; background or OS notifications; checking that the agent searched the web; a separate "generic" block; saving the visit summary to a file; a legal-review gate; English UI or demo data (Phase 4); a `METHOD_VERSION` bump (see Decision authority); merges, releases, tags, commits, and pushes unless the user asks.

## Prerequisites

- `feat/roadmap` at or after `67cf555`; toolchain as in the base plan (`cargo`, Node, `npm ci` in `app/`).
- Test records are scaffolded under `target/` with `cargo run -q -p hr-core --example scaffold -- <dir> --name Ana --id ana` and deleted afterwards. The user's real record is never opened, read, or copied.
- A v1 test record for R4 is scaffolded **before** 3A.2 lands (or written by a test helper that sets `schema_version = 1` in `.health/method.toml`).
- The installed v0.1.1 release (or a build of `aa4365c`) for the manual "old app opens v2 read-only" check.

## Confirmed current state (2026-12-14)

- `SCHEMA_VERSION = 1` in `crates/hr-core/src/load.rs:21`; `Record.schema_version` is already loaded (`model.rs:134`); `read_schema_version` refuses a newer folder with `SchemaTooNew`.
- `validate.rs` checks actions at lines ~490–560: `priority` ∈ `high, medium, low`; `origin = ai` requires a `source` that `points_into_analyses`. `check_event` validates frontmatter `type`, `date`, `title`; there is no analysis-specific frontmatter rule yet.
- `plan.rs::migrates` holds the data-migration steps (only `0 → 1`, which creates absent files). The upgrade apply writes `.health/method.toml` from `MethodManifest::new`, which always stamps `SCHEMA_VERSION` — so the `1 → 2` rewrite already happens on any upgrade apply.
- `upgrade::status` offers an upgrade when `method_version` is older than `METHOD_VERSION` or `.health/base/` differs from what the config generates. It does **not** look at `schema_version`. `METHOD_VERSION` is the `hr-core` crate version (`0.1.0`), not the app version.
- `dashboard.rs::open_actions` sorts overdue first, then due (empty last), then priority; `priority_rank` knows `high, medium, low`. `TimelineItem` has no analysis kind. `LabRow` carries `flag`, `unit`, `reference`.
- `alerts.svelte.ts`: `ORDER = ["read-only", "demo", "overdue", "upgrade", "newer-method", "update", "backup"]`, levels `warn | info`.
- `method/rules/core.md` has `## Ingesting a report`, `## Preparing for a visit`, `## Problems and actions`, `## Analysis`; the only critical-value rule is in `profile-lay.md:7`.
- The demo person (`method/demo/pt-BR/people/demo/`) has one analysis (`2026-06-22_revisao-semestral.md`), labs up to 2026-06-18, imaging up to 2026-02-20.
- Tabs in `Shell.svelte`: overview, labs, imaging, measurements, timeline, inbox, start, settings, about. `CopyPrompt.svelte` is the only clipboard writer. There is no `@media print` stylesheet.

## Decision authority

- **Resolved (spec §9):** one tab with three blocks; urgent as block and alert; reason and source in `notes`; schema v2 with a version-only migration; `kind` ∈ `prevention, specific`; AI actions may cite `exams/`; staleness = newer lab or imaging, or 12 months; visit summary contents and 12-month abnormal-lab window; the legal review does not block.
- **Resolved by this plan (follows from the confirmed state; object at plan review):**
  - `upgrade::status` also reports `needed` when the folder's `schema_version` is below `SCHEMA_VERSION`. Without it, a v1 folder whose generated files happen to match would never be offered the migration. No `METHOD_VERSION` bump: the changed rules already make `.health/base/` differ, and the schema check covers the rest.
  - The `1 → 2` step adds no file to `migrates`; the rewrite of `schema_version` comes from the manifest written at apply time. A comment in `migrates` records that step 1 → 2 is version-only.
  - Folders at schema 0 (adopted, not yet upgraded) get the v1 rules.
- **Delegated to the implementer:** catalog key names (except `recommendations.disclaimer`, `recommendations.privacy_note`, `priority.urgent`, which the spec names), component and helper names, CSS, exact pt-BR wording in the same tone as today, the fictitious demo content, test layout, the sub-phase commit split.
- **Needs renewed approval:** any new Tauri capability, plugin, dependency, or network host (R13); a `METHOD_VERSION` bump; data-format changes beyond spec §4.1; scope changes; an alert order other than spec §4.3; hiding "Imprimir" on Windows.

## Phase 3A — Schema v2, agent rules, prompts

**Goal:** R1–R6. **Depends on:** Phases 1–2 (present).

### 3A.1 Validator rules per schema version
- Files: `crates/hr-core/src/validate.rs`, `crates/hr-core/tests/schema_v1.rs` (or a new `schema_v2.rs` beside it).
- `Checker` gets the record's `schema_version`. At ≥ 2: `priority` also accepts `urgent`; `origin = ai` accepts a `source` pointing into `analyses/` **or** `exams/` (new `points_into_exams`, same `..` guard). At < 2: today's rules and messages unchanged (the `go_ported` parity tests stay green).
- Analysis events (`folder_type == "analysis"`): at ≥ 2 an optional scalar `kind` must be `prevention` or `specific` when present; a list or another value is a violation. At < 2 `kind` is not checked (unknown keys are already ignored).
- Tests: `urgent` passes at v2, fails at v1; `kind` absent / `prevention` / `specific` / `other`; `exams/labs/x.md` as AI source accepted at v2, rejected at v1; `visits/x.md` and `exams/../x.md` rejected at both.
- Acceptance: `cargo test -p hr-core` green.

### 3A.2 Schema v2 and migration
- Files: `crates/hr-core/src/load.rs` (`SCHEMA_VERSION = 2`), `plan.rs` (comment on the version-only step), `upgrade.rs` (`status` checks `schema_version`), `crates/hr-core/tests/upgrade.rs`, `schema_v1.rs` (the "too new" test already uses `SCHEMA_VERSION + 1`), `app/src-tauri/tests/ops.rs` if a fixture pins the version.
- `status`: read `schema_version` from the manifest already parsed; `needed = !newer && (older method || base outdated || schema_version < SCHEMA_VERSION)`.
- Tests: a v1 installed folder (rewrite `schema_version = 1` in `method.toml`, base files current) → `status.needed`; plan → apply → `schema_version = 2`, no data file created or changed, validator returns no violations; a v2 folder with `urgent` loads in this build. Fixture `crates/hr-core/tests/fixtures/v1` keeps its version and still validates under v1 rules.
- Acceptance: `cargo test --workspace` green.

### 3A.3 Agent rules
- Files: `method/rules/core.md`, `method/rules/profile-lay.md`, `method/locales/pt-BR/format.md`, golden `AGENTS.md` files under `crates/hr-core/tests/golden/`, `docs/specs/2026-12-12-desktop-app-design.md` (§4.3 "Schema v2" subsection).
- `core.md`: new `## Recommendations` section per spec §4.2 (two kinds and file names, sources with organization/title/year and country preference, specialties, web-search privacy, one `actions.csv` row per recommendation with the `Motivo: … Fonte: …` notes, refresh flow with user confirmation, profile respect, summary and **Saving changes**). `## Ingesting a report` and `## Analysis` gain the urgent-finding rule (tell the user now; add an `urgent` `visit` action due today with `source` = exam or analysis). `## Problems and actions` lists `urgent` and the `exams/` source.
- `profile-lay.md`: the critical-value sentence is replaced by a pointer to the general rule (keeps the plain-language instruction).
- `format.md` (pt-BR): `priority` gains `urgent`; analysis frontmatter `kind`; AI `source` may point into `exams/`.
- Regenerate goldens (`UPDATE_GOLDEN=1 cargo test -p hr-core --test method agents_md_golden`) and review the diff line by line: only the new section, the urgent rule, and the lay-profile change, in every variant.
- Acceptance: `cargo test -p hr-core` green.

### 3A.4 Prompts
- Files: `method/locales/pt-BR/prompts.toml`, `crates/hr-core/tests/method.rs` (group/section tests if they count entries).
- Add `recommend_prevention` and `recommend_specific` (group `routine`, `sections = ["Recommendations", "Privacy"]`, with `when`, `before`, `expect` per spec §4.4), after the existing routine entries.
- Acceptance: `cargo test -p hr-core` green (Phase 1 section test: every section exists in `core.md`).

### Phase 3A verification
- Automated: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`.
- **User testing** (`npm run tauri dev` in `app/`):
  1. Open a scaffolded v1 test record → the upgrade alert appears; the preview lists `method.toml` and method files only, no person data; apply → the alert disappears and Settings/validator report no violations.
  2. Create a new record → `.health/method.toml` has `schema_version = 2`.
  3. "Primeiros passos" lists "Recomendações de prevenção" and "Recomendações específicas"; on the v1 record before upgrading they show the outdated-method warning.
  4. Open the upgraded test record with the installed v0.1.1 app → read-only with the "newer app" reason.
  5. (Qualitative, optional) paste `recommend_prevention` into the agent on a test record → it writes `analyses/<date>_prevention.md` with `kind: prevention` and AI actions with `Motivo/Fonte` notes, after approval.
- Completion condition: the user confirms 1–4 (5 if run).
- **Gate:** report and stop. Phase 3B needs explicit authorization.

## Phase 3B — Recommendations tab and urgent alert

**Goal:** R7–R10. **Depends on:** 3A.

### 3B.1 Dashboard data and order
- Files: `app/src-tauri/src/dashboard.rs`, `app/src/lib/api.ts`.
- `TimelineItem.analysis_kind: Option<String>` from the analysis frontmatter `kind` (`None` for other kinds and for analyses without it).
- `priority_rank`: `urgent` 0, `high` 1, `medium` 2, `low` 3, other 4. `open_actions` order becomes overdue, then priority, then due (empty last) — spec §4.3.
- Unit tests: `analysis_kind` read / absent / non-analysis; order urgent > high > medium > low with overdue first and due as tiebreak.
- Acceptance: `cargo test --workspace` green; `npm run check`.

### 3B.2 Recommendations tab
- Files: create `app/src/lib/components/Recommendations.svelte`; modify `Shell.svelte`, `app/src/lib/i18n/pt-BR.ts`.
- Tab "Recomendações" right after "Visão geral". Disclaimer at the top (`recommendations.disclaimer`) and the privacy note (`recommendations.privacy_note`).
- **Urgente** (only with open `urgent` actions): items with source link and the fixed "procure atendimento" guidance.
- **Prevenção e checkup** / **Específicas**: header with the newest analysis of that kind (date, "Abrir análise"), "Desatualizada" when a lab date (lab-results rows or `exams/labs` items) or imaging item is newer than that analysis, or it is older than 12 months from today; a `CopyPrompt` for `recommend_prevention` / `recommend_specific` always shown. Items: open actions whose `source` is any analysis of that kind, newest analysis first. Empty states per spec §4.3 and §6 ("Ainda não há recomendações deste tipo"; "nenhuma recomendação em aberto").
- Item row: action, priority label (`priority.urgent` = "urgente"), due with overdue mark, category, `notes` as written.
- Staleness and grouping are small pure functions in a `.ts` module so they can be type-checked and reasoned about apart from the component.
- Acceptance: `npm run check`, `npm run build`.

### 3B.3 Urgent alert and Overview
- Files: `app/src/lib/alerts.svelte.ts`, `Alerts.svelte` (red `urgent` style), `Shell.svelte`, `Overview.svelte`, `pt-BR.ts`.
- `ORDER` = `read-only, demo, urgent, overdue, upgrade, newer-method, update, backup`; level union gains `urgent`. Alert "N recomendações urgentes" (singular form for 1), not dismissible, action → "Recomendações" tab; shown on every tab while any open urgent action exists, including in the demo.
- Overview shows the `urgent` priority label with the urgent style; its order comes from 3B.1.
- Acceptance: `npm run check`, `npm run build`.

### 3B.4 Demo data
- Files: `method/demo/pt-BR/people/demo/analyses/` (two new analyses), `actions.csv`, `timeline.md`, and the exam the urgent action cites if a new one is needed; `crates/hr-core/tests/method.rs` (the demo-validates-clean test).
- A `kind: prevention` analysis dated before 2026-06-18 (so its block shows "Desatualizada") and a `kind: specific` analysis after it (fresh); AI actions with `Motivo/Fonte` notes in both; one open `urgent` `visit` action citing an `exams/` report. Fictitious only.
- Acceptance: `demo_record_validates_clean` green at v2.

### Phase 3B verification
- Automated: full suite as in 3A.
- **User testing:**
  1. Demo → red "1 recomendação urgente" alert above the others on every tab; clicking it opens "Recomendações".
  2. The tab shows the disclaimer, the urgent block with "procure atendimento", "Prevenção e checkup" marked "Desatualizada", "Específicas" not; each item shows reason and source; "Abrir análise" opens the document; each block's prompt copies.
  3. Overview lists the urgent action first, then high, medium, low (overdue still on top).
  4. A scaffolded record with no recommendations → both blocks show the empty state and the prompt; no urgent block or alert.
  5. In a test record, set the urgent action's `status` to `done` → the alert disappears within a second.
- Completion condition: the user confirms 1–5.
- **Gate:** report and stop. Phase 3C needs explicit authorization.

## Phase 3C — Visit summary

**Goal:** R11–R12. **Depends on:** 3B (urgent order, recommendation dates).

### 3C.1 Print spike (no commit)
- In the dev build on Windows, a throwaway button calls `window.print()` with a test `@media print` rule; confirm the system print dialog opens and the rule applies (print to PDF).
- Linux: if a Linux desktop (or WSL with WSLg) is available, run the same check in a Linux dev build. If not, **stop and ask** the user whether to hide "Imprimir" on Linux (recommended default when unverified, per R12) or to test it later on a Linux machine.
- Record the result in this plan's Verification status. No capability change is expected; if one is needed, stop and ask (R13).

### 3C.2 Summary view
- Files: create `app/src/lib/components/ConsultSummary.svelte` and a small `app/src/lib/summary.ts` (data shaping and the Markdown text); modify `Overview.svelte` (button "Resumo para consulta"), `Shell.svelte` (shows the summary in place of the tab, "Voltar"), `pt-BR.ts`.
- Sections per spec §4.5: header (name, today's date); **Medicamentos** and **Alergias e vacinas** from `04-medications.md` / `05-allergies-vaccines.md` via `readDocument` + `Markdown` (front matter stripped, headings demoted, "—" when missing); **Problemas ativos e achados em acompanhamento**; **Exames alterados (últimos 12 meses)** — per analyte with a flagged row in the window, its latest flagged value, unit, reference, date; **Últimas medidas** — latest value per metric; **Pendências** (open actions in the 3B order) and the newest recommendation analyses' dates when present; footer disclaimer.
- Acceptance: `npm run check`, `npm run build`.

### 3C.3 Print and copy
- Files: `ConsultSummary.svelte`, the global stylesheet location used by the app (or a `<style>` with `:global` print rules), `CopyPrompt.svelte` or a shared clipboard helper extracted from it.
- "Imprimir" → `window.print()`; `@media print` hides nav, alerts, footer, buttons and everything but the summary; black on white; page breaks avoided inside sections. Shown on every platform (user decision 2026-12-14).
- "Copiar como texto" → Markdown from `summary.ts` written with the existing clipboard permission; a short "Copiado" confirmation.
- Acceptance: `npm run check`, `npm run build`; `capabilities/default.json`, `tauri.conf.json`, and the Cargo/npm dependency lists unchanged (R13).

### Phase 3C verification
- Automated: full suite.
- **User testing:**
  1. Demo → Visão geral → "Resumo para consulta": every section filled; abnormal labs only from the last 12 months; urgent action first in Pendências.
  2. "Imprimir" → the system dialog's preview shows only the summary, black on white; print to PDF works.
  3. "Copiar como texto" → paste into a text editor: readable Markdown with the same content.
  4. A scaffolded record with empty `04`/`05` and no labs → sections show "—" or their empty text, no errors.
- Completion condition: the user confirms 1–4.
- **Gate:** report and stop. Phase 3 is complete; merging `feat/roadmap` into `main` (Phases 1–3 together) and any release are separate explicit requests.

## Wrap-up after the Phase 3 validation (on request)

- Sync `ROADMAP.md` (Phase 3 implemented and validated; plan link) and this plan's execution state; `tjm-memoria` if the project docs need it.
- When the user asks: PR or merge `feat/roadmap` → `main`, CI green on windows-latest and ubuntu-latest. A release (version bump, tag, publish) is its own request; note that folders upgraded to schema v2 open read-only in v0.1.1, so users should update the app before upgrading records on several machines.

## Test plan (summary)

| Command | Expected |
|---------|----------|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | green, including the new v1/v2 validator tests, the schema-aware upgrade test, `dashboard` `analysis_kind` and order tests, golden `AGENTS.md`, prompt-section and demo tests; `go_ported` unchanged |
| `npm run check` (in `app/`) | 0 errors, 0 warnings |
| `npm run build` (in `app/`) | succeeds |
| CI on push (when the user pushes) | green on windows-latest and ubuntu-latest |

## Risks and safeguards

- **v1 rules change by accident (Go-parity messages).** Safeguard: v2 rules gated on `schema_version >= 2`; `go_ported` and v1 tests unchanged.
- **A v1 folder is never offered the migration.** Safeguard: the schema check in `upgrade::status` and its test.
- **Mixed-version machines.** An old app opens a v2 folder read-only (existing behavior); flagged for the release notes, not a code change.
- **Golden churn hides an unintended rule change.** Safeguard: line-by-line golden review in 3A.3.
- **Overview order change surprises existing users.** Accepted by the spec (§4.3); covered by a unit test and user test 3B.3.
- **Printing differs per WebView.** Safeguard: 3C.1 spike before building; copy as text always available.
- **Medical wording.** Safeguard: fixed disclaimer and "procure atendimento" texts in the catalog; the app never states a diagnosis.
