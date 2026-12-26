# Labs view of Exames: compact list — design

Status: approved by the user on 2026-12-21 ("Aprovo a spec"). Implementation plan: [`docs/plans/2026-12-21-labs-tab-plan.md`](../plans/2026-12-21-labs-tab-plan.md).

Decisions in §9 marked "user" were made by the user in conversation on 2026-12-21.

Adapted on 2026-12-26 to v0.7.0, where labs moved from their own tab into the Exames screen. The approved requirements are the same; only the names of screens, files and documents, and the consequences of the move, changed.

In this document, "Labs" is the "Laboratório" view of the Exames screen.

## 1. Context and problem

The Exames screen (`app/src/lib/components/Exams.svelte`) has a selector, "Laboratório / Imagem / Medidas", and the AI analyses below the selected view. "Laboratório" is selected first; the selection (`examView` in `Shell.svelte`) is kept while the record is open.

Labs (`app/src/lib/components/Labs.svelte`) renders, for every analyte, an ECharts chart and the full results table, all at once, grouped by panel. So the AI analyses are only reachable after every chart and table.

Confirmed current behavior (timings and page height measured on 2026-12-21, before v0.7.0; `Labs.svelte` and `Measurements.svelte` have not changed since):

- **Hard to scan.** Each analyte takes most of a screen. With the synthetic large record (43 analytes, 2,421 rows) the page is about 83,000 px tall.
- **Slow.** In the built UI, in a browser with mocked Tauri calls, opening Labs with that record took 1.9–2.0 s and clearing the text filter 1.75 s (29,107 DOM elements). The Rust side takes 83 ms to load the same person.
- **Weak filter.** It matches `label` and `label_en` only, as a substring, and is accent-sensitive: "Hb" does not find Hemoglobina, although `reference/analytes.csv` lists that synonym. The global search already matches synonyms and folds accents (`app/src-tauri/src/search.rs`).
- **No view of what is abnormal.** The latest value and its flag show in each card, but there is no way to list only those.
- **State is lost.** Opening a report ("laudo") replaces the screen with `DocumentView`; `Labs.svelte` is unmounted, so the filter and the position are gone on return. The same happens to the filter when another Exames view is selected.
- **Overflow.** At the 480 px minimum width, the measurements table is wider than its card. The labs table has more columns and the same styles.

For a lab hit, the global search selects the Labs view, opens Exames and scrolls to `#analyte-<id>` (`pick` in `Shell.svelte`).

Data facts that bind the design:

- `flag` is `H`, `L`, `A` or empty. The agent copies it from the report or, when the report has none, derives it from the reference bounds (`method/rules/core.md`). The app never derives flags (base design §4.7).
- `AnalyteSeries.rows` holds every row verbatim, oldest first (by date, then file line). `points` holds only numeric values in the main unit.

Binding contracts, from [`docs/CONTEXT.md`](../CONTEXT.md): D1 (the app does not interpret), D4 (no format change), D6 (UI and record languages are separate), D8 (seven navigation entries, tokens, Lucide icons). From `AGENTS.md`: UI strings in both catalogs.

## 2. Goals and non-goals

Goals:

1. Show the state of every analyte at a glance: latest value, flag, previous value, evolution and date, one line each.
2. Keep all of today's detail (chart, full table, report links) one click away.
3. Find an analyte by any of its names, and list the ones whose latest result is abnormal.
4. Make opening and filtering Labs feel immediate with thousands of rows.

Non-goals:

