# Labs Tab: Compact List — Implementation Plan

- Spec: [`docs/specs/2026-12-21-labs-tab-design.md`](../specs/2026-12-21-labs-tab-design.md) (approved 2026-12-21)
- Date: 2026-12-21

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-21 ("Aprovo a spec"). Plan presented 2026-12-21; the user asked to save and push it on this branch, to continue later on another computer. That is not an implementation authorization. |
| Authorized phase | None yet. |
| Completed phases | None. |
| Verification status | Nothing implemented. Planning check only: `node --test` runs a `.mjs` test that imports a `.ts` file on Node 24 locally. Not yet confirmed on the Node 22 used by CI. |
| Blockers | None. |
| Next action | On the other computer: `git fetch`, `git switch feat/labs-list`, install dependencies (prerequisite 3), then ask the user to authorize Phase 1. |

## Goal

The Labs tab opens as a one-line-per-analyte list with latest value, flag, previous value, mini chart and date. Chart and table appear when a row is opened, abnormal results and any name of an analyte can be filtered, and the tab responds immediately with thousands of rows (spec R1–R13).

## Out of scope

Record format, validator, agent rules and `schema_version`; flags computed by the app; period selection, sorting, favorites, combined charts, export; a Measurements redesign beyond the overflow fix; changes to the Overview, health summary or global search backend; version bump, release, merge or push unless the user asks.

## Prerequisites

1. This branch contains `2f49a24` (person-switch guard, panel names, axis labels); this plan builds on it. When the branch was pushed, that commit was not yet on `origin/main`.
2. Work on the existing branch `feat/labs-list`. Further commits only when the user asks.
3. `cd app && npm ci`, and `npm run build` before `cargo test --workspace`.
4. For browser checks, outside the repository: the built UI with a script that mocks Tauri's `invoke`, fed with (a) the demo person and (b) a synthetic record of about 43 analytes and 2,400 rows. Both are fictitious. The scratch files used for the baseline were not kept in the repository; see "Browser check setup".

## Browser check setup

How the baseline was measured, to rebuild it outside the repository:

- **Data:** a scratch crate depending on `app/src-tauri` and `crates/hr-core` by path. It calls `demo::create(dir, None, "pt-BR")`, then writes JSON from `ops::record_info`, `dashboard::load_person(root, "demo", date)`, `ops::prompts` and `dashboard::document` for each Markdown file under `people/`.
- **Synthetic record:** the same demo folder with 2,400 rows appended to `people/demo/exams/labs/lab-results.csv`: the first 40 analytes of `reference/analytes.csv` on 60 quarterly dates from 2010, unit `default_unit`, references 12–16, no flag. Load it again and save as a second JSON.
- **Page:** a copy of `app/build` with a script before the app's own that defines `window.__TAURI_INTERNALS__` (`invoke`, `transformCallback`, `metadata` with `currentWindow` and `currentWebview`) and answers `app_state`, `open_record`, `record_info`, `load_person`, `read_document`, `prompts` and `search` from the JSON. Serve it on `127.0.0.1`, 1100×760.
- **Timing:** `performance.now()` around the click (or the `input` event of the filter), then `setTimeout(0)` and a forced layout (`document.body.offsetHeight`).

## Decision authority

- **Resolved (spec):** detail inside the list; "Só alterados" by the headline row; mini chart plus previous value; headline and previous rules (§4.2); all collapsed on opening; panel order unchanged; state in memory only; legend inside the detail; no new dependency; Node's built-in test runner.
- **Delegated:** helper, prop, class and i18n key names; exact column widths and row styling with existing tokens; mini chart size; wording of new strings in the tone of the existing ones; test names and layout.
- **Needs renewed approval:** any new dependency; showing any trend as good or bad; any change to what the detail shows; relaxing the R10 targets; touching the record format or agent rules.

## Phase 1 — The list (spec R1–R8, R10, R11, R13)

Goal: the new tab, complete in daily use, including global search hits.

### 1.1 Synonyms from the backend

- Files: `app/src-tauri/src/dashboard.rs`, `app/src/lib/api.ts`.
- Add `synonyms: Vec<String>` to `AnalyteSeries`. `analyte_series` sets it empty; `lab_panels` fills it next to `label_en`, splitting the reference `synonyms` on `|`, trimming and dropping empty items. Mirror as `synonyms: string[]` in `api.ts`.
- Test: `"Hb| Hgb |"` gives `["Hb", "Hgb"]`; an analyte outside the reference gives an empty list.
- Acceptance: `cargo test --workspace` passes.

### 1.2 Pure logic and its tests

- Files: `app/src/lib/labs.ts` (new), `app/unit/labs.test.mjs` (new), `app/package.json`, `.github/workflows/ci.yml`.
- `labs.ts`, with `import type` only:
  - headline row and previous row of an analyte (spec §4.2);
  - abnormal check and count;
  - `fold(text)`: NFD, combining marks removed, lower case;
  - the panel filter by text and abnormal toggle, dropping empty panels. Names searched: `label`, `label_en`, `id`, `synonyms`, and the distinct `rows[].label`;
  - mini-chart coordinates for the last 12 points in a given width and height; empty for fewer than 2 points or a single date; centered when all values are equal.
