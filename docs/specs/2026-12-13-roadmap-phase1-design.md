# Roadmap Phase 1 — Text Catalog, Alerts, Backup, and Prompt Catalog — Design

- Date: 2026-12-13
- Status: approved by the user 2026-12-13
- Source: `ROADMAP.md` (branch `claude/project-thread-0sps24`, pt-BR), items 1 (part A), 2, 6, and 8, with the corrections the user accepted in the 2026-12-13 review
- Base design: [`2026-12-12-desktop-app-design.md`](2026-12-12-desktop-app-design.md) (amended by §7.4 of this document)

## 1. Context and problem

v0.1.1 is released (Phase 7 of the base plan). The remaining Phase 7 acceptance checks (AppImage update on Linux, traffic capture during an update check) are deferred by the user and do not block this work.

Confirmed current behavior (repository, `main` at `0ee9523`):

- **UI text** is pt-BR, written inline in 20 Svelte components and in `app/src/lib/text.ts` (notices, label maps, `AI_BANNER`, `brDate`). Numbers are formatted with `toLocaleString("pt-BR")` in `app/src/lib/charts.ts`. Every new screen would add more inline text that a later English translation must find again.
- **Prompts:** `method/locales/pt-BR/prompts.toml` has three entries (`interview`, `import_inbox`, `analysis`), embedded in the binary and loaded by `hr_core::method::prompts()`, which hardcodes the key order. `FirstSteps.svelte` shows them with a copy button. The texts cite `AGENTS.md` sections by name (`Interview`, `Ingesting a report`, `Analysis`); nothing checks that those sections exist.
- **Banners:** three separate places. `UpdateBanner.svelte` (rendered by `+page.svelte` on every screen) for app updates; `Shell.svelte` for read-only, method-upgrade-pending, and newer-method notices. Overdue actions are computed by `dashboard.rs` (`ActionView.overdue`) but shown only inside the Overview list.
- **Backup:** none. The notices say the app does not back up data (`NOTICES[4]`). The app's writes are limited by base spec §4.8; the root-confined resolver (`confine.rs`) covers paths inside the record only.
- **Dialogs:** the frontend uses `@tauri-apps/plugin-dialog` `open()`; the capability grants only `dialog:allow-open`. There is no zip dependency.
- **App state:** `AppState` (`app/src-tauri/src/appstate.rs`) in the OS config dir holds notices acceptance, recent folders, and update-check settings.
- **Errors from Rust** are already pt-BR strings shown raw by `errorText()`.

Problems: new screens planned in later roadmap phases would hardcode more text; users have no backup path; urgent or time-sensitive information is scattered across banners and tabs; the prompt catalog is too small, unexplained, and can drift from the rules the folder's `AGENTS.md` actually contains.

## 2. Goals and non-goals

### Goals

1. All UI text and locale-dependent formatting go through one text catalog (`t()`), pt-BR only, with no visible change.
2. One alerts area that shows every app-level and record-level notice in a fixed priority order.
3. A "make a backup" action that writes the whole record folder to a `.zip` the user places, plus a reminder after 30 days.
4. A larger, explained prompt catalog (8 prompts), with "new/updated" badges, contextual copy buttons, a warning when the folder's method is outdated, and a test that keeps prompts and `AGENTS.md` sections in step.

### Non-goals

