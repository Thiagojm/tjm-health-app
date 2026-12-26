# Roadmap Phase 3 — Recommendations and Visit Summary — Design

- Date: 2026-12-13
- Status: approved by the user 2026-12-13
- Source: `ROADMAP.md` items 4 and 7 (the item 4 layout was approved by the user on 2026-12-13)
- Depends on: [Phase 1](2026-12-13-roadmap-phase1-design.md) (text catalog, alerts area, prompt catalog, outdated-method warning) and [Phase 2](2026-12-13-roadmap-phase2-design.md) (alert order with `demo`, demo data)
- Base design: [`2026-12-12-desktop-app-design.md`](2026-12-12-desktop-app-design.md) (§4.3 data format, §4.6 migrations)
- Implementation plan: written just before this phase starts
- Partly superseded 2026-12-26 by [readable recommendations](2026-12-26-readable-recommendations-design.md) §4.6: the notes format in §4.2 and the one-block-per-kind layout in §4.3

## 1. Context and problem

Confirmed current behavior:

- The analysis prompt writes `people/<id>/analyses/YYYY-MM-DD_<topic>.md` (frontmatter `type, date, title`, optional `scope` list and `generated_by`) and mirrors every suggestion into `actions.csv` with `origin = ai`, `status = open`, and `source` pointing into `analyses/` (enforced by `validate.rs`).
- `actions.csv` columns: `id, created, action, category, priority, due, status, origin, source, problem_id, notes`; `priority` ∈ `high, medium, low` (`validate.rs`, line ~504).
- `ActionView` (dashboard) carries `priority, due, overdue, origin, source, notes`; the Overview lists open actions.
- Only the lay profile tells the agent to warn immediately about a critical value (`method/rules/profile-lay.md`); nothing records urgency in the files.
- `SCHEMA_VERSION = 1` (`crates/hr-core/src/load.rs`); a folder with a higher version is opened read-only. Data migrations are explicit steps in `plan.rs` (only `0 → 1` exists).
- The information a clinician needs at a visit (medications, allergies, active problems, abnormal results, latest measurements, open actions) is spread across tabs and Markdown files.

## 2. Goals and non-goals

### Goals

1. A "Recomendações" tab with three blocks: **Urgente** (only when there is something), **Prevenção e checkup**, **Específicas**; each with its date, staleness, the reason and source of each item, and a copy prompt to refresh it.
2. Urgency recorded in the files by the agent (any profile) and shown as the top alert.
3. Schema v2: `priority = urgent`, analysis `kind`, and AI actions sourced from exams; migration `1 → 2` with no data change.
4. A printable visit summary, with a copy-as-text alternative.

### Non-goals

- Any analysis, search, or decision made by the app (the agent does it when the user pastes a prompt).
- Real-time or background alerts; OS notifications.
- Guaranteeing that the agent searched the web (the app shows what it wrote).
- A separate "generic" block (merged into "Prevenção e checkup" by user decision).
- Saving the visit summary to a file (no new write).
- A legal review gate (user decision: does not block this phase).

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | Schema v2 accepts `priority = urgent` in `actions.csv`. | Validator: `urgent` passes at v2; at v1 it is still rejected. |
| R2 | Schema v2 accepts an optional analysis frontmatter `kind` ∈ `prevention`, `specific`; any other value is a violation. | Validator tests for absent, valid, and invalid `kind`. |
| R3 | Schema v2 allows `origin = ai` with `source` pointing into `analyses/` **or** `exams/`. | Validator tests: `exams/labs/x.md` accepted at v2, rejected at v1; other paths rejected. |
| R4 | Migration `1 → 2` changes only `schema_version` in `.health/method.toml`, through the existing upgrade preview. | A v1 fixture upgraded shows only `method.toml` (plus method files) in the plan; after apply, `schema_version = 2`, validator exit 0. An app built before this phase opens the v2 folder read-only. |
| R5 | `AGENTS.md` gains a `## Recommendations` section and urgent-finding rules for every profile (§4.2). | Golden files show the section in all variants; the lay-only critical-value rule is generalized. |
| R6 | Two new prompts: `recommend_prevention`, `recommend_specific` (group `routine`, sections `Recommendations`, `Privacy`). | Catalog shows them; Phase 1 section test passes. |
| R7 | The tab shows the three blocks per §4.3, each item with action, priority, due (overdue marked), category, and the reason/source text from `notes`. | Demo data (extended) shows all three blocks populated. |
| R8 | Each recommendation block shows its last update date and "Desatualizada" when a lab or imaging report is newer than that analysis or the analysis is older than 12 months; it always offers its refresh prompt. | Fixture with a lab after the prevention analysis → "Desatualizada". |
| R9 | Open urgent actions produce a non-dismissible `urgent` alert (placed after `demo`) linking to the tab; the Overview lists urgent first. | Fixture with one open urgent action → alert visible on every tab; Overview order urgent > high > medium > low. |
| R10 | The tab carries a fixed AI/medical disclaimer and, in the urgent block, "procure atendimento" guidance. | Text present. |
| R11 | "Resumo para consulta" (Overview button) shows a summary per §4.5 with "Imprimir" and "Copiar como texto". | On Windows, "Imprimir" opens the system print dialog with only the summary (no nav, alerts, footer); "Copiar como texto" puts a Markdown version on the clipboard. |
| R12 | If printing does not work on Linux (spike), "Imprimir" is hidden on Linux and "Copiar como texto" remains. Amended 2026-12-14 by the user: "Imprimir" is shown on every platform, Linux included. | Recorded in the plan's spike step. |
| R13 | No new capability, plugin, dependency, or network host. | Diff review. |

