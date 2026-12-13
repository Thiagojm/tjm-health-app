# Roadmap Phase 2 — First Experience: Onboarding, Add Person, Demo, Imaging — Design

- Date: 2026-12-13
- Status: approved by the user 2026-12-13; amended 2026-12-13 after a review against the Phase 1 code (§10, approved 2026-12-13)
- Source: `ROADMAP.md` items 3, 10, and 5 (item 8 moved to Phase 1)
- Depends on: [Phase 1](2026-12-13-roadmap-phase1-design.md) (text catalog `t()`, alerts area, prompt catalog with `CopyPrompt`, `seen_prompts`)
- Base design: [`2026-12-12-desktop-app-design.md`](2026-12-12-desktop-app-design.md)
- Implementation plan: [`2026-12-13-roadmap-phase2-plan.md`](../plans/2026-12-13-roadmap-phase2-plan.md)

## 1. Context and problem

Confirmed current behavior (`feat/roadmap` at `dc466ac`: `main` at `0ee9523` plus Phase 1 as implemented):

- `CreateWizard.svelte` has 5 steps: location and folder name; first person (name and a technical "Id" field); language and country (disabled selects) and profile; git (with `IdentityFields` when git has no identity); summary. It ends on the install report with an "Abrir o registro" button.
- After opening, `Shell.svelte` jumps to "Primeiros passos" only when the person has no timeline, labs, or actions. Nothing tracks progress through the first interview, imports, and analysis.
- "Adicionar pessoa" exists only in `Settings.svelte` (name + id → `planAddPerson` → automatic apply or preview).
- There is no way to see the app with data before entering one's own.
- Imaging reports exist as `people/<id>/exams/imaging/YYYY-MM-DD_<modality>-<region>.md` (template `templates/imaging.md`: Técnica, Achados principais, Conclusão, Medidas relevantes, Comparação com exame anterior) and appear only in the Timeline with the "imagem" kind. `dashboard.rs` `TimelineItem` carries `date, kind, title, path, attachments, from_timeline`.
- Phase 1 as built: `FirstSteps.svelte` shows the agent guide, then the catalog in groups `start`, `routine`, `maintenance` (`prompts.toml`, the test in `tests/method.rs` lists the groups); every prompt never copied shows "Novo" and puts a dot on the "Primeiros passos" tab (`promptsPending` in `Shell`); copying stores the hash in the global `AppState.seen_prompts`. Alerts use the `ORDER` list in `app/src/lib/alerts.svelte.ts`; the backup alert shows only when the person has data.
- `RecordInfo.read_only` is computed by `ops::record_info` from the folder and only disables UI controls; the write commands (`copy_to_inbox`, `plan_*`, `apply_plan`, `backup_record`) do not check it.
- `include_dir!` embeds the whole `method/` folder; generation reads only `rules/`, `root/`, `reference/`, and `locales/`, so a new `method/demo/` folder is embedded but not installed.
- `METHOD_VERSION` is the `hr-core` crate version (0.1.0, app 0.1.1). A change to `AGENTS.md` without a bump reaches existing records only as a regeneration with `from == to` ("settings changed" alert), and the prompts-page outdated warning (which needs `from != to`) does not show.
- The test fixture `crates/hr-core/tests/fixtures/v1/` is not a complete record: it has `.health/method.toml` and `people/ana/` but no generated `AGENTS.md`, `templates/`, or validator. Opening it would trigger an upgrade plan.

## 2. Goals and non-goals

### Goals

1. A create flow with fewer technical decisions and a short explanation on every field.
2. An onboarding checklist per person that guides the first interview (one prompt per block), the first import, and the first analysis, with progress read from the files.
3. "Adicionar pessoa" next to the person selector, using the same person form and leading into the same onboarding.
4. A demo mode with a fictitious person, read-only, reachable from Home.
5. An "Imagem" tab listing imaging reports with their conclusion, the original files, and a side-by-side comparison with the previous report of the same exam.

### Non-goals