- `package.json`: `"test": "node --test unit/*.test.mjs"`. `app/unit/` is outside the svelte-check scope, so no Node type package is needed.
- CI: `npm test` in the frontend step, after `npm run check`.
- Tests: one flagged and one normal row on the newest date, in both orders; previous row skips the same date; one row; qualitative; equal values; "Hb", "acido", upper case; report-only name; text plus toggle; an analyte abnormal only in the past is excluded.
- Acceptance: `npm test` passes. If Node 22 in CI does not run TypeScript directly, add `--experimental-strip-types` to the script; do not add a dependency.

### 1.3 Detail component

- Files: `app/src/lib/components/LabDetail.svelte` (new), `Labs.svelte`.
- Move the legend, `Chart`, "no numbers" text and table, with their styles, unchanged in content.
- Acceptance: the detail of an analyte matches the current card, row by row.

### 1.4 List and toolbar

- Files: `Labs.svelte`, `app/src/lib/i18n/pt-BR.ts`, `app/src/lib/i18n/en.ts`.
- Toolbar: text filter, "Só alterados (n)" as a `button` with `aria-pressed` (disabled at 0, tooltip from spec §4.3), "Recolher todos" while something is open.
- Sticky panel chips as today. One card per panel with column labels and rows.
- Row: `<button aria-expanded aria-controls>` with a Lucide chevron, name, value, unit, flag pill, previous value, inline SVG `polyline` (`aria-hidden`) and date. Keep the wrapper id `analyte-<id>`. `LabDetail` is created only while open.
- No-match message with a "clear filters" button.
- Styles from tokens only; a neutral color for the mini chart; mini chart hidden below 900 px; two-line row below 600 px.
- Acceptance: R1–R7, R11, R13.

### 1.5 State in the shell and search hits

- File: `app/src/lib/components/Shell.svelte`.
- Keep `{ text, abnormalOnly, open }` in `Shell` and bind it to `Labs`; reset it in the existing `$effect` on `person`, next to `data = null`. A record change already remounts `Shell` (`{#key screen.info.root}`).
- `pick()` for a lab hit: open the tab, clear both filters, add the analyte to `open`, then `scrollTo`.
- Acceptance: R8.

### Phase 1 verification

- `npm run check`, `npm test`, `npm run build`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Browser: demo values compared with the demo CSV; open, close, collapse all; both filters; no match; a mocked lab hit with filters on; keyboard toggling; light and dark at 1100 px; no console errors.
- Timing with the synthetic record, by the method of spec §1: opening ≤ 200 ms, each filter change ≤ 100 ms. Report the numbers next to the 1.9–2.0 s and 1.75 s baseline.

### User validation gate 1

Report changes, check results, timings and limits, then stop. For the user to test in `cd app && npm run tauri dev`, with their own record:

1. Open Exames and check a few latest and previous values against the reports.
2. Turn on "Só alterados" and confirm the list makes sense.
3. Type "Hb" and a name without accents.
4. Open two analytes and compare them; open a report.
5. Search an analyte in the top bar and click a lab result.

Complete when the user confirms. Phase 2 needs explicit authorization.

## Phase 2 — Returning and narrow window (spec R9, R12)

Goal: no lost place when coming back from a report, and no page overflow at 480 px.

### 2.1 Return to the analyte

- Files: `Shell.svelte`, `Labs.svelte`.
- Add a return id to the Labs state. Opening a report from a detail sets it to that analyte. When `Labs` mounts with it set, scroll to the analyte and clear it. `go()` clears it, so choosing a tab never jumps.
- If the analyte no longer exists, do nothing. Filters and open rows already persist from 1.5.
- Acceptance: R9, including a report opened from inside another document, and a person switch.

### 2.2 Narrow window

- Files: `LabDetail.svelte`, `Measurements.svelte`, and the row styles of `Labs.svelte`.
- Wrap both tables in a container with horizontal scrolling. Confirm in the browser which elements widen the page at 480 px and fix only those in these two tabs.
- Acceptance: R12, with a detail open: the document is not wider than the window.

### 2.3 Project memory

- Files: `docs/TODO.md`, `docs/DECISIONS.md` (D8: Labs is a list with details on demand, citing the spec), `AGENTS.md` (`npm test` among the verified commands, after running it), and this plan's execution state.
- Acceptance: no duplicated or stale text.

### Phase 2 verification

- Same automated commands as Phase 1.
- Browser: return from a report with filters on and two analytes open; switch tab and person; 480 px and 1100 px, light and dark, in Labs and Measurements.

### User validation gate 2

Report and stop. For the user to test: open a report from an analyte far down the list and close it; shrink the window to its minimum in Exames and Medidas. Complete when the user confirms. Commit, merge, version bump and release only on request.

## Risks and safeguards

- **A wrong headline value would mislead.** The rule lives in one tested function, and gate 1 asks the user to compare with real reports.
- **Clinical data hidden by a filter.** The toggle shows its count, the no-match message offers to clear filters, and search hits clear them.
- **Live updates.** The file watcher reloads the person while details are open: keep rows keyed by analyte id and check with a mocked change event that open details stay open.
- **Sticky chips over targets.** Keep the existing `scroll-margin-top` so scrolled rows are not covered.
- **Browser timings differ from the Tauri window.** Compare only with the baseline taken the same way, and ask the user how it feels at gate 1.