## 4. Chosen approach

### 4.1 Schema v2

- `SCHEMA_VERSION = 2`. `validate.rs` takes the folder's schema version into account for the three v2 rules (R1–R3); at v1 the old rules apply unchanged.
- Migration `1 → 2` in `plan.rs`: rewrites `schema_version` in `.health/method.toml`; no other file. It runs inside the normal upgrade plan (preview, backup, validate, git commit of changed paths).
- New records are created at v2. `format.md` (pt-BR) and base spec §4.3 document the v2 additions; base spec §4.3 gets a "Schema v2" subsection.

### 4.2 Agent rules (`method/rules/core.md` and profiles)

- **`## Recommendations`** (new):
  - Two kinds, each written as an analysis with `kind`: `prevention` (age, sex, history → screening, vaccines, check-up) in `analyses/YYYY-MM-DD_prevention.md`; `specific` (problems, past and family history, exams → follow-up by specialty) in `analyses/YYYY-MM-DD_specific.md`.
  - Sources: current official guidelines and medical-society statements, each cited with organization, title, and year; prefer guidelines of the record's country (`country` in config), then international ones; never cite a source without a date.
  - Specialties: the main ones for age and sex, plus those tied to `problems.csv` and to past and family history.
  - Web search: if available, use it; send only age, sex, and conditions in queries, never names, documents, or the full history. If not available, say so in the analysis's sources section.
  - Every recommendation becomes an `actions.csv` row: `origin = ai`, `source` = the analysis file, `status = open`, `category` as usual, `notes` = `Motivo: <data from the record>. Fonte: <guideline, year>.`
  - On refresh: list the open AI actions of the previous analysis of the same kind, propose which to keep, update, or dismiss, and change `status` only after the user confirms (existing rule).
  - Respect the profile (lay: plain language, never suggest changing medication).
  - Show the summary and follow **Saving changes**.
- **Urgent findings** (in `Ingesting a report` and `Analysis`, all profiles): when a report marks a critical value or a finding that needs prompt care, (1) tell the user immediately in the chat, in plain words, to seek care; (2) add an action with `priority = urgent`, `category = visit`, `due` = today, `origin = ai`, `source` = the exam or analysis file, `notes` = the finding and the report's wording. The lay profile's existing critical-value sentence is replaced by this general rule.

### 4.3 Recommendations tab

- Backend: `TimelineItem` for analyses gains `analysis_kind: Option<String>` (from frontmatter). `PersonData` is otherwise unchanged; the tab derives everything from `analyses`, `actions`, and `timeline`.
- `Recommendations.svelte`, tab "Recomendações" after "Visão geral":
  - **Urgente** (shown only with open urgent actions): the actions, each with its source link, plus the fixed guidance text.
  - **Prevenção e checkup** and **Específicas**: header with the newest analysis of that kind (date, "Abrir análise"), staleness (R8), and a `CopyPrompt` for its refresh prompt; below, open actions whose `source` is any analysis of that kind, newest analysis first. Empty state: "Ainda não há recomendações deste tipo" plus the prompt.
  - Item row: action, priority label, due (overdue marked), category, `notes`.
  - Fixed disclaimer at the top (catalog key `recommendations.disclaimer`): AI-generated from guidelines, may contain errors, does not replace medical evaluation; in an emergency, seek care.
- Alerts: new `urgent` alert (level `urgent`, red style, not dismissible): "N recomendações urgentes" → tab. Order becomes `read-only, demo, urgent, overdue, upgrade, newer-method, update, backup`.
- Labels: `priority.urgent` = "urgente". Overview sorts open actions by overdue, then priority (urgent first), then due — extending `dashboard.rs`'s existing sort.
- Demo data (Phase 2) gains a prevention analysis, a specific analysis, and one urgent action so the tab and alert show in the demo.