- Changing the data format, `schema_version`, or validator (imaging stays schema-free; see §4.5).
- English demo data or English UI (Phase 4).
- Editing or deleting a person, renaming the record, moving the folder.
- Detecting that the user opened the folder in an agent (the app cannot know; that step is checked by the user).
- Tooltips on hover: tips are click-to-open text, for touch and keyboard use.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | The create flow has 4 steps: location, person, profile, summary. Id, git, and the git identity live under "Opções avançadas" on the summary step. | Creating a record needs no input beyond location, name, and profile; the advanced panel shows id (pre-filled from the name), git, and identity when needed. |
| R2 | The location step pre-fills Documents as parent and shows the tree that will be created. | Opening the wizard shows the Documents path and a short tree (`<pasta>/`, `people/<id>/`, `inbox/`, `AGENTS.md`). |
| R3 | git defaults to on only when git is installed **and** has an identity; otherwise off. | On a machine without git identity, the default is off and no identity fields appear until the user turns git on. |
| R4 | Every field of the create flow and of the person form has a `Tip` ("?") that toggles a one- or two-sentence explanation. | The fields are: location, folder name, sync warning, person name, person id, profile, git, git identity. Each shows a "?" and its text toggles on click and with Enter/Space. |
| R5 | After a clean install (no warnings and no violations in the report), the record opens directly on the onboarding; otherwise the report is shown first. | Fresh create → record opens on "Primeiros passos" with the checklist. |
| R6 | The onboarding checklist has 4 steps, each with status from the files or the user. | See §4.2 table; with the demo-like data each step shows done; on a new record only step 1 can be checked by hand. |
| R7 | The interview step shows 5 block prompts; each block is marked done when its file(s) differ from the person skeleton. | Edit `02-past-history.md` → that block shows done within a second (file watcher). |
| R8 | The onboarding opens automatically on record open while it is neither complete nor dismissed for that person; "Dispensar" and completion stop it; the tab stays available. | Dismiss → reopen record → opens on Overview. |
| R9 | "Adicionar pessoa" is a button next to the person selector (also when there is one person); it opens the person form; on success the new person is selected and its onboarding opens. | Add "Bruno" → selector shows Bruno selected; checklist visible. Settings no longer has the add-person form. |
| R10 | "Ver demonstração" on Home opens a fictitious record read-only, with a non-dismissible "demo" alert containing "Criar meu registro". | Demo shows charts, timeline, imaging, an analysis, an overdue action; copy-to-inbox, settings changes, backup, and upgrade are disabled; "Criar meu registro" closes the demo and opens the create wizard. |
| R11 | The demo never appears in recent folders, leaves no files after closing or on next start, and triggers no upgrade plan. | After closing, the temp folder is gone; recent list unchanged; no upgrade alert in the demo. |
| R12 | The "Imagem" tab lists imaging documents newest first with date, title, an excerpt of the conclusion, and attachment links. | Fixture with 2 reports: both listed with conclusion text. |
| R13 | A report whose exam slug matches an earlier report offers "Comparar com <date>", which shows both documents side by side. | Two `*_us-abdomen.md` files → newer one offers comparison; side-by-side view shows both. |
| R14 | No new capability, plugin, network host, or dependency. | `capabilities/default.json`, `tauri.conf.json`, and `Cargo.toml` dependency lists unchanged (the demo data is embedded with the existing `include_dir`). |

## 4. Chosen approach

### 4.1 Create flow and tips

- `Tip.svelte`: a "?" button (`aria-expanded`) that toggles a muted paragraph below the field. Texts in the catalog under `tip.*`.
- `PersonForm.svelte`: name field, "Opções avançadas" disclosure with the id (auto from `api.suggestId` until edited, same validation as today). Used by the create flow and add person.
- `CreateWizard.svelte` becomes 4 steps:
  1. **Onde guardar:** parent pre-filled with the OS Documents folder (`@tauri-apps/api/path` `documentDir()`), "Escolher outro local…", folder name, the computed path, the tree preview, the sync-folder warning (with tip), adopt/open/other-folder messages as today.
  2. **Pessoa:** `PersonForm`.
  3. **Perfil:** the two profiles as radio cards with one-line explanations (tip for the lay rule on medications). The disabled language/country selects are removed until Phase 4.
  4. **Resumo:** the choices, plus "Opções avançadas": git checkbox (default per R3) and `IdentityFields` when git is on and identity is missing.
