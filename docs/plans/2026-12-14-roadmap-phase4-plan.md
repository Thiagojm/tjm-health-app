# Roadmap Phase 4 — Implementation Plan

- **Spec:** [`docs/specs/2026-12-13-roadmap-phase4-design.md`](../specs/2026-12-13-roadmap-phase4-design.md) (approved 2026-12-13). Requirement numbers (R1–R19) and section references (§) point to it.
- **Roadmap:** `ROADMAP.md` items 9 (search) and 1 part B (English).

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-13. Plan approved and Phase 4A authorized 2026-12-14 ("Aprovo, implemente 4A"). 4A validated by the user and Phase 4B authorized 2026-12-14 ("Funcionou, siga 4B"). 4B validated and Phase 4C authorized 2026-12-14 ("Funcionou, siga 4C"). 4C validated 2026-12-14 ("Tudo ok, commit e push, aguarde para o merge"). The user decided on 2026-12-14 that `feat/roadmap` is merged into `main` with Phase 4 included ("Iremos fazer o merge tudo junto"), so the merge waits for Phase 4's validation. |
| Authorized phase | 4C (the last sub-phase). |
| Completed phases | 4A implemented and validated 2026-12-14. 4B implemented and validated 2026-12-14. 4C implemented and validated 2026-12-14. Phase 4 committed and pushed on `feat/roadmap`; not on `main`. Phases 1–3 are implemented and validated on `feat/roadmap` (Phase 3 validated 2026-12-14, `6fedbb1`); not on `main`. |
| Verification status | 4A: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (11 `search` tests), `npm run check`, `npm run build` pass; release timing demo 5.8 ms, 2,000-file person 369 ms. 4B: the same suite passes (`error.rs` mapping tests, `confine.outside` param test, `AppState` round-trip with and without `ui_language`, `tests/ops.rs` matching codes); `npm run check` 0 errors, 0 warnings (so `en.ts` has exactly the pt-BR keys); a script compared every `error.*`/`msg.*` pt-BR text with the backend `message` literal and found them identical; `capabilities/`, `tauri.conf.json`, Cargo and package files unchanged (R19). 4C: the same suite passes; `tests/method.rs` 16 tests (English goldens `golden/en-*`, en locale and prompt parity, `labels-en.csv` covers every reference id, English demo validates clean); the pt-BR goldens are byte-identical; app tests cover English labels in the dashboard, search by English label, English record install, record-language change (managed files only, people files untouched), and the demo in both languages; `npm run check` 0 errors, 0 warnings; R19 files unchanged. 4C user tests passed (user, 2026-12-14). |
| Implementation choices (4A) | The snippet is sent as `before`/`matched`/`after` strings, not character offsets, so JavaScript's UTF-16 indexing cannot misplace the highlight. Lab/measurement hits scroll in `Shell.svelte` (`go(tab)`, `tick()`, `scrollIntoView` on `#analyte-<id>` / `#metric-<chart id>`) instead of a focus prop on the tab components. Files are read through paths built from the confined person folder by a walk that never follows symlinks or junctions, rather than calling `confine::resolve` per file (that per-file canonicalization doubled the 2,000-file time). Files over 5 MB count as unreadable. A lab row found only through its analyte shows "exame relacionado à busca" with no highlight. The demo timing term is "colesterol" (the demo has no ferritin), and user test 1 uses "coles". |
| Implementation choices (4B) | The locale lives in `i18n/locale.svelte.ts` (`locale.current`), read by `t`, `label`, `fmtDate`, `fmtNumber`, `fmtDecimals`; `index.ts` keeps its path. `setLocale` only changes state and `<html lang>`; `LanguageSelect.svelte` saves the choice with `api.setUiLanguage`, so the startup call from the saved value does not write the state file. `Chart.svelte` reads `locale.current` in its `setOption` effect because echarts calls the axis/tooltip formatters outside Svelte's tracking. `AppError` is one struct used for both errors and report lines (`Msg` is an alias); `params` values are strings. Codes have catalog entries for every pt-BR literal; `internal`, `io`, `method.*`, `plan.*` and `load.*` (English core texts) have none and show `message`, so pt-BR is unchanged. `Report.violations` and `read_only_reason` stay plain strings (validator and core texts are not translated). The R15 note (`PromptNote.svelte`) shows above the First steps, Inbox and Recommendations tabs. The selector is on Home, the notices screen, and the end of Settings. An error string already on screen keeps its language until the next action. |
| Implementation choices (4C) | `Config::with_locale(language, country)` sets the language, country, and number format (en → point decimal); `Config::new` stays pt-BR. English labels are UI-only data in `method/reference/labels-en.csv` (`kind,id,label`), embedded but not written to records; the backend sends `label_en`/`metric_en` beside the pt label and the UI picks with `named()`; ids missing from the file (user-added) show `label_pt`. Off-chart reasons are codes (`qualitative`, `unit`) translated in the UI, with the pt-BR texts unchanged. Imaging conclusions are read under the record-language heading, falling back to the other language, since reports written before a language change keep their headings. The shared English rules quote the "add a person" button and the recommendation note labels through placeholders (`{{add_person}}`, `{{reason}}`, `{{source}}`) rendered in the record language, so pt-BR `AGENTS.md` is unchanged. Country choices are BR, US, GB, PT, other; the country follows the language until the user changes it. The record-language fields sit under the existing Settings "Perfil e git" heading. `plan_adopt` keeps creating pt-BR configs. The demo opens in the UI language; English demo slugs are English (`semiannual-review`, `cardiology`, `lab-follow-up`, `chest-xray`). Known edge: after a pt-BR → en change, unfilled pt-BR person files no longer equal the English skeleton, so First steps counts them as filled. |
| Blockers | None. |
| Next action | Wait for the user to ask for the merge of `feat/roadmap` (Phases 1–4) into `main`; a release is a separate request. |

