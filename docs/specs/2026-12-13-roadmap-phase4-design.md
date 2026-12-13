# Roadmap Phase 4 — Record Search and Full English — Design

- Date: 2026-12-13
- Status: approved by the user 2026-12-13
- Source: `ROADMAP.md` items 9 and 1 (part B)
- Depends on: [Phase 1](2026-12-13-roadmap-phase1-design.md) (text catalog), [Phase 2](2026-12-13-roadmap-phase2-design.md) (demo data, imaging conclusion heading, create flow), [Phase 3](2026-12-13-roadmap-phase3-design.md) (recommendation texts, schema v2)
- Base design: [`2026-12-12-desktop-app-design.md`](2026-12-12-desktop-app-design.md) (§4.3 i18n readiness, §4.5 generation)
- Implementation plan: written just before this phase starts. Search (4A) and English (4B) are independent sub-phases with separate gates; English may move earlier if English-speaking users appear (roadmap note).

## 1. Context and problem

Confirmed current behavior (after Phases 1–3 as specified):

- All UI text goes through `t()` with a single pt-BR dictionary; `t` is a plain function and `LOCALE` is constant.
- Rust commands return `Result<T, String>` with pt-BR messages (`commands.rs`, `confine.rs`, `ops.rs`); `hr-core` errors have English `Display` texts; the frontend shows them raw via `errorText`.
- Method generation is locale-driven: `method/locales/<language>/` (templates, `README.md`, `format.md`, `prompts.toml`) and `method/rules/locale-*.md`; `Config.record` has `language`, `country`, and a number format. Only `pt-BR` exists; the create flow does not offer a language (Phase 2 removed the disabled selects).
- `reference/analytes.csv` and `metrics.csv` have a single `label_pt` column; the dashboard uses it for chart titles and measurement names.
- Finding when something first appeared means browsing tab by tab; documents are Markdown and CSV, small in volume.

## 2. Goals and non-goals

### Goals

1. **4A Search:** a search box that finds a term across the selected person's Markdown and CSV files, accent- and case-insensitive, including analyte synonyms, and opens the hit in the right place.
2. **4B English:** the UI in English or Portuguese, switchable at any time; new records in English (templates, guide, prompts, rules language); Rust errors translated by code; English labels for analytes and metrics in the UI without a schema change.

### Non-goals