### 4.4 Prompts

- `recommend_prevention` and `recommend_specific` follow the Phase 1 format (`when`, `before`, `expect`, `sections = ["Recommendations", "Privacy"]`). The texts tell the agent to follow `Recommendations`, search current sources, cite organization and year, keep personal data out of searches, show the summary, and wait for approval.

### 4.5 Visit summary

- `ConsultSummary.svelte`, opened from an Overview button "Resumo para consulta", rendered from data already loaded plus two documents:
  - header: person name, generation date;
  - **Medicamentos** and **Alergias e vacinas**: `04-medications.md` and `05-allergies-vaccines.md` rendered with the existing `Markdown` component (front matter and headings demoted);
  - **Problemas ativos e achados em acompanhamento** (`problems`);
  - **Exames alterados (últimos 12 meses)**: for each analyte with a flagged point in the last 12 months, the latest flagged value, unit, reference, date;
  - **Últimas medidas**: latest value per metric;
  - **Pendências** (open actions, urgent and overdue first) and, when present, the newest recommendation analyses' dates;
  - footer: the disclaimer.
- "Imprimir" calls `window.print()`; a print stylesheet hides everything except the summary (nav, alerts, footer, buttons) and uses black text on white. "Copiar como texto" builds Markdown from the same data and writes it with the existing clipboard permission.
- Linux printing is verified by a spike before building the view (R12).

## 5. Alternatives considered

- **Reuse `scope` to mark the block:** `scope` already means "areas covered"; overloading it mixes meanings. Rejected for `kind`.
- **Keep schema v1:** an old validator would flag `urgent` and the agent might "fix" it. Rejected by the user.
- **Four tabs as originally asked:** generic and check-up overlap; urgent works better as an alert. Changed with the user's approval on 2026-12-13.
- **Urgency only in the chat:** invisible once the conversation ends. Rejected.
- **Save the summary as PDF/HTML:** new write path outside the root. Rejected; print-to-PDF covers it where printing works.

## 6. Failure and edge cases

- A folder at v1 opened by this build: the upgrade alert offers the migration; until applied, the tab works with whatever exists (no `kind` → no block items; `urgent` cannot exist yet). The catalog shows the outdated-method warning for the new prompts.
- Analyses with `kind` but no matching actions → block shows the date and "nenhuma recomendação em aberto".
- An urgent action closed by the user (via the agent) → alert disappears on the next load.
- Several analyses of the same kind → newest defines date and staleness; items from all of them are listed.
- `notes` without the `Motivo/Fonte` structure (older data) → shown as is.
- Person files `04`/`05` missing → section shows "—".
- Printing unavailable → only copy.

## 7. Cross-cutting concerns

- **Compatibility:** first real schema migration; older apps open v2 folders read-only (existing behavior). Validator sidecar ships with the app and is always replaced (base spec §4.6).
- **Privacy:** web-search content limited by the prompt and rules; the app cannot enforce it, and the Privacy notice text in the catalog says so (`recommendations.privacy_note`).
- **Safety and wording:** "urgente" items always carry "procure atendimento"; the app never states a diagnosis. The legal review of base spec §4.9 remains a project-wide open item, not a gate.
- **Network:** none added.

## 8. Validation strategy

| Req | Method |
|-----|--------|
| R1–R3 | `validate.rs` unit tests per schema version. |
| R4 | `hr-core` upgrade test: v1 fixture → plan → apply → v2, validator clean; manual: open a v2 folder with a v0.1.1 build → read-only. |
| R5–R6 | Golden `AGENTS.md` diffs; Phase 1 section test. |
| R7–R10 | `dashboard` tests for `analysis_kind` and sort order; user checks with demo data. |
| R11–R12 | Spike on Linux and Windows; user prints and copies. |
| R13 | Diff review. |
| All | Standard suite (`cargo fmt`, `clippy`, `cargo test --workspace`, `npm run check`, `npm run build`). |

## 9. Decisions and assumptions

### Resolved (user, 2026-12-13)

- One tab with three blocks; generic and check-up merged; urgent as block and alert.
- Reason and source on each item; only the profile goes into web searches.
- Schema bump to v2 with a version-only migration.
- The pending legal review does not block this phase.

### Implementer-chosen (open to objection at spec review)

- `kind` values `prevention`, `specific`; file names `YYYY-MM-DD_prevention.md`, `YYYY-MM-DD_specific.md`.
- AI actions may cite `exams/` (needed for urgent findings during import).
- Staleness: newer lab or imaging, or 12 months.
- `notes` format `Motivo: … Fonte: …`.
- Visit summary contents and 12-month window for abnormal labs.