## Goal

Ship roadmap Phase 4 as three gated sub-phases: **4A** record search (R1–R8); **4B** a switchable English UI with locale-aware formats and coded errors (R9–R12, R19); **4C** English records, English analyte labels, record-language change, and the English demo (R13–R18). Phase 4 is done when the user validates all three; then `feat/roadmap` (Phases 1–4) is ready to merge into `main`.

## Out of scope (spec §2)

Searching PDFs or attachments; a persistent index; searching across persons; translating existing record content; languages other than pt-BR and en; English names for user-added reference ids; a schema change; a `METHOD_VERSION` bump unless approved; translating `hr-core` validator violation texts (they stay as they are, Go-parity English); merges, releases, tags, commits, and pushes unless the user asks.

## Prerequisites

- `feat/roadmap` at or after `6fedbb1`; toolchain as in the base plan (`cargo`, Node, `npm ci` in `app/`).
- Test records are scaffolded under `target/` (`cargo run -q -p hr-core --example scaffold -- <dir> --name Ana --id ana`) or created in the app, and deleted afterwards. The user's real record is never opened, read, or copied.
- 4B depends on nothing in 4A; 4C depends on 4B (reactive locale, `en.ts`, error codes). 4A's analyte expansion gains the English label in 4C.

## Confirmed current state (2026-12-14)

