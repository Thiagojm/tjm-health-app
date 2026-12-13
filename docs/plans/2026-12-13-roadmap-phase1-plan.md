# Roadmap Phase 1 — Implementation Plan

Spec: [`docs/specs/2026-12-13-roadmap-phase1-design.md`](../specs/2026-12-13-roadmap-phase1-design.md) (approved 2026-12-13). Requirement ids (R1–R17) refer to its §3.

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-13. Phase 1A authorized 2026-12-13 ("Implementar 1A aqui"); Phase 1B authorized 2026-12-13 ("Sim, siga para 1B"); Phase 1C authorized 2026-12-13 ("passe para a próxima fase"). |
| Authorized phase | 1C |
| Completed phases | 1A committed (`18e53fc`). 1B committed (`6c53b23`) after an agent walkthrough in the dev build; per-record dismissal committed (`8d30b22`). 1C committed (`309ace8`); an Overview fix found in the walkthrough is uncommitted; user validation pending. |
| Verification status | 1A: `npm run check` (0 errors), `npm run build`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` passed; audit clean except `app/src/app.html` `<title>` (static HTML, product name); a missing key fails `npm run check` (confirmed). Agent walkthrough of the dev build 2026-12-13 (Home, Create step 1, record tabs, document view, upgrade banner, preview, diff and result): no missing keys or wording changes; dates DD/MM/YYYY. Create steps 2–5 and Adopt not reached (native folder dialog). Two v0.1.1 display defects found there were fixed in 1A at the user's request: the missing space before "·" in Problems and findings, and point decimals in the lab/measurement tables and chart y-axes (now `fmtDecimals`/`fmtNumber`). 1B: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (new `appstate` and `backup` tests), `npm run check` (0 errors), `npm run build` passed; capabilities and `tauri.conf.json` unchanged (R17). Agent walkthrough of the dev build on Windows 2026-12-13 with a fixture record: the 1B.1 native save dialog opens from the async command with the default name `registro-teste-backup-2026-12-13.zip` in Documents (assumption confirmed, no new capability); alerts show in order overdue ("2 pendências vencidas."), method upgrade, backup reminder; a dismissed alert stays hidden across tabs; a destination inside the record is rejected with no file left; a save into a folder named `OneDrive` writes the zip (13 files, all entries under `registro-teste/`, `testzip` clean) and shows the sync warning; the reminder disappears, Settings shows the date, and both persist after reopening the record. Not run: tests on Linux, a real cloud-sync folder, and a large record. After the walkthrough the user asked (2026-12-13) that dismissals apply per record: overdue and backup dismissals are now keyed by record root for the app session (`npm run check` passed; not re-walked in the app). 1C: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (13 `hr-core` method tests, including the section-heading check, which failed as expected when a heading was renamed), `npm run check` (0 errors), `npm run build` passed; capabilities, `tauri.conf.json` and dependencies unchanged. The golden `AGENTS.md` diffs contain only the new text (24 lines each). Agent walkthrough of the dev build on Windows 2026-12-13 with a fixture record (`method_version` set to 0.0.9): tests 1, 2, 4, 5 and 6 passed. All 8 prompts in 3 groups marked "Novo" with the tab dot; each copy clears its badge and is stored in `seen_prompts`; the badges stay cleared after reopening the record; the dot goes once all are copied. Test 3 was simulated by changing a stored hash, and the prompt showed "Atualizado". Inbox and Overview copy buttons work; the outdated warning opens the upgrade, and applying it writes the 3 new `AGENTS.md` sections and removes both warnings. Defect found and fixed (uncommitted): the Overview new-labs card always showed because the newest analysis date was reduced from `""`; with the fix, no card shows when the analysis is newer, and the card shows when the lab is newer (`npm run check` 0 errors). Not run: expanding "Ver o texto do pedido" (needs real mouse input), test 7 (agent behaviour), and restarting the app process. Gap: `METHOD_VERSION` is still 0.1.0, so existing 0.1.0 records get the new `AGENTS.md` sections only through `base_outdated` with from == to, and the prompts-page warning, which requires from != to, does not show for them; a method version bump is a user decision. |
| Blockers | Method version decision (see the gap under Verification status). The deferred base-plan Phase 7 checks (Linux AppImage update, traffic capture) do not block. |
| Next action | User decides on the method version bump and on committing the Overview fix; user runs test 7. Commit only when the user asks; a release (version bump, tag, publish) is a separate explicit request. |

## Goal

Ship roadmap Phase 1 as three gated sub-phases: 1A every UI text through a typed pt-BR catalog with no visible change; 1B one alerts area plus a whole-folder zip backup with a 30-day reminder; 1C an 8-prompt catalog with badges, contextual copy buttons, an outdated-method warning, and `AGENTS.md` sections kept in step by a test.

## Out of scope (spec §2)

Language selector, `en` dictionary, `ui_language`, translated Rust errors, English registry content; OS notifications; restore, scheduled backups, zip encryption, cloud destinations; recommendations, `urgent` priority, new-account wizard, imaging tab, demo mode, search; per-prompt versions; any data-format, `schema_version`, or validator change; releases, tags, commits, and pushes unless the user asks.

## Prerequisites

- `main` at or after `0ee9523`; toolchain as in the base plan (`cargo`, Node, `npm ci` in `app/`).
- `ROADMAP.md` reached `feat/roadmap` by merging `origin/claude/project-thread-0sps24` (user decision, 2026-12-13); step 1A.0 updated its phase list.

## Decision authority

- **Resolved (spec §9):** scope, warn-and-allow for outdated prompts, whole-folder backup, the 8 prompts, hash badges, backend-owned save dialog, the `zip` crate.
- **Delegated to the implementer:** dictionary key names and grouping, helper and component names, CSS, the exact pt-BR wording of new texts (consistent with the existing tone), `zip` crate version and features (Deflate only, default features off where possible), test file layout.
- **Needs renewed approval:** any new Tauri capability or plugin (including `dialog:allow-save` if the Rust dialog assumption fails), any further dependency, any change to the data format or validator, scope changes, changing the alert priority order.

## Phase 1A — Text catalog

**Goal:** R1–R3. No visible change.

### 1A.0 Roadmap note (only if `ROADMAP.md` was brought in)
- Files: `ROADMAP.md`.
- Move item 8 into "Fase 1", note that item 6's reminder lives in the item 8 area, link this plan and the spec.
- Acceptance: the phase list matches the spec's scope.

### 1A.1 Catalog module
- Files: create `app/src/lib/i18n/pt-BR.ts`, `app/src/lib/i18n/index.ts`.
- Implement `ptBR` (flat dotted keys, `as const`), `Key`, `t(key, params?)` with `{name}` substitution, `label(group, value)` with raw fallback, `fmtDate(iso)` (same output as `brDate` for `YYYY`, `YYYY-MM`, `YYYY-MM-DD`), `fmtNumber(n)` via `Intl.NumberFormat("pt-BR", { maximumFractionDigits: 4 })`, `LOCALE`.
- Move every string and label map from `app/src/lib/text.ts` into `ptBR` (`notices.0`–`notices.4`, `disclaimer`, `ai_banner`, `sync_warning`, `profile.*`, `action.*`, `origin.*`, `priority.*`, `category.*`, `status.*`, `kind.*`, `panel.*`, `flag.*`).
- Acceptance: `npm run check` passes with the module unused.

### 1A.2 Migrate shared modules
- Files: delete `app/src/lib/text.ts`; modify `app/src/lib/charts.ts`, `app/src/lib/update.svelte.ts`, `app/src/lib/api.ts` (only if it holds user-facing text), `app/src/lib/markdown.ts` (same).
- Replace `toLocaleString("pt-BR", …)` and `brDate` with `fmtNumber`/`fmtDate`; texts in `update.svelte.ts` through `t()`.
- Acceptance: `npm run check` passes.

### 1A.3 Migrate components, one commit-sized batch at a time
- Files: every file in `app/src/lib/components/*.svelte` and `app/src/routes/+page.svelte`. Suggested batches: (a) `+page`, `Home`, `Notices`, `About`, `UpdateBanner`; (b) `CreateWizard`, `AdoptWizard`, `IdentityFields`, `PlanPreview`, `ReportView`, `Diff`, `Upgrade`; (c) `Shell`, `Settings`, `FirstSteps`, `Inbox`; (d) `Overview`, `Labs`, `Measurements`, `Timeline`, `DocumentView`, `Markdown`, `Chart`.
- Replace literals (text nodes, `title`, `aria-label`, `placeholder`, button labels, template-string messages) with `t()`/`label()`. Keep identical wording, punctuation, and typographic quotes.
- Acceptance per batch: `npm run check` and `npm run build` pass.

### 1A.4 Audit
- Run `rg -n "[À-ú]|\b(de|para|não|você|registro|pasta)\b" app/src --glob '!app/src/lib/i18n/**'` and review every hit: only comments, identifiers, or CSS may remain. Temporarily add `t("does.not.exist")` in one component, confirm `npm run check` fails, remove it.
- Acceptance: R1, R3.

### Phase 1A verification
- Automated: `npm run check`, `npm run build`, `cargo test --workspace` (unchanged Rust, sanity), `cargo clippy --workspace --all-targets -- -D warnings`.
- **User testing:** `npm run tauri dev` in `app/`; walk Notices (fresh config dir or `state.json` with `notices_accepted: false`), Home, Create wizard to the summary step, Adopt wizard on a prototype-format copy, every tab of an existing record (Overview, Exames, Medidas, Linha do tempo, Inbox, Primeiros passos, Configurações, Sobre), a document view, and an upgrade preview (folder with an older `method_version`). Text, dates (`DD/MM/YYYY`), and numbers (comma decimal) must be identical to v0.1.1.
- Completion condition: user confirms no visible change.
- **Gate:** report changes, checks, and limitations; stop. Phase 1B needs explicit authorization.

## Phase 1B — Alerts area and backup

**Goal:** R4–R11, R17. **Depends on:** 1A.

### 1B.1 Confirm the Rust dialog assumption (spike, no commit)
- In a scratch branch or local change, call `app.dialog().file().add_filter(…).set_file_name(…).blocking_save_file()` from an async command inside `tauri::async_runtime::spawn_blocking`, on Windows (and Linux if available).
- Acceptance: the native dialog opens parented to the window and returns the path. If it cannot work without a new capability, **stop and ask** (spec §9 assumption).

### 1B.2 App state fields
- Files: `app/src-tauri/src/appstate.rs`.
- Add `last_backup: BTreeMap<String, u64>` (serde default; key = canonical root path as string). Extend the round-trip test; add a test that a v0.1.1 `state.json` (without the field) loads with an empty map.
- Acceptance: `cargo test -p tjm-health-app appstate` green.

### 1B.3 Backup core
- Files: create `app/src-tauri/src/backup.rs`; modify `app/src-tauri/Cargo.toml` (add `zip`, Deflate only), `app/src-tauri/src/lib.rs` (module).
- `pub fn check_destination(root: &Path, dest: &Path) -> Result<(), String>`: canonicalize root and dest's parent; reject equal or inside; error text through a pt-BR string ("Escolha um local fora da pasta do registro.").
- `pub fn write_zip(root: &Path, dest: &Path) -> Result<BackupStats, String>`: write `<dest>.partial`, sorted recursive walk, entries `<root name>/<rel with />`, directory entries, skip symlinks (`symlink_metadata`), Deflate; on error remove the partial and return the relative path of the failing file; on success rename over `dest`. `BackupStats { files, bytes }` (bytes = final zip size).
- Unit tests (temp dirs): contents and top-level folder name; nested empty dir present; `.git/` and `.health/backups/` included; symlink skipped (Unix only, `#[cfg(unix)]`); destination inside root rejected; a forced failure (destination directory read-only or a pre-existing directory at `<dest>.partial`) leaves neither `.partial` nor `.zip`.
- Acceptance: tests green; `cargo clippy` clean.

### 1B.4 Command and record info
- Files: `app/src-tauri/src/commands.rs`, `app/src-tauri/src/lib.rs` (register), `app/src-tauri/src/ops.rs` (`RecordInfo.last_backup: Option<u64>` filled from `AppState`), `app/src/lib/api.ts` (`backupRecord(): Promise<BackupResult | null>`, `RecordInfo.last_backup`, `BackupResult` type).
- `backup_record`: root from session (captured at start), backend save dialog (Documents default dir, default name `<root name>-backup-YYYY-MM-DD.zip`, `*.zip` filter), `check_destination`, `write_zip` in `spawn_blocking`, then `AppState.last_backup` update and save, `sync_warning = ops::is_sync_folder(dest)`, one log line (counts, size, outcome; no paths). Cancel → `None`.
- `capabilities/default.json` unchanged.
- Acceptance: `cargo test --workspace` green; `git diff app/src-tauri/capabilities app/src-tauri/tauri.conf.json` empty (R17).
- Implementation note (2026-12-13, approved by the user 2026-12-13): the command takes `today` (local `YYYY-MM-DD`, from the webview) only to name the default file, because Rust std has no local date and a date crate would be a new dependency. Anything other than 10 digits/hyphens falls back to `copia`. The destination still comes only from the dialog.
- Implementation note (2026-12-13): `zip` 9 with only `deflate-flate2-zlib-rs`; it was already in `Cargo.lock` through the updater, so no new crate is compiled. Entries keep file modification times (UTC).

### 1B.5 Alerts store and component
- Files: create `app/src/lib/alerts.svelte.ts`, `app/src/lib/components/Alerts.svelte`; delete `app/src/lib/components/UpdateBanner.svelte`; modify `app/src/routes/+page.svelte`, `app/src/lib/components/Shell.svelte`, `app/src/lib/i18n/pt-BR.ts`.
- Store per spec §4.2: `AlertId` order `read-only, overdue, upgrade, newer-method, update, backup`; `record` set by Shell (cleared in `onDestroy`), session `dismissed` keyed by record root, derived `visible` including the update alert built from `update.svelte.ts` (install now / download / not now, installing text, error detail).
- `Alerts.svelte` renders `visible` (warn and info styles reuse the existing banner CSS). Mount in Shell between header and nav; in `+page.svelte` only for non-record screens.
- Shell derives: read-only (+reason), upgrade pending (hidden on the upgrade tab; action to it), newer method, overdue count from `data.actions` (action "Ver" → overview, dismissible), backup reminder (spec §4.3 rule, action runs the backup, dismissible). Remove Shell's old banner block.
- Implementation note (2026-12-13): the backup reminder's action opens Settings and starts the backup there, so its busy state and result are visible; run state is shared in `app/src/lib/backup.svelte.ts`.
- Acceptance: `npm run check`, `npm run build`.

### 1B.6 Settings section and notices
- Files: `app/src/lib/components/Settings.svelte`, `app/src/lib/i18n/pt-BR.ts`.
- "Cópia de segurança" section: last backup date (`fmtDate` of the local date) or "nunca", advice to close the agent first, the button with busy state, result (path, files, size in MB, sync warning, not-encrypted note), errors. After success, refresh `RecordInfo` so the reminder disappears.
- Change `notices.4` to the spec §4.3 text.
- Acceptance: `npm run check`, `npm run build`.

### Phase 1B verification
- Automated: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`.
- **User testing** (`npm run tauri dev`):
  1. Record with data and no backup → backup reminder visible; a fixture action with a past `due` and `status` open → "1 pendência vencida" above it; "Ver" opens Overview.
  2. Folder with older `method_version` → upgrade alert above the backup reminder, not dismissible.
  3. About → manual update check (or a dev build with an older version) → update alert in its slot; "Agora não" hides it for the session.
  4. Dismiss overdue and backup, switch tabs/persons → stay hidden; restart → back.
  5. Settings → backup to Documents → success with counts; reminder gone; date shown. Open the zip, extract elsewhere, open it in the app (same dashboard), run `./.health/bin/hr-validate(.exe)` → exit 0.
  6. Try saving inside the record folder → error, no file written.
  7. Save into a folder named `OneDrive` → sync warning.
  8. Read-only folder (written by a newer app) → backup works.
  9. New empty record → no backup reminder.
- Completion condition: user confirms 1–9.
- **Gate:** report and stop. Phase 1C needs explicit authorization.

## Phase 1C — Prompt catalog

**Goal:** R12–R16. **Depends on:** 1A (texts), 1B (alerts store not required; independent otherwise).

### 1C.1 Agent rules
- Files: `method/rules/core.md`, `method/rules/validator.md`, golden files `crates/hr-core/tests/golden/{lay-git,lay-no-git,health-professional-git,health-professional-no-git}/AGENTS.md`.
- Add per spec §4.4: Interview resume paragraph; `## Recording a visit`; `## Recording measurements`; `## Preparing for a visit` (writes nothing unless asked); fixing-violations paragraph in `## Validator`. English, same style as existing sections; reference `templates/visit.md`, `measurements.csv`, `reference/metrics.csv`, `.health/docs/format.md`, **Saving changes**.
- Regenerate goldens with `UPDATE_GOLDEN=1 cargo test -p hr-core --test method agents_md_golden`, then review the diff line by line.
- Acceptance: `cargo test -p hr-core --test method` green; golden diff contains only the new text.

### 1C.2 Catalog format and loader
- Files: `method/locales/pt-BR/prompts.toml`, `crates/hr-core/src/method.rs`, `crates/hr-core/tests/method.rs`.
- Rewrite `prompts.toml` as `[[prompt]]` entries in the spec's order: `interview`, `import_inbox`, `analysis` (group `start`), `interview_resume`, `record_visit`, `record_measurements`, `prepare_visit` (group `routine`), `fix_validation` (group `maintenance`); fields `key, group, label, when, before?, expect, sections, text`. Keep the three existing texts' meaning; each text names its sections.
- `Prompt` gains `group, when, before: Option<String>, expect, sections: Vec<String>, hash`; order from the file; `hash` = first 16 hex of SHA-256 over `label + "\n" + raw text` (`sha2` already a dependency).
- Tests: 8 prompts in order with non-empty fields; `{{name}}`/`{{person}}` filled; hash equal for two persons and different after changing the raw text (unit test on the hash helper); **for each of the four profile × git configs, every `sections` entry appears as a `## <name>` heading in the generated `AGENTS.md`, and appears in the prompt's text**.
- Acceptance: `cargo test -p hr-core` green.

### 1C.3 Seen state and command
- Files: `app/src-tauri/src/appstate.rs`, `app/src-tauri/src/commands.rs`, `app/src-tauri/src/lib.rs`, `app/src-tauri/src/ops.rs` (if `prompts` needs the state), `app/src/lib/api.ts`.
- `AppState.seen_prompts: BTreeMap<String, String>` (serde default) + round-trip test. Command `mark_prompt_seen(key, hash)`. Extend the `prompts` command result (or a sibling command) with `seen: Option<String>` per prompt so the UI computes "Novo"/"Atualizado". Update the TS `Prompt` type.
- Acceptance: `cargo test --workspace` green; `npm run check`.

### 1C.4 Catalog UI
- Files: create `app/src/lib/components/CopyPrompt.svelte`; modify `FirstSteps.svelte`, `Shell.svelte`, `app/src/lib/i18n/pt-BR.ts`.
- `CopyPrompt`: copy button with "Copiado!" state; on copy calls `mark_prompt_seen` and notifies the parent so badges and the tab dot update.
- `FirstSteps`: keep the agent guide; groups "Para começar" (with the note that import and analysis are also used day to day), "No dia a dia", "Manutenção"; each prompt shows label, badge, `when`, `before`, `expect`, collapsible text, `CopyPrompt`. Outdated-method line with "Revisar atualização" when `info.upgrade?.needed && info.upgrade.from !== info.upgrade.to` (Shell passes `info` and a callback to open the upgrade tab).
- Shell: load prompts once per person; tab label "Primeiros passos •" while any prompt is badged.
- Acceptance: `npm run check`, `npm run build`.

### 1C.5 Contextual buttons
- Files: `Inbox.svelte`, `Overview.svelte`, `Shell.svelte` (pass prompts), `pt-BR.ts`.
- Inbox: when `count > 0`, `CopyPrompt` for `import_inbox`.
- Overview: newest `timeline` item of kind `lab` vs newest `analyses` date (ISO string comparison; partial dates by prefix); card "Há exames novos desde a última análise" with `CopyPrompt` for `analysis` when the lab is newer or there are labs and no analysis.
- Acceptance: `npm run check`, `npm run build`.

### Phase 1C verification
- Automated: full suite as in 1B.
- **User testing:**
  1. Fresh `state.json` (or remove `seen_prompts`): 8 prompts in 3 groups, all "Novo", tab shows "•".
  2. Copy one → badge clears; restart → still cleared. Copy all → tab dot gone.
  3. Edit one prompt's text in `prompts.toml`, rebuild → that prompt shows "Atualizado".
  4. Open a folder with an older `method_version` → warning line with "Revisar atualização"; copy still works; apply the upgrade → `AGENTS.md` diff shows the new sections; warning gone.
  5. Inbox with a file → import button copies the import prompt.
  6. Fixture with a lab newer than the last analysis → Overview card; with the analysis newer → no card.
  7. Paste `record_visit`, `record_measurements`, `prepare_visit`, and `fix_validation` into the agent on a test record and check that it follows the new sections (qualitative).
- Completion condition: user confirms 1–7.
- **Gate:** report and stop. Release (version bump, tag, publish) is a separate explicit request.

## Test plan (summary)

| Command | Expected |
|---------|----------|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | green, including new `appstate`, `backup`, and `hr-core` method tests |
| `npm run check` (in `app/`) | 0 errors; fails with a deliberate bad key (1A.4) |
| `npm run build` (in `app/`) | succeeds |
| CI on push (when the user pushes) | green on windows-latest and ubuntu-latest |

## Risks and safeguards

- **1A silently changes wording.** Safeguard: batches with identical strings copied, the audit grep, and the user walkthrough.
- **Rust dialog in an async command.** Safeguard: 1B.1 spike before building on it; stop and ask if it fails.
- **Zip of a folder being written by the agent.** Safeguard: UI advice; failure aborts cleanly; no partial file left.
- **Large folders.** Safeguard: off-main-thread work; busy state.
- **Golden churn hides an unintended rule change.** Safeguard: line-by-line golden diff review in 1C.1.
- **Users skip the method upgrade.** Safeguard: the outdated-method warning (R15).