- After `installRecord`: if `report.warnings` and `report.violations` are empty, call `onopen(path)` with a flag that opens the onboarding; otherwise show `ReportView` and then open.

### 4.2 Onboarding checklist

The "Primeiros passos" tab shows, above the Phase 1 agent guide and catalog, a checklist for the selected person:

| Step | Shows | Done when |
|------|-------|-----------|
| 1. Abrir esta pasta no agente | Guide (Claude Desktop → Code → this folder; other agents read `AGENTS.md`), "Abrir pasta" | The user ticks "Feito" (stored per root + person). |
| 2. Entrevista | 5 block prompts (below), each with a done mark | Every block is done. |
| 3. Exames antigos | "Coloque os laudos na Inbox" (link to the Inbox tab) and `CopyPrompt` for `import_inbox` | `lab-results.csv` has at least one row, or any document exists under `exams/`. |
| 4. Primeira análise | `CopyPrompt` for `analysis` | At least one file in `analyses/`. |

- **Interview blocks** (new prompts, group `interview`, sections `Interview`; shown only in step 2 of the checklist, not in the grouped catalog below it, and not counted for the tab dot, so existing users get no new "Novo" nag; each block still shows its own "Novo" badge in the checklist): `interview_personal` (→ `01-personal-data.md`), `interview_history` (→ `02-past-history.md`), `interview_family` (→ `03-family-history.md`), `interview_medications` (→ `04-medications.md`, `05-allergies-vaccines.md`), `interview_habits` (→ `06-habits.md`, `07-measurements.md`). A block is done when every one of its files differs (after normalizing line endings and trailing whitespace) from `templates/person/<same file>` in the record. Phase 1's `interview` and `interview_resume` stay in the catalog for users who prefer one conversation. The `Interview` section of `AGENTS.md` gains one sentence: when asked for a single block, do only that block.
- **Backend:** `dashboard::load_person` adds `onboarding: Onboarding { blocks: [bool; 5] by key, has_exams: bool, has_analysis: bool }` to `PersonData`. Skeleton comparison reads `templates/person/` through the existing root-confined reads; a missing template counts the block as done when the person file exists and is non-empty (adopted folders).
- **State:** `AppState.onboarding: BTreeMap<String /* canonical root */, BTreeMap<String /* person */, OnboardingState { agent_done: bool, dismissed: bool }>>`, set by a new command `set_onboarding(person, agent_done?, dismissed?)` and returned in `RecordInfo`.
- **Demo:** the checklist treats step 1 as done, never auto-opens, hides "Dispensar", and `set_onboarding` is refused (§4.4).
- **Auto-open rule** (replaces the "no data" rule in `Shell`): on record open and on person change, open "Primeiros passos" when the checklist is not complete and not dismissed. "Dispensar" is shown at the top of the checklist; completion shows a short "Prontuário inicial pronto" message once, then the checklist collapses to a one-line summary.

### 4.3 Add person

- A "+ Pessoa" button next to the selector in the `Shell` header opens a panel with `PersonForm`. Submit runs the existing `planAddPerson` → automatic apply or `PlanPreview`, reusing the logic now in `Settings.svelte` (moved into a shared helper `runPlan` in `app/src/lib/plan.svelte.ts`).
- On success: refresh `RecordInfo`, select the new person, open its onboarding.
- Hidden when the record is read-only or the demo.
- `Settings.svelte` loses the add-person block and keeps profile and git.

### 4.4 Demo mode