- Searching inside PDFs or other attachments; a persistent search index (base spec non-goal).
- Searching across all persons at once.
- Translating existing record content when a record's language changes.
- Languages other than pt-BR and en.
- English names for user-added reference ids (they show `label_pt`).

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | A search box in the Shell header searches the selected person after 2+ characters, debounced 300 ms. | Typing "ferr" lists hits; 1 character lists nothing. |
| R2 | Matching ignores case and diacritics. | "tireoide" finds "Tireóide" and "TIREOIDE". |
| R3 | Searched: every `.md` and `.csv` under `people/<id>/` except `attachments/`. | A term only in an attachment PDF is not found; a term in `visits/*.md` is. |
| R4 | A query matching an analyte's label or synonym also returns that analyte's lab rows, even if the row text does not contain the query. | "TSH" and a synonym of it return the same lab rows. |
| R5 | Each hit shows date (from file name, frontmatter, or row), file, and a snippet with the match highlighted; at most 200 hits, newest first, with "mais resultados não mostrados" when capped. | Fixture with 250 matches shows 200 and the note. |
| R6 | Opening a hit: `.md` → document view; lab row → Labs tab scrolled to the analyte; measurement row → Measurements; problems/actions → Overview. | Each hit type opens as listed. |
| R7 | Search stays inside the person folder via the root-confined resolver; symlinks escaping the root are not followed. | Unit test with an escaping symlink (Unix). |
| R8 | Search over the demo person returns in under 200 ms; over a 2,000-file synthetic person in under 1 s. | Timing measured with a release build on the developer machine during verification; a debug `cargo test` only guards against gross regressions (5x thresholds). |
| R9 | A language selector (Português / English) on Home, Notices, and Settings switches the whole UI immediately and persists per computer; the default follows the OS language (pt-* → Português, otherwise English). | Switch on Settings → every visible text changes without reload; restart keeps it. |
| R10 | The English dictionary has exactly the pt-BR keys. | `en.ts` typed as `Record<Key, string>`: a missing or extra key fails `npm run check`. |
| R11 | Dates and numbers follow the UI language: pt-BR `DD/MM/YYYY` with comma decimal; en `YYYY-MM-DD` with point decimal (§4.3). | Same chart in both languages shows the respective formats. |
| R12 | Errors from commands carry a stable code and parameters; the frontend shows `t("error.<code>")`, falling back to the raw message for unknown codes. | Forcing "path outside root" shows the translated text in each language. |
| R13 | The create flow offers the record language (Português, English) and country; the number format follows the language by default. | Creating an English record produces `AGENTS.md` and templates in English with point decimals; golden files exist for the 4 English variants. |
| R14 | The analyte and metric names in the UI follow the UI language when an English label exists; otherwise `label_pt`. | Chart title "Hemoglobin" in English UI; a user-added analyte keeps its `label_pt`. |
| R15 | Prompts follow the **record** language (the agent's conversation language); UI chrome follows the UI language. | English UI on a pt-BR record shows English labels around Portuguese prompt texts; a note explains it. |
| R16 | The record language can be changed in Settings through the upgrade preview, with a warning that existing files keep their language. | Change pt-BR → en: preview lists managed files; people files untouched. |
| R17 | Demo data exists in English and is used when the UI is English. | English UI → demo opens with English content. |
| R18 | Imaging conclusion extraction recognizes `Conclusion` for English records. | Unit test. |
| R19 | No new capability, plugin, network host, or dependency. | Diff review (accent folding is implemented in code, no Unicode crate). |

## 4. Chosen approach

### 4.1 Search (4A)

- Command `search(person, query) -> SearchResult { hits: Vec<Hit>, truncated: bool }` in a new `app/src-tauri/src/search.rs`:
  - normalize: lower-case and fold Latin diacritics with a fixed table (á à â ã ä → a, ç → c, é ê → e, í → i, ó ô õ ö → o, ú ü → u, ñ → n, and upper-case forms);
  - walk `people/<id>/` sorted, skipping `attachments/` and symlinks, reading `.md` and `.csv` through the confined resolver;
  - `.md`: match per line; date from the `YYYY-MM-DD_` file prefix or frontmatter `date`; kind `document`;
  - `.csv`: match per row (joined fields); date from the row's date column when the file has one; kind from the file (`lab`, `measurement`, `problem`, `action`, `other`) and, for labs, the `analyte_id`;
  - analyte expansion: if the normalized query is contained in a normalized `label_pt`, English label, `id`, or synonym of `reference/analytes.csv`, add every `lab-results.csv` row with that `analyte_id`;
  - snippet: up to 160 characters around the first match, with the match range returned for highlighting;
  - sort newest first (undated last), cap 200.
- UI: search input in the `Shell` header; results replace the main area like the document view (`SearchResults.svelte`); Escape or clearing the box returns. Labs opens with the analyte scrolled into view (an `id` anchor per analyte chart in `Labs.svelte`).

### 4.2 Reactive text catalog (4B)

- `app/src/lib/i18n/en.ts`: `export const en: Record<Key, string> = { … }`.
- `index.ts`: `locale` becomes `$state<"pt-BR" | "en">` in a `.svelte.ts` module; `t`, `label`, `fmtDate`, `fmtNumber` read it, so templates re-render on change. `setLocale(l)` saves through a new command `set_ui_language`.
- `AppState.ui_language: Option<String>`; `None` → OS language via `navigator.language`.
- Selector component `LanguageSelect.svelte` on Home, Notices, and Settings (app section).

### 4.3 Formats

- pt-BR: dates `DD/MM/YYYY` (partial `MM/YYYY`, `YYYY`), comma decimal.
- en: dates `YYYY-MM-DD` as stored (unambiguous across US/UK readers), point decimal.

### 4.4 Error codes

- `app/src-tauri/src/error.rs`: `AppError { code: &'static str, params: BTreeMap<String, String>, message: String }`, serialized as an object; `impl From<hr_core::…::Error>` maps each variant to a code. Every command returns `Result<T, AppError>`; existing pt-BR messages become `message` (fallback) and catalog entries `error.<code>` in both dictionaries.
- `errorText(e)`: object with a known code → `t("error." + code, params)`; otherwise `message`; strings and other values as today.

### 4.5 English records

- `method/locales/en/`: `templates/` (same files and section structure, English headings: Findings, Conclusion, …), `README.md`, `format.md`, `prompts.toml` (same keys as pt-BR, including Phases 1–3 prompts). A test asserts both `prompts.toml` files have the same keys, groups, and `sections`.
- `method/rules/core.md` is already English; `{{language}}` drives the conversation language.
- `method/reference/labels-en.csv` (`kind,id,label` for analytes and metrics), embedded in the binary, **not** copied into records. `dashboard.rs` returns `label_en: Option<String>` beside `label_pt` for analytes and metrics; the UI picks by locale.
- Create flow (Phase 2 step 3, "Perfil") gains language (Português, English) and country (Brasil, United States, United Kingdom, Portugal, Other); number format: pt-BR → comma, en → point (base spec §4.5 rule files exist).
- Settings: record language change → `plan_settings` with the new language → upgrade preview; warning text that existing records are not translated.
- Imaging conclusion heading per record language: `Conclusão` / `Conclusion`.
- Demo: `method/demo/en/people/demo/…` (translated copy); `open_demo` picks by UI language and creates the record in that language.
- Golden files: 4 more variants (`en-lay-git`, …).

## 5. Alternatives considered

- **Search index file or SQLite:** forbidden by the base spec (no index files) and unnecessary at this size.
- **Unicode normalization crate:** a dependency for a fixed set of Latin accents; rejected for a table.
- **English labels as a new column in `reference/*.csv`:** needs a schema migration and column-aware reference merges; rejected for an embedded UI-only table.
- **i18n library:** still not needed; typed dictionaries and a reactive locale cover two languages.
- **Prompts in the UI language:** would make the agent answer in a language different from the record's files. Rejected.

## 6. Failure and edge cases

- Query with only spaces or punctuation → no search.
- Unreadable or non-UTF-8 file → skipped (counted, reported as "N arquivos não puderam ser lidos").
- Very long lines → snippet window only.
- Search while files change → results reflect the moment of the search; no live update.
- UI language English on a pt-BR record with pt-BR panel names → panel labels translated through `label("panel", …)`; analyte names from `labels-en.csv`.
- Unknown error code → raw message.
- Language change of a record with user-edited managed files → normal three-way merge rules apply.

## 7. Cross-cutting concerns

- **Security:** search uses the confined resolver; no new writes besides `ui_language` in app state.
- **Privacy:** no network.
- **Compatibility:** no schema change; English records are schema v2 like pt-BR records. Existing records are unaffected unless the user changes their language.
- **Performance:** R8 thresholds; search runs off the main thread.

## 8. Validation strategy

| Req | Method |
|-----|--------|
| R1–R8 | `search.rs` unit tests (folding, CSV kinds, analyte expansion, attachment skip, symlink skip, cap, sort, timing); user checks hit navigation. |
| R9–R11 | `npm run check` (typed `en`); user switches language on every screen. |
| R12 | Unit tests for `AppError` mapping; user forces two error cases. |
| R13, R16–R18 | Generation tests and golden files for en; prompt key parity test; user creates an English record and changes a record's language. |
| R14–R15 | `dashboard` test for `label_en`; user check. |
| R19 | Diff review. |

## 9. Decisions and assumptions

### Resolved (user, 2026-12-13)

- English comes last, translating everything at once, unless English-speaking users appear earlier.
- Plans are written just before each phase.

### Implementer-chosen (open to objection at spec review)

- English labels via an embedded UI-only table (no schema change).
- English dates as ISO `YYYY-MM-DD`.
- Country list (Brasil, United States, United Kingdom, Portugal, Other); country only stored and passed to the recommendation rules.
- Search scope: selected person; cap 200; debounce 300 ms.
- Record language change allowed through the upgrade preview.