- Any change to the record format, the validator, the agent rules or `schema_version`.
- The app computing flags, or judging whether a rise or fall is good or bad.
- Period selection, sorting options, favorites, several analytes in one chart, export or printing.
- Changes to the Exames selector, the Imaging view or the AI analyses section.
- A redesign of the Measurements view, beyond the overflow fix in R12.
- Changes to the health summary, Início or the global search backend.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|---|---|
| R1 | Labs opens as a list: one row per analyte, grouped under the current panel headings and order, all collapsed. | Opening Labs shows no chart and no results table; every analyte of the record has exactly one row. |
| R2 | Each row shows the name, the headline value with its unit and flag, the previous value, a mini chart and the headline date. | For the demo person, each row matches the CSV by the rules in §4.2. |
| R3 | Clicking a row expands its detail right below it: today's chart and full table with report links. Several can be open. Clicking again collapses it. | Two analytes open at once; the detail has the same rows, notes and links as today. |
| R4 | "Recolher todos" is shown while at least one analyte is open, and collapses all. | One click closes every detail; the button disappears. |
| R5 | A "Só alterados" toggle, with the count, lists only analytes whose headline result has a flag. | The count equals the listed rows when no text is typed; an analyte abnormal in the past and normal now is not listed. |
| R6 | The text filter matches the label, English label, id, synonyms and the names printed in the reports, ignoring case and accents. It combines with the toggle. | "Hb", "hemoglobina" and "HEMOGLOBINA" find Hemoglobina; "tireotrofina" finds TSH; "acido" finds names with "Ácido". |
| R7 | With no match, Labs says so and offers to clear the filters. | A filter with no match shows the message; the button restores the full list. |
| R8 | A lab hit in the global search opens Labs with that analyte expanded and in view, whatever the filters were. | With "Só alterados" on, a hit for a normal analyte turns the filters off, expands it and scrolls to it. |
| R9 | Text filter, toggle and open analytes survive opening a report, selecting another Exames view or going to another screen, and are reset when the person or the record changes. Coming back from a report opened in Labs returns to the analyte it was opened from. | Open LDL, open its report, close it: LDL is open and in view with the same filters. Switch person: all collapsed, no filter. |
| R10 | With the synthetic record (about 43 analytes, 2,400 rows), opening Labs and changing or clearing filters with all collapsed is immediate. | Same measurement as in §1: opening Exames in the Labs view ≤ 200 ms, each filter change ≤ 100 ms. |
| R11 | The list works with keyboard and screen reader. | Tab reaches each row; Enter or Space toggles it; `aria-expanded` is announced; the flag is text, not only color. |
| R12 | At 480 px, neither the Labs nor the Measurements view of Exames scrolls horizontally as a page. | No horizontal page scrollbar with a detail open; wide tables scroll inside their card. |
| R13 | All new text is in both catalogs, and light and dark themes work. | `npm run check` passes; visual check in both themes. |

## 4. Chosen approach

### 4.1 Layout

```text
[ Laboratório | Imagem | Medidas ]                          ← Exames selector, unchanged

Filtrar exames…            [ Só alterados (3) ]      Recolher todos
(Hemograma) (Lipídios) (Glicemia e insulina) …              ← sticky, as today

Lipídios
    Exame               Último           Anterior   Evolução    Data
 ▸  Colesterol total    182 mg/dL        176        ⌁⌁⌁         18/06/2026
 ▾  LDL                 148 mg/dL [alto] 139        ⌁⌁⌁         18/06/2026
    ┌ legend · chart with reference band · full table ┐
 ▸  HDL                 52 mg/dL         51         ⌁⌁⌁         18/06/2026

Análises da IA …                                            ← unchanged
```

- One card per panel, holding its rows. Panel chips keep their behavior and list only panels with visible rows.
- The column headings are visual labels per panel card.
- "Só alterados" is a single on/off button, not a second `.seg` group: `.seg` stays for choosing one view among several.
- The chart legend moves from the top of Labs into each open detail, where the chart is.
- Below 900 px the mini chart is hidden. Below 600 px the row wraps into two lines: name and value first, previous value and date below.

### 4.2 Row content

- **Headline row:** among the rows of the newest date, the last one with a flag; if none has a flag, the last one. So a flag is never shown next to another row's value, and a repeated test on the same date cannot hide an abnormal result.
- **Value:** the row's `value` verbatim through `fmtDecimals`, with its own `unit`, plus the existing flag pill.
- **Previous:** the last row with an older date, verbatim. Its unit is shown only when it differs from the headline unit. "—" when there is none.
- **Mini chart:** the last 12 items of `points`, positioned by real date, in a neutral color, with no axis, band or flag color. Fewer than 2 points: empty. It is a plain inline SVG `polyline`, not ECharts, and `aria-hidden`, since the text columns carry the values.
- **Date:** the headline row's date.
- A rise or fall is never colored or worded as good or bad (D1).

### 4.3 Abnormal filter

"Só alterados" keeps analytes whose headline row has a non-empty `flag`. The count covers the whole record, not the current text filter. With a count of 0 the toggle is disabled and reads "Só alterados (0)". Its tooltip says the mark comes from the record: "Marcados como alterados no registro, no resultado mais recente."

### 4.4 Components and data

- **Backend (`app/src-tauri/src/dashboard.rs`):** `AnalyteSeries` gains `synonyms: Vec<String>`, from the reference row's `synonyms` split on `|`, trimmed, without empty items. It is empty for analytes missing from the reference. `api.ts` mirrors it. This is an internal contract between the bundled UI and backend, not the record format.
- **`app/src/lib/labs.ts` (new, pure):** headline and previous row, abnormal check, accent folding, the filter over panels, and mini-chart coordinates. It has only type imports, so it runs outside Svelte.
- **`Labs.svelte`:** toolbar, chips and rows. Each row is a native `<button>` with `aria-expanded` and `aria-controls`; the detail is created only while open.
- **`LabDetail.svelte` (new):** legend, chart and table, moved from today's `Labs.svelte` unchanged in content.
- **`Shell.svelte`:** holds the Labs state (`text`, `abnormalOnly`, open ids and the id to return to), as it already holds `examView`, and resets it with the person. For a lab hit it clears the filters, opens the analyte and scrolls to it.
- **`Exams.svelte`:** passes the state through to `Labs`, since it unmounts with the screen.