- **i18n:** `app/src/lib/i18n/index.ts` exports a constant `LOCALE = "pt-BR"`, plain functions `t`, `label`, `fmtDate` (reverses `YYYY-MM-DD` to `DD/MM/YYYY`), `fmtNumber`/`fmtDecimals` (one `Intl.NumberFormat` built at import), `localISO`. `pt-BR.ts` has ~375 keys and exports `type Key`. No component calls `toLocaleString` any more.
- **Errors:** 28 commands in `commands.rs` and 16 functions in `ops.rs` return `Result<_, String>`; messages are pt-BR literals (`"informe o nome"`, `"caminho fora da pasta do registro: {rel}"`, …) or `e.to_string()` of `hr-core` errors (English `Display`). `confine.rs`, `backup.rs`, `demo.rs`, `dashboard.rs`, `updater.rs` do the same. `errorText` in `api.ts:340` shows strings raw.
- **Apply reports:** `ops.rs` also builds pt-BR report lines (`report.steps` / `report.warnings`, e.g. `"{n} arquivo(s) escrito(s)"`, `"git: commit não criado: {e}"`) shown after install/apply. The spec does not mention them.
- **App state:** `AppState` (`appstate.rs`) has no `ui_language`; app commands need no capability entry (only plugins are in `capabilities/default.json`).
- **Method:** `method.rs` embeds `method/` with `include_dir`; generation, `scaffold_person`, `prompts(language, …)`, and `demo_person(language)` are already keyed by `config.record.language`. `language_name` knows only `pt-BR`. `Config::new` hard-codes `pt-BR`, `BR`, `CommaDecimal`. Only `method/locales/pt-BR/` and `method/demo/pt-BR/` exist: `prompts.toml` 146 lines, `README.md` 52, `format.md` 126, templates + demo ≈ 825 lines of Markdown/CSV.
- **Reference:** `method/reference/analytes.csv` (`id,label_pt,synonyms,default_unit,panel,loinc`, 118 analytes, synonyms `|`-separated) and `metrics.csv` (`id,label_pt,default_unit`, 14 metrics). `dashboard.rs:671/691` passes `label_pt` to the UI.
- **Imaging:** `dashboard.rs:182` `CONCLUSION_HEADING = "Conclusão"`, used by `conclusion()`.
- **Demo:** `demo.rs::create` builds `Config::new(…)` (pt-BR) and copies `demo_person(&config.record.language)`.
- **Settings:** `plan_settings(profile, git)` in `commands.rs:239` / `ops.rs:443` changes only profile and git.
- **Create flow:** `CreateWizard.svelte`, 4 steps (where, person, profile, summary); step 3 is "Perfil".
- **Shell:** header in `Shell.svelte:284` (name, root path, person select, add person, open folder, switch); the document view is a `docs` stack replacing the main area; Labs has `id="panel-…"` anchors per panel, none per analyte.
- **Tests:** `crates/hr-core/tests/method.rs` has the golden `AGENTS.md` test over 4 variants (`tests/golden/<variant>/AGENTS.md`, `UPDATE_GOLDEN=1`), `generate_is_deterministic_and_complete` (pins `locales/pt-BR/README.md` and `format.md`), `prompt_sections_exist_in_agents_md`, `demo_record_validates_clean`.

## Decision authority