- A language selector, an `en` dictionary, `ui_language` in `AppState`, translated Rust errors, or registry content in English (roadmap item 1 part B, Phase 4).
- OS notifications (cut in the review).
- Restore from backup (added later, on 2026-12-26: `restore_zip` in `backup.rs`), scheduled or automatic backups, encryption of the zip, cloud destinations.
- Recommendations, `priority = urgent`, the new-account wizard, imaging tab, demo mode, search (later roadmap phases). The alerts area reserves no slot for them; adding a kind later is a code change.
- Per-prompt version numbers (rejected in the review; change detection uses hashes).
- Any change to the data format (`schema_version` stays 1) or to the validator.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | No inline user-facing text in Svelte components or TS modules outside `app/src/lib/i18n/`. | `rg` for pt-BR words in `app/src/lib/components`, `app/src/routes`, `app/src/lib/*.ts` (excluding `i18n/`) finds only identifiers, CSS, and comments; `npm run check` passes with typed keys. |
| R2 | Phase 1A changes no visible text or format. | The user walks every screen (Home, wizards, every tab, upgrade preview, About) and finds identical text; dates still `DD/MM/YYYY`, numbers with comma decimals. |
| R3 | A missing or misspelled text key fails the type check. | Introducing `t("does.not.exist")` makes `npm run check` fail. |
| R4 | One alerts area renders all notices, ordered: read-only, overdue actions, method upgrade pending, newer method, app update, backup reminder. | With a fixture where several apply, they appear stacked in that order in one region below the header; `UpdateBanner.svelte` and Shell's banner block no longer exist. |
| R5 | Overdue alert shows the count of open overdue actions of the selected person and a button to the Overview. | Fixture with 2 overdue open actions: alert reads "2 pendências vencidas"; clicking "Ver" opens Overview. Zero overdue: no alert. |
| R6 | Dismissible alerts (overdue, app update, backup) hide for the rest of the session; overdue and backup dismissals apply to the open record only (changed 2026-12-13 at the user's request); read-only, upgrade-pending, and newer-method alerts cannot be dismissed. | Dismiss, switch tabs and persons: stays hidden; open another record: its alerts show; restart: back. |
| R7 | "Fazer cópia de segurança" in Settings opens a save dialog owned by the backend and writes a zip of the entire record folder. | The zip opens with the OS archiver; it contains one top-level folder named after the record folder with every file, including `.git/`, `.health/`, `inbox/`, and attachments; a restored copy opens in the app with the same dashboard and `hr-validate` exit 0. |
| R8 | The destination cannot be inside the record folder; a partial file never remains. | Choosing a path inside the root → error, nothing written. Simulated failure mid-write → no `.zip` or `.partial` file left at the destination. |
| R9 | A destination in a sync folder is allowed with a warning. | Backup into a OneDrive path → success message includes the sync warning. |
| R10 | Settings shows the date of the last backup of this record; the alerts area reminds when the last backup is missing or older than 30 days and the selected person has any data. | New empty record: no reminder. Record with data and no backup: reminder. After a backup: reminder gone, date shown. |
| R11 | Backup works on read-only records. | Read-only fixture: backup succeeds. |
| R12 | The catalog lists 8 prompts in a fixed order and groups, each with label, when to use, what to do before (optional), what the agent returns, and the text. | The "Primeiros passos" tab shows the groups and fields from `prompts.toml`. |
| R13 | Every `AGENTS.md` section a prompt depends on exists in every generated `AGENTS.md` variant. | New `hr-core` test over all profile × git combinations passes; removing a section from `core.md` makes it fail. |
| R14 | A prompt the user has not copied since it was added or changed shows a badge ("Novo" or "Atualizado"); copying clears it; the tab label shows a dot while any badge is pending. | Fresh `state.json`: all 8 badged. Copy one: its badge clears and survives restart. Change a prompt's text in `prompts.toml` and rebuild: "Atualizado". |
| R15 | When the folder's method is older than the app's, the catalog warns and offers the upgrade review; copying still works. | Fixture with `method_version` older than the build: warning line with "Revisar atualização" button; copy works. |
| R16 | Contextual copy buttons: Inbox with files offers the import prompt; Overview offers the analysis prompt when the latest lab date is after the latest analysis date (or there are labs and no analysis). | Inbox with 1 file: button present, copies the `import_inbox` text. Fixture with a lab dated after the newest analysis: Overview card present; otherwise absent. |
| R17 | Privacy and network policy unchanged. | No new capability, plugin, or network host; `capabilities/default.json` unchanged. |

## 4. Chosen approach

Phase 1 is delivered as three sub-phases, each with a user validation gate: **1A** text catalog, **1B** alerts area and backup, **1C** prompt catalog. 1A goes first so 1B and 1C write their text through `t()` directly.

### 4.1 Text catalog (1A)

- New `app/src/lib/i18n/`:
  - `pt-BR.ts`: `export const ptBR = { "home.title": "…", "priority.high": "alta", … } as const;` — flat dotted keys grouped by screen (`common.*`, `home.*`, `wizard.create.*`, `shell.*`, `overview.*`, …) and by enum (`priority.*`, `category.*`, `origin.*`, `status.*`, `kind.*`, `panel.*`, `flag.*`, `action.*`, `profile.*`). Arrays such as the notices use indexed keys (`notices.0` … `notices.4`).
  - `index.ts`:
    - `type Key = keyof typeof ptBR;`
    - `t(key: Key, params?: Record<string, string | number>): string` — replaces `{name}` placeholders.
    - `label(group: string, value: string): string` — looks up `${group}.${value}` and falls back to the raw value (replaces the `*_LABEL` maps; data values outside the known enums still render).
    - `fmtDate(iso: string): string` — same output as today's `brDate` for full and partial dates.
    - `fmtNumber(n: number): string` — `Intl.NumberFormat(LOCALE, { maximumFractionDigits: 4 })`.
    - `const LOCALE = "pt-BR"`.
  - `t` is a plain function. Making it reactive is part B's job, when a second language exists.
- `app/src/lib/text.ts` is removed; its non-text exports move to `i18n/index.ts` or stay where they are used.
- Every component and `update.svelte.ts` replaces literals with `t(...)` / `label(...)`; `charts.ts` uses `fmtNumber`/`fmtDate`.
- Rust error strings are untouched.

### 4.2 Alerts area (1B)

- `app/src/lib/alerts.svelte.ts`: a small shared store.
  - `type Alert = { id: AlertId; level: "warn" | "info"; text: string; detail?: string; action?: { label: string; run: () => void }; dismissible: boolean }`.
  - `AlertId` is a fixed union in priority order: `"read-only" | "overdue" | "upgrade" | "newer-method" | "update" | "backup"`.
  - `record: Alert[]` (set by `Shell`, cleared on close), `dismissed` per record root (session only; the update dismissal is app-wide), and a derived `visible` list = record alerts + the update alert from `update.svelte.ts`, minus dismissed, sorted by the union order.
- `app/src/lib/components/Alerts.svelte` renders `visible` in one region. On the record screen, `Shell` mounts it between its header and the tab bar; on every other screen, `+page.svelte` mounts it where `UpdateBanner` is today (there only the update alert can apply). Exactly one instance is mounted at a time.
- `Shell` derives its alerts from `info` and `data`:
  - read-only (warn, with `read_only_reason` as detail);
  - upgrade pending (info, action "Revisar atualização" → upgrade tab; hidden while on that tab, as today);
  - newer method (warn);
  - overdue (warn): `data.actions.filter(a => a.overdue).length` (the list already holds open actions only), action "Ver" → overview, dismissible;
  - backup (info): see §4.3, action "Fazer cópia" → runs the backup, dismissible.
- The update alert keeps today's behavior and texts (install now / download / not now, installing state, error line). `UpdateBanner.svelte` is deleted; its install logic stays in `update.svelte.ts`.

### 4.3 Backup (1B)

- **Command** `backup_record` in `commands.rs` (async; the work runs in `tauri::async_runtime::spawn_blocking`):
  1. Requires an open record (`root(session)`).
  2. Opens the save dialog **from Rust** with the dialog plugin's Rust API (`app.dialog().file()`, filter `*.zip`, default file name `<root folder name>-backup-YYYY-MM-DD.zip`, default directory: the user's Documents). The webview never supplies the destination path, so a compromised frontend cannot direct a write. Cancel → `Ok(None)`.
  3. Canonicalizes the destination's parent; rejects it when it equals or is inside the canonical root.
  4. Writes `<dest>.partial` with the `zip` crate (Deflate), then renames to `<dest>` (replacing an existing file the user confirmed in the OS dialog). On any error, deletes the partial file and returns the error.
  5. Walks the root recursively in sorted order; every entry is stored as `<root folder name>/<relative path with />`; directories are stored as entries so empty ones survive; symlinks are skipped (consistent with `confine.rs`, which rejects escapes).
  6. A file that cannot be read aborts the backup (step 4 cleanup) with an error naming its path relative to the root. No retry.
  7. Records the time in `AppState.last_backup[<canonical root>] = unix seconds` and saves it.
  8. Returns `BackupResult { path, files, bytes, sync_warning }`, where `sync_warning = ops::is_sync_folder(dest)`.