Accent folding uses `normalize("NFD")` and removes combining marks. It does not need to equal the Rust folding, which covers the same accented letters used in Portuguese.

### 4.5 Why this is fast

The cost today is 43 charts and 2,421 table rows. Collapsed, Labs renders 43 light rows, and a chart and table exist only for open analytes. No virtualization or pagination is needed.

### 4.6 Superseded text

- Visual redesign spec §4.5, Labs item: the analyte cards are replaced by the list. The sticky chips and token colors stay.
- Base design §4.7, Labs: content rules (band, flags, comparators, units, verbatim table) are unchanged and apply to the detail.
- [Simpler navigation spec](2026-12-25-simpler-navigation-and-agent-skills-design.md) §4.5, Exames: not superseded. The selector, the analyses below it and "Adicionar exames" stay as they are.

## 5. Alternatives considered

- **Side panel (list left, detail right):** keeps the list position, but shows one analyte at a time, narrows the chart and needs another layout below 900 px.
- **Page per analyte:** most room for the chart, but comparing analytes means going back and forth.
- **Keep today's page and draw charts lazily on scroll:** fixes most of the time, not the scanning problem, and makes chips and search land on moving positions.
- **Arrow and difference instead of a mini chart:** compares two points only and makes tiny changes look relevant.
- **ECharts for the mini charts:** 43 chart instances bring back part of the cost.
- **Matching synonyms through the Rust search command:** a round trip per keystroke for data already loaded.

## 6. Failure and edge cases

- **One result:** previous is "—" and the mini chart is empty.
- **Qualitative values** ("Não reagente"): shown verbatim in the row; no mini chart; the detail keeps "Sem valores numéricos para o gráfico".
- **Newest row in another unit:** the headline shows that row's own unit. The chart rules are unchanged.
- **Spellings of microgram** (`ug`, `mcg`, `µg`): the same unit for the chart, so those rows share it; the table keeps the text of the record (user, 2026-12-26).
- **Comparator values** (`<0.5`): text verbatim; the mini chart uses the bound, as the main chart does.
- **All points equal, or all on one date:** the mini chart is a flat centered line, or empty. No division by zero.
- **Long names or values:** the name wraps; the value never truncates.
- **Files change while Labs is open:** the list updates and open analytes stay open. Ids that no longer exist are ignored.
- **Analyte disappears before returning from its report:** Labs opens without scrolling.
- **Report that is not Markdown:** it opens in an external program and Labs stays on screen, so there is nothing to return to and no later jump.
- **Very short filters:** "k" may match many names. This stays a plain substring match; there is no ranking.
- **Empty record:** today's empty state is unchanged.

## 7. Cross-cutting concerns

- **Compatibility:** no schema change, no upgrade notice, no method file touched. Records with older reference tables work; the filter uses the synonyms their file has.
- **Security and privacy:** no new command, capability, file access or network use.
- **Dependencies:** none added.
- **Tests:** the frontend has no test runner. `labs.ts` is tested with Node's built-in runner (`node --test`), which runs TypeScript files directly in the Node 22 used by CI and in newer versions. `package.json` gains an `npm test` script and CI a step for it.

## 8. Validation strategy

| Requirement | Validation |
|---|---|
| R2, R5, R6, §6 | Node unit tests of `labs.ts`: headline with repeated dates and flags, previous row, one result, qualitative, equal values, accents, synonyms, report names, combined filters. |
| R6 (synonyms) | Rust unit test: `synonyms` split, trimmed and empty for unknown analytes. |
| R1, R3, R4, R7, R8, R9, R11 | Browser check of the built UI with the demo data and mocked Tauri calls, then the user in the app. |
| R10 | Same browser measurement as in §1, before and after, with the synthetic record. |
| R12, R13 | Screenshots at 1100 px and 480 px, light and dark; `npm run check`. |
| Regressions | `cargo test --workspace`, `cargo fmt`, `cargo clippy`, `npm run build`. |

Browser timings are comparable with each other, not a guarantee for the Tauri window.

## 9. Decisions and assumptions

- User: the detail expands inside the list.
- User: "Só alterados" means the most recent result is abnormal.
- User: each row shows a mini chart and the previous value.
- Assumption: all collapsed on opening, including abnormal analytes; the toggle covers that need.
- Assumption: panel order and order inside a panel stay as in the reference table.
- Assumption: open analytes and filters are kept in memory only, not saved between sessions.
- Assumption: the overflow fix covers the Measurements table too, since it is the same problem and a small change.