- **Data:** `method/demo/pt-BR/people/demo/…` — a dedicated fictitious person ("Ana Demonstração"), seeded from the `v1/ana` fixture and extended so every screen has content: the person files `00-clinical-summary.md`–`07-measurements.md` filled (so every interview block and the checklist show done), labs on at least 3 dates with abnormal values, measurements, one visit, two `us-abdomen` imaging reports (for the comparison), an analysis, open actions including one overdue relative to any date (a `due` in the past fixed at 2026-01), a problem and a finding, attachments as tiny placeholder PDFs. Kept separate from test fixtures so tests and demo evolve independently; a test validates it.
- **Open:** new command `open_demo`:
  1. creates `<OS temp>/tjm-health-demo-<random>/`;
  2. calls `method::write_new_record` with a config (language pt-BR, profile lay, git off, person `demo`/"Ana Demonstração") so `AGENTS.md`, templates, validator, and `.health/` match this build (no upgrade plan);
  3. copies the embedded demo person over `people/demo/`;
  4. opens it as a record in **demo mode**: `SessionState.demo = true`, `RecordInfo.demo = true`, `read_only = true` with no `read_only_reason`. Not added to recent folders.
- **Writes refused:** while `SessionState.demo` is set, the write commands (`copy_to_inbox`, `plan_add_person`, `plan_settings`, `plan_upgrade`, `apply_plan`, `backup_record`, `set_onboarding`) return an error, so the demo stays read-only even if a UI control is missed. Copying a prompt in the demo copies the text but does not call `mark_prompt_seen` (the badges belong to the user's own records).
- **Close / cleanup:** closing the record deletes the temp folder; at startup, the app deletes leftover `tjm-health-demo-*` folders in the OS temp dir (crash recovery). Deletion is limited to folders matching that prefix directly under the temp dir.
- **UI:** the Phase 1 alerts area gets a `demo` alert (info, not dismissible): "Demonstração com dados fictícios." with "Criar meu registro" (closes the demo, opens `CreateWizard`). The read-only alert is suppressed in demo mode (the demo alert explains it). Backup reminder and overdue alert follow the normal rules except backup, which is off in demo.
- **Alert order** (amends Phase 1 §4.2; the `ORDER` list in `alerts.svelte.ts`): `read-only, demo, overdue, upgrade, newer-method, update, backup`. Phase 3 inserts `urgent` after `demo`.

### 4.5 Imaging tab

- **Data (backend):** `dashboard::load_person` adds `imaging: Vec<ImagingItem>` to `PersonData`, built from documents under `exams/imaging/*.md` (the timeline items of kind `imaging` with a path):
  - `date, title, path, attachments` (as in `TimelineItem`);
  - `exam`: the file stem after `YYYY-MM-DD_` (for example `us-abdomen`), lower-cased;
  - `conclusion`: the text of the section whose heading matches the record language's conclusion heading (`Conclusão` for pt-BR; Phase 4 adds `Conclusion`), with blockquote markers and Markdown emphasis stripped, collapsed to one paragraph, truncated at 300 characters on a word boundary; empty when absent or `—`;
  - `previous`: the path of the newest earlier item with the same `exam`, if any.
- **UI:** `Imaging.svelte`, tab "Imagem" between "Exames" and "Medidas". A list newest first: date, title, conclusion excerpt, attachment links (existing `open_attachment`), "Abrir laudo" (existing `DocumentView`), and "Comparar com <date>" when `previous` is set. A filter select by `exam` appears when there are 2 or more distinct exams.
- **Comparison view:** `CompareView.svelte` shows the two documents side by side (newer left) using the existing `Markdown` component and `read_document`; stacked vertically below 900 px width. Back returns to the list.
- **Agent rule:** the `Ingesting a report` section gains one sentence: for imaging, name the file `YYYY-MM-DD_<modality>-<region>.md` with the same `<modality>-<region>` used for earlier reports of the same exam (this makes comparison reliable without a schema field).

## 5. Alternatives considered

- **`modality`/`region` frontmatter fields:** reliable filtering but a validator rule and method change; the filename convention already exists in `AGENTS.md` and covers comparison. Rejected for now; revisit if users report mismatches.
- **Demo from the test fixture directly:** incomplete record, upgrade prompt, couples tests to marketing data. Rejected.
- **Demo as an in-memory dataset (no folder):** would need a second data path through the dashboard. Rejected; the temp folder reuses everything.
- **Single interview prompt:** rejected by the user in favor of one prompt per block.
- **Onboarding as a separate full-screen wizard:** duplicates the catalog and hides the dashboard; the checklist in the existing tab is enough.

## 6. Failure and edge cases

- Documents folder unavailable → parent empty, "Escolher local…" required (today's behavior).
- Temp folder creation or demo install fails → error on Home; partial folder removed.
- Demo open while another record is open → not possible (Home only).
- Skeleton changed by a method upgrade after the user filled a file → comparison still "differs" → done (correct). A user who filled a file and later reverted it to the skeleton → not done (correct).
- Person added via the agent (not the app) → onboarding applies to it like any person.
- Imaging file without a conclusion section → empty excerpt; still listed. Two reports on the same date with the same exam → order by path; the earlier path is the other's `previous`.
- Imaging documents referenced only in `timeline.md` (no `.md`) → not listed (no document to show).
- `AppState` entries for deleted folders or persons → ignored.

## 7. Cross-cutting concerns

- **Security:** demo writes only under the OS temp dir with the fixed prefix; cleanup only deletes matching folders directly under it. No other new writes; base spec §4.8 gains "demo record in the OS temp dir".
- **Privacy:** demo data is fictitious; no network.
- **Compatibility:** no data-format change. `AGENTS.md` gains two sentences (interview block, imaging file naming). Without a `METHOD_VERSION` bump, existing 0.1.0 records get them through the "settings changed" regeneration (`from == to`) and the catalog's outdated-method warning does not show (the Phase 1 gap); the block prompts still work on an old `AGENTS.md`, since its Interview section already lists the blocks. A method version bump stays a user decision, outside this phase.
- **Performance:** skeleton comparison reads at most 7 small files per person per load.

## 8. Validation strategy

| Req | Method |
|-----|--------|
| R1–R5 | User walkthrough of the create flow on a machine with and without git identity. |
| R6–R8 | `dashboard` unit tests for `Onboarding` (skeleton equal/different, missing template, exams, analysis); `AppState` round trip; user checks auto-open and dismissal. |
| R9 | User adds a person; existing `ops` add-person tests still pass. |
| R10–R11 | Unit test: demo data validates with `hr-core` (zero violations) after being placed in a generated record; unit test of cleanup prefix matching; user opens/closes demo and checks temp dir and recents. |
| R12–R13 | `dashboard` unit tests for `ImagingItem` (exam slug, conclusion extraction and truncation, previous); user checks the tab and comparison with the demo. |
| R14 | Diff review. |
| All | `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`. |

## 9. Decisions and assumptions

### Resolved (user, 2026-12-13)

- Interview: one prompt per block (5 new prompts); Phase 1's single-conversation prompts remain.
- Specs for phases 2–4 now; each implementation plan is written just before its phase.

### Implementer-chosen (open to objection at spec review)

- Create flow order and the "Opções avançadas" placement on the summary step.
- git default rule (R3).
- Imaging comparison by filename slug, no schema field.
- Demo person id `demo`, name "Ana Demonstração", data under `method/demo/pt-BR/`.
- Auto-open replaces the "no data" rule.

### Assumptions

- `documentDir()` is available through the existing `@tauri-apps/api` without a new permission: it uses `plugin:path|resolve_directory`, which `core:default` (in `capabilities/default.json`) allows, and `CreateWizard` already calls `join` from the same module. To be confirmed at runtime in the plan's first step; fallback: no pre-filled parent.

## 10. Amendments after review against the Phase 1 code (2026-12-13, approved by the user 2026-12-13)

1. §1 updated to the code as built (prompt badges and tab dot, alert `ORDER`, `read_only` enforced only in the UI, `method/` embedding, `METHOD_VERSION` gap).
2. The interview block prompts live only in the checklist and do not count for the tab dot (§4.2).
3. Demo: filled person files 00–07; onboarding step 1 counted as done, no auto-open, no "Dispensar" (§4.2, §4.4).
4. Demo: the backend refuses every write command, and prompt copies do not mark prompts as seen (§4.4).
5. R4 names the fields that get a tip.
6. `AGENTS.md` changes ship without a method version bump unless the user decides otherwise (§7).