- New code lives in `app/src-tauri/src/backup.rs` (walk + zip, unit-testable without Tauri); `commands.rs` holds the dialog and state glue.
- **App state:** `AppState` gains `last_backup: BTreeMap<String, u64>` (serde default, so old `state.json` files load). `RecordInfo` gains `last_backup: Option<u64>` for the open root.
- **Settings:** a "Cópia de segurança" section with the last backup date (or "nunca"), the button, a busy state while it runs ("Fazendo a cópia…"; no cancel, no progress bar), and the result (path, file count, size, sync warning, the reminder that the zip is not encrypted).
- **Reminder rule:** `last_backup` is missing or older than 30 days **and** the selected person's data is not empty (timeline, labs, or actions). Evaluated in `Shell` on load and after each backup.
- **Notices:** `notices.4` becomes "O app não criptografa os seus dados. Use criptografia de disco (BitLocker/LUKS) e faça cópias de segurança em Configurações." Changing the text does not require re-accepting the notices.
- **Logging:** one line per backup with file count, size, and success or failure; no file names from `people/` and no destination path.

### 4.4 Prompt catalog (1C)

- **Format** (`method/locales/pt-BR/prompts.toml`) becomes an ordered array:

  ```toml
  [[prompt]]
  key = "interview"
  group = "start"            # start | routine | maintenance
  label = "Entrevista"
  when = "…"                 # when to use
  before = "…"               # optional: what to do first
  expect = "…"               # what the agent returns
  sections = ["Interview"]   # AGENTS.md sections the text relies on
  text = "…{{name}}…{{person}}…"
  ```