- **Resolved (spec §9):** English last, all at once; search scope = selected person, cap 200, debounce 300 ms; English labels via an embedded UI-only table; English dates ISO; country list; record-language change through the upgrade preview; no new dependency (accent folding by table).
- **Resolved by this plan (spec silent; object at plan review):**
  1. **Language code `en`** (not `en-US`): folder `method/locales/en/`, `method/demo/en/`, `config.record.language = "en"`, `language_name("en") = "English (en)"`.
  2. **Country codes** stored as `BR`, `US`, `GB`, `PT`, `other` (today's value is `BR`); the UI shows names.
  3. **Apply-report lines are coded too.** `report.steps`/`warnings` become `Msg { code, params, message }` like errors, so an English UI shows no Portuguese after install/apply (R9 "every visible text"). Without this, every create/upgrade report stays in Portuguese.
  4. **Number format follows the language** when the record language changes in Settings (pt-BR → comma, en → point); country is kept unless the user changes it in the same screen.
  5. **Demo person name** in English: `Ana Demo` (fictitious); the id stays `demo`.
  6. **Sub-phase split:** 4B (UI) and 4C (records) are separate gates, finer than the spec's "4A / 4B", so the UI translation is testable before the record content is translated. As in Phase 3, the user may choose to test sub-phases together at the end.
- **Delegated to the implementer:** catalog key names (`error.<code>` and `msg.<code>` prefixes), component and helper names, CSS, exact English wording (plain, same tone as pt-BR), the English demo content (a faithful translation of the pt-BR demo, same dates and values), test layout, commit split per sub-phase.
- **Needs renewed approval:** any new Tauri capability, plugin, dependency, or network host (R19); a schema change or a `METHOD_VERSION` bump; translating validator violations; changing pt-BR behavior or texts beyond what moving them into codes requires; scope changes.

## Phase 4A — Record search

**Goal:** R1–R8. **Depends on:** nothing new.

### 4A.1 Search core (Rust)
- Files: new `app/src-tauri/src/search.rs`; `lib.rs` (module, command registration); `commands.rs` (`search` command).
- `fold(s) -> String`: lower-case plus a fixed table for Latin diacritics (á à â ã ä å, é è ê ë, í ì î ï, ó ò ô õ ö, ú ù û ü, ç, ñ and upper-case forms). Matching compares folded strings; the match range is mapped back to the original text by char index (folding is 1 char → 1 char).
- `search(root, person, query) -> SearchResult { hits: Vec<Hit>, truncated: bool, unreadable: usize }`:
  - trimmed query with fewer than 2 alphanumeric chars → empty result;
  - walk `people/<id>/` in sorted order with `std::fs::read_dir` (no `walkdir` dependency), skipping `attachments/` and every symlink (`symlink_metadata`), each path checked with `confine::resolve`;
  - `.md`: hit per matching line; date from the `YYYY-MM-DD_` file-name prefix, else frontmatter `date`, else none; kind `document`, `path`;
  - `.csv`: header row read once; hit per matching data row (fields joined with ` · `); date from the `date` column when present (`lab-results.csv`, `measurements.csv`), else `created` (`actions.csv`, `problems.csv`); kind by file name: `lab-results.csv` → `lab` (+ `analyte_id`), `measurements.csv` → `measurement` (+ `metric`), `problems.csv` → `problem`, `actions.csv` → `action`, other → `other`;
  - analyte expansion (R4): analytes from the record's `reference/analytes.csv` whose folded `id`, `label_pt`, or any synonym contains the folded query; every `lab-results.csv` row with one of those `analyte_id`s is a hit even without a text match (snippet = the row, no highlight); a row matched both ways appears once;
  - snippet: up to 160 chars centred on the first match, with `…` at cut ends; `match_start`/`match_len` in chars within the snippet;
  - sort by date descending (partial dates compare as strings), undated last, then path, then line; cap 200 → `truncated`;
  - unreadable or non-UTF-8 files → skipped and counted in `unreadable`.
- Command `search(person, query)`: confined to the open record; runs on `tauri::async_runtime::spawn_blocking`; read-only (works in demo and read-only records).
- Tests (`search.rs` unit tests, temp folders): folding ("tireoide" ↔ "Tireóide"/"TIREOIDE"); CSV kinds and dates; analyte expansion by synonym and by label returns the same rows; `attachments/` skipped; symlink skipped (Unix; Windows when creation is permitted, as in `confine.rs`); 250 matches → 200 + `truncated`; sort order; 1-char and punctuation-only queries → empty; non-UTF-8 file counted; timing guard on a generated 2,000-file person under 5 s in debug (R8 ×5).

### 4A.2 Search UI
- Files: `app/src/lib/api.ts` (types `Hit`, `SearchResult`, `search()`), new `app/src/lib/components/SearchResults.svelte`, `Shell.svelte` (input in the header, results view), `Labs.svelte` (per-analyte anchor `id="analyte-<id>"` and a `focus` prop), `Measurements.svelte` (per-metric anchor `id="metric-<id>"` on each chart block and a `focus` prop), `pt-BR.ts` (search strings).
- Header input (placeholder "Buscar no prontuário"), debounce 300 ms, searches the selected person; results replace the main area like `docs`; Escape or clearing the box returns to the previous tab; switching tab or person clears the search.
- Each hit: date (`fmtDate`), file path, snippet with `<mark>` on the match range; a "mais resultados não mostrados" note when truncated; "N arquivos não puderam ser lidos" when `unreadable > 0`; an empty state.
- Opening (R6): `document` → `open(path)` (document view); `lab` → Labs tab, scroll to `#analyte-<id>`; `measurement` → Measurements, scrolled to `#metric-<id>`; `problem`/`action` → Overview; `other` `.csv` → no navigation (row shown only).
- Acceptance: `npm run check` clean; the search works in the demo.

### Phase 4A verification
- Automated: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`.
- Timing (R8): `cargo test --release -p tjm-health-app search -- --nocapture`, with the timing tests printing their durations, on the demo person (< 200 ms) and the 2,000-file person (< 1 s); record the numbers in this plan.
- **User testing** (`npm run tauri dev` in `app/`, demo):
  1. Type "c" → nothing; type "coles" → cholesterol hits appear (labs, analyses).
  2. "tireoide" and "TIREÓIDE" give the same hits.
  3. "TSH" and one of its synonyms list the same lab rows.
  4. Click a visit hit → the document opens; a lab hit → Labs scrolled to that analyte; a measurement hit → Measurements; an action hit → Overview.
  5. Escape → back to the previous tab.
- Completion condition: the user confirms 1–5.
- **Gate:** report and stop. Phase 4B needs explicit authorization.

## Phase 4B — English UI, formats, coded errors

**Goal:** R9–R12, R19. **Depends on:** Phase 1 catalog (present).

### 4B.1 Reactive locale and formats
- Files: `app/src/lib/i18n/index.ts` → `index.svelte.ts` (or a `locale.svelte.ts` module imported by `index.ts`), all importers if the path changes.
- `locale = $state<"pt-BR" | "en">`; `t`, `label`, `fmtDate`, `fmtNumber`, `fmtDecimals` read it (the `Intl.NumberFormat` is chosen per locale, both built once). `setLocale(l)` updates state and calls `api.setUiLanguage(l)`.
- Formats (R11): pt-BR as today; en: `fmtDate` returns the ISO text unchanged, point decimal. Charts (`charts.ts`) take labels and number formatting from these functions; a chart re-renders when `locale` changes.
- Acceptance: with `locale = "pt-BR"` the UI is byte-for-byte the same as today.

### 4B.2 Persisted UI language
- Files: `app/src-tauri/src/appstate.rs` (`ui_language: Option<String>`, `#[serde(default)]`), `commands.rs` (`AppStateView.ui_language`, `set_ui_language(lang)` accepting only `pt-BR`/`en`), `lib.rs`, `api.ts`, `+page.svelte` or `+layout.ts` (initial locale: saved value, else `navigator.language` starting with `pt` → pt-BR, otherwise en).
- Test: `AppState` round-trip with and without `ui_language` (old state files still load).

### 4B.3 English dictionary and selector
- Files: new `app/src/lib/i18n/en.ts` (`export const en: Record<Key, string>`), new `LanguageSelect.svelte`, `Home.svelte`, `Notices.svelte`, `Settings.svelte` (app section).
- Every pt-BR key translated, including Phase 1–3 texts, tips, recommendation disclaimer, and the `label()` groups (`panel.*`, `priority.*`, categories, statuses). A missing or extra key fails `npm run check` (R10).
- R15 note: on screens that show prompt texts (`FirstSteps`, `CopyPrompt` callers, Recommendations), when the UI language differs from the record language, a one-line note: the prompts are in the record's language because the agent answers in it.

### 4B.4 Coded errors and report messages
- Files: new `app/src-tauri/src/error.rs` (`AppError { code, params, message }`, `Serialize` as an object; constructor helpers; `impl From<…>` for `hr_core` error types and `std::io::Error` with codes such as `io`, `method.unsupported_language`, `plan.*`, `upgrade.*`, `load.*`); `commands.rs`, `ops.rs`, `confine.rs`, `backup.rs`, `demo.rs`, `dashboard.rs`, `updater.rs` return `Result<_, AppError>`; the report lines in `ops.rs` become `Msg { code, params, message }` (decision 3); `api.ts` (`errorText`, report rendering); `pt-BR.ts` and `en.ts` (`error.<code>`, `msg.<code>`).
- Each existing pt-BR literal becomes the `message` of its code and the text of `error.<code>` in `pt-BR.ts` (same wording, `{param}` placeholders), so the pt-BR UI is unchanged. `e.to_string()` sites map to a specific code where the error type is known, else `io`/`internal` with the raw text as `message`.
- `errorText(e)`: object with a code known to the catalog → `t("error." + code, params)`; object without a known code → `message`; strings and `Error` as today.
- Tests: Rust unit tests for the mapping (path outside root → `confine.outside` with `path` param; unsupported language; duplicate person id); `app/src-tauri/tests/ops.rs` updated to match codes instead of strings.

### Phase 4B verification
- Automated: full suite as in 4A; diff review: `capabilities/`, `tauri.conf.json`, `Cargo.toml`/`Cargo.lock`, `package.json`/`package-lock.json` unchanged (R19).
- **User testing:**
  1. Settings → English: every visible text on every tab changes without reload, including alerts, tips, the summary, and empty states; back to Português restores the current texts.
  2. Restart the app → the language is kept. (Optional) delete the saved choice and start with an English OS locale → English.
  3. Labs in English: dates `2026-06-18`, decimals `11.2`; in Português `18/06/2026`, `11,2`.
  4. Force two errors in each language (open a folder that is not a record; add a person with an existing id) → translated messages.
  5. English UI on the demo (still pt-BR content until 4C): prompts in Portuguese with the explanatory note.
- Completion condition: the user confirms 1–5.
- **Gate:** report and stop. Phase 4C needs explicit authorization.

## Phase 4C — English records, labels, and demo

**Goal:** R13–R18. **Depends on:** 4B.

### 4C.1 English method locale
- Files: new `method/locales/en/` (`README.md`, `format.md`, `prompts.toml`, `templates/` — same files and section structure as pt-BR, English headings: Findings, Conclusion, Measurements, …), `method/rules/locale-*.md` unchanged, `crates/hr-core/src/method.rs` (`language_name("en")`; `Config::new` unchanged for pt-BR plus a `Config::with_locale(language, country, number_format)` or equivalent for the create flow), `crates/hr-core/tests/method.rs`, `crates/hr-core/tests/golden/en-*/AGENTS.md` (4 variants).
- Tests: golden files for `en-lay-git`, `en-lay-no-git`, `en-health-professional-git`, `en-health-professional-no-git` (pt-BR goldens unchanged); `generate_is_deterministic_and_complete` for both locales; prompt parity test: both `prompts.toml` files have the same keys, groups, order, and `sections`; `prompt_sections_exist_in_agents_md` for both locales; a new English record validates clean.

### 4C.2 English labels for analytes and metrics
- Files: new `method/reference/labels-en.csv` (`kind,id,label`; `kind` ∈ `analyte, metric`; every id of the shipped `analytes.csv` and `metrics.csv`), `method.rs` (`labels_en() -> BTreeMap<(kind,id), label>` from the embedded asset; the file is **not** written into records), `dashboard.rs` (`label_en: Option<String>` beside `label_pt` for analytes and metrics), `app/src-tauri/src/search.rs` (English label in the analyte expansion), `api.ts`, `Labs.svelte`, `Measurements.svelte`, `charts.ts`, `summary.ts` (pick `label_en` when the UI is English, else `label_pt`).
- Tests: every shipped analyte and metric id has an English label and no label row names an unknown id; `dashboard` test for `label_en` (present for a shipped id, `None` for a user-added one); `generate` output does not contain `labels-en.csv`.

### 4C.3 Create flow, Settings, imaging heading
- Files: `CreateWizard.svelte` (step 3 gains "Idioma do registro" — Português/English, default from the UI language — and "País" — Brasil, United States, United Kingdom, Portugal, Other; number format follows the language), `commands.rs`/`ops.rs` `install_record` (language, country), `Settings.svelte` + `plan_settings(profile, git, language, country)` (the upgrade preview; warning that existing files keep their language), `dashboard.rs` (`conclusion_heading(language)`: `Conclusão` / `Conclusion`, from the open record's config), `pt-BR.ts`/`en.ts`.
- Tests: `ops` test creating an English record (`AGENTS.md` in English, point-decimal block, English templates, validates clean); `plan_settings` pt-BR → en lists managed files only, no file under `people/`; `conclusion()` with `Conclusion` (R18).

### 4C.4 English demo
- Files: new `method/demo/en/people/demo/…` (translation of the pt-BR demo: same files, dates, values, and the same urgent, overdue, and stale/fresh recommendation situations), `method.rs` (`DEMO_PERSON_NAME` per language), `demo.rs::create(language)`, `commands.rs::open_demo` (language from the UI locale), `crates/hr-core/tests/method.rs` (`demo_record_validates_clean` for both languages, with the same assertions).
- Acceptance: English UI → demo opens in English; Portuguese UI → as today.

### Phase 4C verification
- Automated: full suite; golden diff reviewed (pt-BR goldens unchanged; English goldens read end to end); R19 diff review as in 4B.
- **User testing:**
  1. Create an English record → `AGENTS.md`, `README.md`, and templates in English; `.health/config.toml` has `language = "en"` and point decimals.
  2. English UI: Labs chart titles "Hemoglobin", panel names in English; a user-added analyte shows its `label_pt`.
  3. Open the demo in English → English content, the urgent alert, recommendations, imaging conclusion excerpts.
  4. Settings on a pt-BR test record → change the record language to English → the preview lists managed files only and shows the warning; apply → the validator is clean; people files unchanged.
  5. Search "hemoglobin" in English UI on the pt-BR demo → hemoglobin lab rows (expansion by English label).
- Completion condition: the user confirms 1–5.
- **Gate:** report and stop. Phase 4 is complete; the merge of `feat/roadmap` into `main` (Phases 1–4 together) and any release are separate explicit requests.

## Wrap-up after the Phase 4 validation (on request)

- Sync `ROADMAP.md` (Phase 4 implemented and validated; plan link) and this plan's execution state; `tjm-memoria` if the project docs need it.
- When the user asks: PR or merge `feat/roadmap` → `main` (Phases 1–4), CI green on windows-latest and ubuntu-latest. A release is its own request; note in its release notes that folders upgraded to schema v2 open read-only in v0.1.1.

## Test plan (summary)

| Command | Expected |
|---------|----------|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | green, including `search` tests (folding, kinds, expansion, skips, cap, sort, timing guard), `AppState` round-trip, `AppError` mapping, pt-BR and en goldens, prompt parity, labels coverage, both demos validating clean; `go_ported` unchanged |
| `cargo test --release` search timing | demo < 200 ms, 2,000-file person < 1 s (numbers recorded) |
| `npm run check` (in `app/`) | 0 errors, 0 warnings (also proves `en` has exactly the pt-BR keys) |
| `npm run build` (in `app/`) | succeeds |
| CI on push (when the user pushes) | green on windows-latest and ubuntu-latest |

## Risks and safeguards

- **The pt-BR UI changes by accident while moving strings into codes.** Safeguard: each pt-BR literal is copied verbatim into its `error.`/`msg.` entry; 4B user test 1 switches back to Português; `ops.rs` tests compare codes and the pt-BR rendering of a few.
- **Translation drift between the two `prompts.toml` and templates.** Safeguard: the parity test (keys, groups, order, `sections`) and both locales in `prompt_sections_exist_in_agents_md`; templates keep the same file set (a test compares the file lists).
- **English demo diverges from the pt-BR demo's situations.** Safeguard: `demo_record_validates_clean` runs the same assertions for both languages.
- **Search follows a symlink out of the record.** Safeguard: `symlink_metadata` skip plus `confine::resolve` on every path; unit test.
- **Search is slow on large records.** Safeguard: R8 timing in release, debug guard at ×5; search runs off the main thread.
- **Mixed-language confusion (English UI, Portuguese prompts).** Accepted by the spec (R15); explained by the note in 4B.3.
- **Record-language change surprises the user.** Safeguard: the upgrade preview with the warning; people files are never touched (test in 4C.3).