- **Catalog, in order:**

  | Key | Group | Sections |
  |-----|-------|----------|
  | `interview` | start | Interview |
  | `import_inbox` | start | Ingesting a report |
  | `analysis` | start | Analysis |
  | `interview_resume` | routine | Interview |
  | `record_visit` | routine | Recording a visit |
  | `record_measurements` | routine | Recording measurements |
  | `prepare_visit` | routine | Preparing for a visit |
  | `fix_validation` | maintenance | Validator |

  `import_inbox` and `analysis` are also used day to day; they appear once, in "start", and the group's description says so. The three existing keys are kept; the other five are new.

- **Rust** (`hr_core::method`):
  - `Prompt { key, group, label, when, before: Option<String>, expect, sections: Vec<String>, text, hash }`, order taken from the file (the hardcoded key list goes away).
  - `hash` = first 16 hex chars of SHA-256 over `label + "\n" + text` **before** placeholder substitution, so it is the same for every person and changes only when the method's wording changes.
- **`AGENTS.md` rules** (`method/rules/core.md`):
  - Interview gets a resume paragraph: read the existing files first, list what is filled, continue from the first incomplete block, never re-ask filled items unless the user wants to review them.
  - New `## Recording a visit`: from notes, prescriptions, or orders the user gives (typed or files in `inbox/`), create `visits/YYYY-MM-DD_<specialty>.md` from `templates/visit.md`, update medications, `problems.csv`, `actions.csv` (`origin = clinician`), `timeline.md`; validate; summary; **Saving changes**.
  - New `## Recording measurements`: append rows to `measurements.csv` per `.health/docs/format.md`, mapping to `reference/metrics.csv` (propose new metrics in the summary, never "close enough"); update `07-measurements.md` when relevant; validate; summary; **Saving changes**.
  - New `## Preparing for a visit`: read the record, produce in the chat a short list (current medications, active problems, recent abnormal results with dates, open actions, questions to ask), **write nothing** unless the user asks to save it.
  - `## Validator` gets a paragraph for fixing violations: run the validator, fix each violation following the matching section, never invent data to silence a violation (ask instead), re-run until exit 0, summary, **Saving changes**.
  - Golden `AGENTS.md` files in `crates/hr-core/tests/golden/*/` are regenerated and reviewed. Existing folders receive the new rules through the normal upgrade flow (base spec §4.6).
- **App state:** `AppState.seen_prompts: BTreeMap<String, String>` (key → hash). New command `mark_prompt_seen(key, hash)` saves it. Badge: key absent → "Novo"; hash differs → "Atualizado"; copying marks it seen. No seeding: on the first run with this version every prompt is badged once.
- **UI:**
  - `FirstSteps.svelte` keeps the agent guide and shows the catalog grouped ("Para começar", "No dia a dia", "Manutenção"), each prompt with label, badge, `when`, `before`, `expect`, a collapsible text preview, and the copy button.
  - Shared `CopyPrompt.svelte` (button + copied state + mark seen) used by the catalog, Inbox, and Overview.
  - The tab label "Primeiros passos" gets a "•" while any prompt is badged.
  - Outdated method (`info.upgrade.needed && from !== to`): a line above the catalog "Aplique a atualização do método para os pedidos ficarem alinhados às regras do agente." with "Revisar atualização" (→ upgrade tab).
  - Inbox: when `count > 0`, a `CopyPrompt` for `import_inbox`.
  - Overview: when the newest `timeline` item of kind `lab` is dated after the newest analysis (or labs exist and there is no analysis), a card "Há exames novos desde a última análise" with a `CopyPrompt` for `analysis`. Date comparison is string comparison on ISO dates; partial dates compare by their prefix.
- **API:** `prompts(person)` returns the extended `Prompt` (TS type updated); `RecordInfo` is unchanged for this sub-phase.

## 5. Alternatives considered

- **i18n library** (`svelte-i18n`, Paraglide): rejected for now; a typed dictionary with `t()` covers one locale with zero dependencies and type-checked keys. Part B can adopt a library if pluralization or runtime switching needs it.
- **Frontend save dialog + path passed to Rust:** simpler wiring, but lets the webview choose any write target. Rejected for the backend-owned dialog (§4.3).
- **Backup excluding `.git`, or data only:** rejected by the user; the whole folder is a faithful copy and restore is "unzip".
- **Blocking outdated prompts / per-prompt versions:** rejected by the user in favor of warn-and-allow.
- **Seeding `seen_prompts` on first run:** would hide the five new prompts from existing users; rejected.
- **Separate banners per source:** today's state; rejected because it cannot order or dedupe notices.

## 6. Failure and edge cases

- **Backup:**
  - destination inside root → error "Escolha um local fora da pasta do registro.";
  - disk full or permission denied → error, partial removed;
  - a file locked by another process (Windows) or deleted mid-walk → abort with its relative path; the user retries;
  - an agent writing during the backup can produce a zip with a half-updated set of files; Settings text advises closing the agent first;
  - very large folders → the command runs off the main thread and the UI stays responsive;
  - the open record changes or closes during a backup → the command keeps the root it started with.
- **`state.json`** missing the new fields → serde defaults; unreadable → defaults (existing behavior).
- **Prompts:** a prompt key present in `seen_prompts` but removed from the catalog is ignored; `before` absent → field hidden.
- **Alerts:** with no person selected, no overdue or backup alert; switching persons recomputes them; dismissing overdue applies to all persons for the session.
- **Text catalog:** a data value outside the known enums renders raw through `label()`.

## 7. Cross-cutting concerns

### 7.1 Security

- Backup destination comes only from the native dialog opened in Rust; the root-containment check is a second guard. No new Tauri capability: the frontend keeps `dialog:allow-open` only.
- The zip is unencrypted, like the folder; the UI and notices say so.

### 7.2 Privacy

- No network use added. The backup can go to a sync folder only by explicit user choice, with a warning.
- Logs carry no clinical file names or destination path.

### 7.3 Compatibility

- `schema_version` unchanged; no data migration.
- `AGENTS.md` changes reach existing folders through the upgrade preview; until applied, the catalog warns (R15).
- New dependency: the `zip` crate (Deflate only) in `app/src-tauri`. Needs approval as part of this spec.

### 7.4 Amendments to the base design

The base spec was edited on approval (2026-12-13):

- §4.8 "Writes the app performs": add "a backup `.zip` of the whole record, to a destination outside the root chosen in a native dialog opened by the backend".
- §4.9 notice 5: the new text of §4.3.
- §2 non-goals: "cloud backup" stays; add a pointer to this document for the local zip backup.

## 8. Validation strategy

| Req | Method |
|-----|--------|
| R1, R3 | `rg` audit in the plan; `npm run check` with a deliberate bad key (then removed). |
| R2 | User walkthrough at the 1A gate. |
| R4–R6 | User checks at the 1B gate with fixtures: an overdue action, a pending upgrade (old `method_version`), an available update (manual check against the real release, or a dev stub), dismissals. |
| R7, R8, R11 | `backup.rs` unit tests: zip contents and top-level folder, empty dirs, symlink skipped, destination-inside-root rejected, failure leaves no partial; user restores a zip and runs `hr-validate`. |
| R9, R10 | `is_sync_folder` reuse (existing tests); `AppState` round-trip test with `last_backup`; user checks reminder rule. |
| R12–R14 | `hr-core` tests: catalog order and fields, hash stable across persons and changes with text, section-existence test across the four golden variants; `AppState` round trip with `seen_prompts`; user checks badges. |
| R15, R16 | User checks with fixtures at the 1C gate. |
| R17 | Diff review of `capabilities/default.json` and `tauri.conf.json`. |
| All | `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`. |

## 9. Decisions and assumptions

### Resolved (user, 2026-12-13)

- Phase 1 = roadmap items 1A, 2, 6, and 8 (item 8 moved from Phase 2 so the backup reminder has a home).
- Outdated method: warn and allow copying.
- Backup: the whole folder, including `.git/` and `.health/backups/`.
- New prompts: resume interview, record visit, record measurements, prepare for a visit, fix validation. The catalog has 8 prompts (3 existing + 5 new).
- No OS notifications; no per-prompt version field; change detection by hash in `AppState`.
- Deferred Phase 7 checks do not block.

### Implementer-chosen (open to objection at spec review)

- Typed flat dictionary, no i18n library; no `ui_language` field yet.
- Backup default file name `<folder>-backup-YYYY-MM-DD.zip`, default directory Documents.
- Reminder threshold 30 days, and only when the person has data.
- Overdue dismissal is session-wide, not per person.
- Group names "Para começar", "No dia a dia", "Manutenção".

### Assumptions

- The dialog plugin's Rust file-dialog API is usable inside an async command via `spawn_blocking` (to be confirmed in the first 1B step; fallback: the frontend `save()` with `dialog:allow-save`, keeping the containment check, which would need renewed approval because it changes the security boundary).
- The 1A walkthrough is the regression check for text; there is no frontend test runner in the repository and none is added.
