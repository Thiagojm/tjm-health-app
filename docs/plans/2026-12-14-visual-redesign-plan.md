# Visual Redesign — Implementation Plan

- Spec: [`docs/specs/2026-12-14-visual-redesign-design.md`](../specs/2026-12-14-visual-redesign-design.md) (approved 2026-12-14)
- Date: 2026-12-14

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-14 ("Aprovo a spec"). Phase 1 authorized 2026-12-14 ("Implementar Fase 1"). Phase 1 validated and Phase 2 authorized 2026-12-14 ("Funcionou, commit, push e siga"). Phase 2 validated and Phase 3 authorized 2026-12-14 ("Funcionou, siga Fase 3"). Phase 3 validated and Phase 4 authorized 2026-12-14 ("Commit, push e Fase 4"). Phase 4 validated and Phase 5 authorized 2026-12-14 ("Funcionou, siga Fase 5"). Phase 5 dark mode confirmed working by the user, who asked for a theme option in Settings (2026-12-14, "Funcionou, como alterno entre claro e escuro? Seria bom colocar uma opção nas configurações"). Theme option validated 2026-12-14 ("Funcionou, commit e push"). |
| Authorized phase | None — all phases complete. |
| Completed phases | Phase 1 implemented, validated by the user, committed and pushed on `feat/visual-redesign`. Phases 2 and 3 implemented, validated by the user, committed and pushed. Phases 4 and 5 (with the Settings theme option) implemented, validated by the user, committed and pushed. |
| Verification status | Phase 1: `npm run check` 0 errors, 0 warnings; `npm run build` passes (Inter woff2 bundled); R1 grep finds no color literals in `app/src/lib/components` outside the `ConsultSummary` print rules, and `charts.ts` literals only in the `FALLBACK` block. Home rendered in `npm run tauri dev` with the teal palette and Inter (screenshot); record views and charts not yet seen — part of the user gate. |
| Implementation choices (Phase 1) | `FLAG_COLOR` now holds CSS variable references (`var(--danger)` etc.) for HTML use; charts take resolved colors from `chartTheme()`, which reads the tokens with `getComputedStyle` and falls back to light literals. The reference band uses `rgba()` built from the brand hex (ECharts does not parse `color-mix()`); component CSS uses `color-mix()` for brand tints. Badges are borderless pills on `--bg`. Global `.info` callout added beside `.error/.warn/.ok`. Buttons became `inline-flex` (for icons) except `button.link`. The old tab bar picks up the global button hover (teal underline and tint) until Phase 2 replaces it. Lucide `History` and `TriangleAlert` are package aliases (canonical files `rotate-ccw-clock`, `triangle-alert` alias); imported by alias name. |
| Implementation choices (Phase 2) | The sidebar collapses to icons with a CSS media query only (`--sidebar-w` token in `app.css`: 232 px, 64 px below 900 px), so `Sidebar` has no `collapsed` prop; in that mode labels stay in the accessibility tree and the person menu opens as a fixed popover beside the rail. The disclaimer footer starts at `--sidebar-w` on the record screen. Page descriptions live in `page.<tab>.desc`; Settings and About descriptions describe their actual sections. "Resumo para consulta" moved to the Overview page header (Overview lost `onsummary`). Alerts are rounded boxes with a level icon and a 4 px left bar inside the content column (also on Home). `scroll-margin-top` is a global rule on `[id^=panel-|analyte-|metric-]`. Phase 2 checks: `npm run check` 0/0, `npm run build` passes; demo seen in `tauri dev` (sidebar, top bar, alerts, Overview header with summary button, Exames). Narrow width, multi-person menu, drag-and-drop and search not yet exercised — user gate. |
| Implementation choices (Phase 3) | `Recent.people` comes from `plan::read_config` when the record exists (read errors logged at `debug`, empty list). `forget_recent` maps save errors with `AppError::internal`, like `accept_notices`. Home: the app icon moved to a shared `AppMark.svelte` (also used by the sidebar) and avatar letters to `$lib/initials.ts`; recent cards show the first person's initials (a folder icon when there are no names), names joined with ", " (3 max + `home.more`), full names in the tooltip. Action cards got short descriptions (`home.create_text`, `home.open_text`; demo reuses `home.demo_text`); `home.not_found` lost its parentheses (now a badge). After removal `+page.svelte` reloads only `api.appState()`. The notices screen already uses the same centered `.panel` width, so it was left unchanged. Phase 3 checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (new `remove_recent_keeps_the_others_in_order`), `npm run check` 0/0, `npm run build` pass; Home seen in `tauri dev` with a name and a missing entry. Removing an entry, restart persistence and multi-person names not yet exercised — user gate. |
| Implementation choices (Phase 4) | New `StatTile`, `EmptyState` (icon, title, text slot, optional action, `compact` for lists inside cards) and `StepIndicator` (`role="img"`, `aria-label` = `create.step`). `icons.ts` gained `KIND_ICON` (timeline kinds) and `UI_ICON`. Overview: four tiles (actions with urgent-else-overdue line, active problems with monitoring line, latest lab date + title, inbox) — the first two scroll to `#ov-actions`/`#ov-problems`; Ações/Problemas cards, new-labs banner, Última análise, then Eventos recentes (kind icons) beside Validação; urgent/overdue carry an alert icon. Labs, Imaging, Measurements and Timeline take an optional `onstart` (Shell passes `go("start")`) for the empty-state action "Ver primeiros passos"; Recommendations uses a compact empty state; search with no hits uses `EmptyState` + `search.empty_text`. Labs: sticky pill chips under the top bar, analyte header with latest value and flag pill, larger `scroll-margin-top` to clear the chips. Timeline: kind icon on a vertical line. Imaging items are cards. Inbox drop area: upload icon, dashed brand border. AdoptWizard has no numbered steps today; it shows a 2-step indicator (form → preview), hidden on the report. Settings, About, Onboarding, FirstSteps and DocumentView already use `.panel` and tokens; left unchanged. Phase 4 checks: `npm run check` 0/0, `npm run build` passes; R1 grep finds only the print rules and the white folder in `AppMark` (Phase 3). |
| Implementation choices (Phase 5) | Dark tokens in one `@media (prefers-color-scheme: dark)` block in `app.css`, plus `color-scheme: light dark` on `:root`; text pairs computed at >= 6:1 (body 13.8:1, muted 6.8:1 on surface, status foregrounds on their soft backgrounds 6.7–7.4:1). In dark the brand gets lighter and `--on-brand` dark (`#0b1a1d`), so primary buttons are light teal with dark text. The app mark uses new `--mark-bg`/`--mark-fg` tokens that keep the icon colors in both themes. `theme.svelte.ts` holds `theme.dark` from `matchMedia`; `chartTheme()` reads it, so the `Chart` effect (which reads its `option` prop) rebuilds Labs/Measurements options on an OS switch — no change to `Chart.svelte` or the views. Print: `ConsultSummary` also hides `.sidebar`/`.topbar`, makes `.shell` a block, and forces `color-scheme: light` and white on `:root`/`html`. Phase 5 checks: `npm run check` 0/0, `npm run build`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass. Live OS switch, dark print preview and the R16 regression list not exercised by the agent — user gate. |
| Theme option (Phase 5, user request) | Settings → "Aparência" with a `ThemeSelect` (Seguir o sistema / Claro / Escuro), saved via new command `set_ui_theme` into `AppState.ui_theme` (`None` = system; invalid → `app.bad_theme`), returned by `app_state` and applied on load in `+page.svelte`. The dark tokens moved from the media query to `:root[data-theme="dark"]`; `theme.svelte.ts` resolves choice + `matchMedia` and sets `data-theme` on `<html>` (applied at module load, so the OS theme shows before the saved choice arrives). Print rules also reset `:root[data-theme="dark"]`. Checks: `cargo fmt --all --check`, `cargo clippy -D warnings`, `cargo test --workspace` (state round-trip covers `ui_theme`), `npm run check` 0/0, `npm run build` pass. Not seen in the app by the agent — user gate. |
| Blockers | None. |
| Next action | Plan complete. Merging `feat/visual-redesign` (PR) and any release need a separate request. |

## Goal

The app has the clinical teal identity, a grouped sidebar with icons, page headers, a redesigned Home (recent records with people names and removal) and Overview, styled empty states and wizards, and a dark theme that follows the OS — with every current flow working as before (spec R1–R18).

## Out of scope

Feature, record-data, schema, method or alert-rule changes; new or removed screens; a manual theme toggle (later requested by the user and added in Phase 5); wizard logic changes; layouts below 480 px; visual regression tests; version bump, release, commits or pushes unless separately requested.

## Prerequisites

- Work on a new branch off `main` (for example `feat/visual-redesign`); creating it is the first implementation action of Phase 1.
- `cd app && npm ci`; Rust stable; `npm run tauri dev` runs.
- Test data: the demo record (Home → Ver demonstração), one real record with 2+ people, and one freshly created empty record.

## Decision authority

- **Resolved (spec):** sidebar groups and items, palette tokens (§4.1), Lucide + Inter dependencies, icon map (§4.2), layout (§4.3), Overview structure (§4.4), Home and recent-records behavior (§4.5, §4.8), chart theming and dark mode via `prefers-color-scheme` (§4.6).
- **Delegated to the implementer:** component/file names beyond those in the spec, exact dark-mode hex values within the contrast criterion, spacing values, nearest-equivalent Lucide icon when a name is missing, CSS organization inside `app.css`.
- **Needs renewed approval:** any further dependency, any Rust change other than §4.8, moving or removing a screen, changing a flow's behavior, persisting a new setting.

---

## Phase 1 — Design foundation

**Goal:** tokens, font, icons package and global component styles in place; every screen picks up the new look with no layout change yet.

**Files:** `app/package.json`, `app/package-lock.json`, `app/src/routes/+layout.svelte`, `app/src/lib/app.css`, `app/src/lib/icons.ts` (new), `app/src/lib/charts.ts`, components with color literals: `Alerts`, `Diff`, `Inbox`, `Labs`, `Markdown`, `Overview`, `SearchResults`, `Shell`, `Timeline`.

Steps:

1. **Branch and dependencies.** Create `feat/visual-redesign` off `main`. `npm install @lucide/svelte @fontsource-variable/inter`. Import the font once in `+layout.svelte`. Accept: `npm run build` passes.
2. **Tokens.** Rewrite `:root` in `app.css` with the light tokens of spec §4.1 (brand, surfaces, text, status pairs incl. `--ok`, `--info`, `--ai`, radii, shadows, `--focus`); keep `--panel` and `--accent`/`--accent-soft` as aliases (`--accent: var(--brand-600)`) so untouched components keep working. Font stack `"Inter Variable", system-ui, …`; heading scale; `tabular-nums` utility. Accept: the app renders with the teal accent.
3. **Global component styles.** In `app.css`: buttons (primary, secondary, ghost, danger, `.icon-btn`), inputs/selects/search (height, focus ring), `.card` with `.panel` as alias (radius-md, shadow-sm, no heavy border), badges as soft status pills, tables (header `--surface-2`, row hover), `.error/.warn/.ok/.info` callouts with left bar, `:focus-visible` ring, thin scrollbar. Accept: buttons/inputs/cards on every screen show the new style.
4. **Icon map.** `app/src/lib/icons.ts` exporting the nav-key → icon and alert-level → icon maps of spec §4.2 (verify names against the installed `@lucide/svelte`). Accept: `npm run check` passes.
5. **Remove color literals.** Replace the 17 component literals with tokens (`--brand-50`, `--ai-soft`/`--ai`, `--info-soft`/`--info`, `--ok-soft`, `--surface-2`, `--warn-soft` for search `mark`, brand with alpha via `color-mix(in srgb, var(--brand-600) 15%, transparent)`). Leave `ConsultSummary` `@media print` rules. Accept: R1 grep finds literals only in print rules.
6. **Chart theme (light).** Add `chartTheme()` in `charts.ts` reading resolved custom properties (normal series, flags H/L/A → danger/info/warn, band, reference line, axis text, grid lines, tooltip background, measurement palette brand/ai/warn) with light literal fallbacks defined once; option builders use it; `FLAG_COLOR` stays exported (as a getter function or values from the theme — update `Labs.svelte` accordingly). Set ECharts axis label/line colors from the theme. Accept: Labs and Medidas charts use the teal palette; flags keep distinct colors.

**Automated verification:** `npm run check` (0 errors, 0 warnings), `npm run build`; grep for color literals (R1).

**User testing (validation gate):** `cd app && npm run tauri dev`; open the demo; visit every tab, the Home, Settings, and the create wizard. Expect: same layout as before, new teal colors, Inter font, rounded cards with soft shadow, visible focus ring when tabbing, charts in the new palette. Report anything unreadable or broken.

**Completion condition:** checks pass, no layout or behavior change, user confirms. **Stop here; Phase 2 needs explicit authorization.**

---

## Phase 2 — Record layout: sidebar, top bar, page headers

**Goal:** spec R3–R7, R11, R15.

**Files:** `app/src/lib/components/Shell.svelte`, new `Sidebar.svelte`, `TopBar.svelte`, `PageHeader.svelte`, `Alerts.svelte`, `app/src/lib/i18n/pt-BR.ts`, `app/src/lib/i18n/en.ts`, `app/src/routes/+page.svelte` (footer placement).

Steps:

1. **i18n.** Add keys (both catalogs): sidebar groups (`nav.group.health`, `nav.group.record`), page titles reuse `tab.*`; page descriptions `page.<tab>.desc` for all 10 tabs; top-bar tooltips (open folder, switch record); person menu (`person.menu`, add). Replace `tab.inbox` ("Inbox ({count})") and `tab.start_pending` with plain labels; remove the old keys from both catalogs. Accept: `npm run check` passes (key parity).
2. **PageHeader.svelte.** Props: `icon`, `title`, `description`, optional `actions` snippet. Accept: renders icon + h1 + muted description + right-aligned actions.
3. **Sidebar.svelte.** Props per spec §4.3 (`tab`, items with key/label/icon/group/badge/dot, `people`, `person`, `readOnly`, `collapsed`), callbacks `ongo`, `onperson`, `onadd`. Brand mark (inline app icon SVG + "Anamnesis"), person block with initials avatar and menu (2+ people; "+ Pessoa" at the end unless read-only; with one person a small ghost "+ Pessoa"), groups Saúde/Registro, footer Configurações/Sobre, `aria-current="page"` on the active item, active state when no document/search/add overlay is shown (same condition as today's `class:active`). Inbox count badge, Primeiros passos dot when `promptsPending`. Accept: all 10 views reachable.
4. **TopBar.svelte.** Search input with icon bound to the existing `query`/handlers (pass bindable value and callbacks; no logic move), record name = last segment of `info.root` with full path in `title`, icon buttons (Abrir pasta, Trocar registro) with `aria-label` + `title`. Accept: search works as before (2+ chars, Escape).
5. **Shell layout.** Replace `<header>` and `<nav>` with a CSS grid (`232px 1fr`; `64px 1fr` and `collapsed` labels hidden below 900 px via a `matchMedia`/`innerWidth` state or container query); content column holds TopBar, Alerts, then `<main>`. Render `PageHeader` above each tab view (not above document view, search results, add-person, compare, visit summary). Move "Resumo para consulta" into the Overview page header actions (Overview loses its own `.summary-bar`). Keep `go()`, `adding`, `docs`, `compare`, `summary`, search and alert effects unchanged. `scroll-margin-top` for `#panel-*`, `#analyte-*`, `#metric-*` to clear the sticky top bar. Accept: R3–R7.
6. **Alerts.** Icon per level from `icons.ts`, left color bar, tokens, inside the content column. Accept: R11.
7. **Footer** (disclaimer in `+page.svelte`): keep fixed, but offset/align to the content column on the record screen so it does not cover the sidebar footer items (or render it at the bottom of the sidebar column — implementer choice, must stay visible). Accept: Configurações/Sobre are never hidden behind the footer.

**Automated verification:** `npm run check`, `npm run build`.

**User testing (validation gate):** in `npm run tauri dev`: (a) demo — click every sidebar item; search "coles" and open a hit; Imagem → compare; open a document and go back; (b) real record with 2+ people — switch person from the avatar menu, add a person; (c) resize the window to ~480 px wide: sidebar shows icons only, no horizontal scrollbar; (d) Tab through the sidebar: focus ring visible; (e) drag a file over the window (non-read-only record): drop zone shows and the file reaches the Inbox.

**Completion condition:** checks pass, R3–R7/R11/R15 verified by the user. **Stop; Phase 3 needs explicit authorization.**

---

## Phase 3 — Home and recent records (backend §4.8)

**Goal:** spec R9, R17, R18.

**Files:** `app/src-tauri/src/appstate.rs`, `app/src-tauri/src/commands.rs`, `app/src-tauri/src/lib.rs`, `app/src/lib/api.ts`, `app/src/lib/components/Home.svelte`, `app/src/routes/+page.svelte`, i18n catalogs, possibly `app/src-tauri/tests/ops.rs` if a command-level test fits its pattern.

Steps:

1. **`AppState::remove_recent`.** Retain entries `!= path`; unit test in `appstate.rs` (removes the given path, keeps order of others, no-op for unknown path). Accept: `cargo test -p tjm-health-app` passes.
2. **`Recent.people`.** In `app_state`, when `exists`, call `hr_core::plan::read_config(Path::new(&p))` and collect `config.people.values().map(|s| s.name.clone())`; on error log at `debug` and use `vec![]`. Add `people: string[]` to `Recent` in `api.ts`. Accept: Home receives names (check in devtools or UI).
3. **`forget_recent` command.** `#[tauri::command] pub fn forget_recent(app: AppHandle, path: String) -> Result<(), AppError>`: load, `remove_recent`, save (map errors like `remember` does, but return them). Register in `lib.rs`; `api.forgetRecent(path)`. No capability change needed (custom commands). Accept: `cargo clippy --workspace --all-targets -- -D warnings` clean.
4. **Home redesign.** Hero card (inline app icon, name, tagline, language select top-right); three action cards (Criar primary, Abrir, Demonstração with `home.demo_text` as description), same handlers; recent list as cards: initials avatar or user icon, names joined (max 3 + "+n", full list in `title`), fallback to folder name when `people` is empty, muted full path, "não encontrado" badge and disabled open when missing, `X` icon button with the R18 label calling `onforget(path)`. Add i18n keys (remove label, "+{n}"). Accept: R9, R17.
5. **Wire removal.** `+page.svelte` passes `onforget` that calls `api.forgetRecent` then refreshes `app` via `api.appState()` (without re-running notices/update startup); errors go to the existing `error` area. Accept: R18.
6. **Notices screen** uses the same centered card width/hero style as Home.

**Automated verification:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`.

**User testing (validation gate):** open two real records (one with 2+ people) and close back to Home: names show above paths. Remove one entry, restart the app: it stays gone; its folder still exists and reopens (and returns to the list). Rename a recent record's folder in Explorer: Home shows the folder name with "não encontrado"; remove it. Check Criar / Abrir / Demonstração still work.

**Completion condition:** checks pass, user confirms. **Stop; Phase 4 needs explicit authorization.**

---

## Phase 4 — Overview, empty states, other screens, wizards

**Goal:** spec R8, R10, R12 and the §4.5 polish.

**Files:** `Overview.svelte`, new `StatTile.svelte`, new `EmptyState.svelte`, new `StepIndicator.svelte`, `Labs.svelte`, `Imaging.svelte`, `Measurements.svelte`, `Timeline.svelte`, `Recommendations.svelte`, `Inbox.svelte`, `Settings.svelte`, `About.svelte`, `Onboarding.svelte`, `FirstSteps.svelte`, `CreateWizard.svelte`, `AdoptWizard.svelte`, `SearchResults.svelte`, `DocumentView.svelte`, i18n catalogs.

Steps:

1. **StatTile + Overview tiles.** Four tiles per spec §4.4 (actions with urgent/overdue line → scroll to actions card; active problems with monitoring line → scroll to problems card; latest lab → `ontab("labs")`; inbox → `ontab("inbox")`); tiles are buttons. Accept: R8.
2. **Overview regroup.** Order: tiles → Ações | Problemas → new-labs banner (brand-50, icon) → Última análise (full width) → Eventos recentes (kind icons) | Validação. Badges via tokens; urgent/overdue with an icon. Accept: content identical to today, new order.
3. **EmptyState.** Icon, title, text, optional action; apply to Overview lists, Labs (explain `lab-results.csv`, action → Primeiros passos via `ontab`/callback), Imaging, Measurements, Timeline, Recommendations, Inbox, search with no results. New i18n keys as needed. Accept: R10 on an empty record.
4. **Labs polish.** Panel chips (sticky under the top bar), analyte card header with latest value and flag pill, restyled table and legend. Accept: anchors and search-hit scrolling still land correctly.
5. **Other screens.** Timeline with kind icons and a vertical line; Inbox drop area with icon and dashed brand border; Imaging, Measurements, Recommendations, Settings, About, Onboarding, FirstSteps, SearchResults, DocumentView use `.card`, tokens and section icons where they help; no logic changes.
6. **StepIndicator.** Numbered circles + connecting line, done = check icon, `aria-label` = existing `create.step` text; used in `CreateWizard` and `AdoptWizard` in place of the text line. Accept: R12; wizard navigation unchanged.

**Automated verification:** `npm run check`, `npm run build`; R1 grep again.

**User testing (validation gate):** demo: Overview tiles show counts and navigate; sections in the new order; "Resumo para consulta" opens and prints. New empty record: every tab shows a styled empty state with guidance. Create wizard: step indicator advances and back works; adopt flow on an adoptable folder if available. Labs: chips jump to panels; search an analyte and land on it.

**Completion condition:** checks pass, user confirms. **Stop; Phase 5 needs explicit authorization.**

---

## Phase 5 — Dark mode

**Goal:** spec R13, R14 (and R16 full regression).

**Files:** `app.css`, new `app/src/lib/theme.svelte.ts`, `charts.ts`, `Chart.svelte`, `ConsultSummary.svelte`, any component with remaining contrast issues.

Steps:

1. **Dark tokens.** `:root { color-scheme: light dark; }` and `@media (prefers-color-scheme: dark)` redefining every token (spec §4.1 dark values; status pairs with dark soft backgrounds). Check text/background pairs ≥ 4.5:1 (body, muted, links, badges, alerts) with a contrast checker; adjust values. Accept: R13 contrast.
2. **Theme state.** `theme.svelte.ts`: `$state` `dark` from `matchMedia("(prefers-color-scheme: dark)")` with a `change` listener (guard for missing `window`).
3. **Charts.** `Chart.svelte` effect reads `theme.dark` (like `locale.current`) and re-applies `option`; option builders call `chartTheme()` at build time, so `Labs`/`Measurements` must rebuild options when `theme.dark` changes (read `theme.dark` where `labOption(a)`/measurement options are derived). Accept: charts recolor live.
4. **Print.** In `ConsultSummary` print rules add `:global(:root) { color-scheme: light; }` and white background for `html, body`; verify the sidebar/top bar/alerts/footer are hidden in print (extend the print rules if the new layout elements show). Accept: R14.
5. **Sweep.** Inline SVG brand mark, scrollbars, Diff colors, search `mark`, drop zone, focus ring visible on dark.

**Automated verification:** `npm run check`, `npm run build`, R1 grep; Rust suite (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) to confirm nothing regressed.

**User testing (validation gate):** with the app open, switch Windows to dark (Settings → Personalization → Colors → Choose your mode) and back: UI and Exames/Medidas charts switch live. In dark, print preview the visit summary: black on white, no sidebar. Then the full R16 regression checklist:

- open existing record, create a record, adopt a folder, open/close demo;
- search + open each hit kind (document, lab, measurement);
- Imagem compare; document view back/close; open an attachment;
- drag a file into the Inbox; upgrade review (if an older record is available);
- backup from the alert or Settings; visit summary print and copy;
- switch language pt-BR ↔ en on Home and Settings (all new strings translated);
- Home: recent names, remove entry.

**Completion condition:** all checks pass and the user confirms the regression list. Then update this plan's execution state; committing/merging is a separate request.

## Test plan (summary)

| Check | When | Expected |
|-------|------|----------|
| `npm run check` | every phase | 0 errors, 0 warnings (i18n key parity) |
| `npm run build` | every phase | succeeds |
| Color-literal grep in `app/src/lib/components` and `charts.ts` | phases 1, 4, 5 | only print-rule literals and the `chartTheme()` fallback block |
| `cargo test --workspace` incl. `remove_recent` test | phases 3, 5 | pass |
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check` | phases 3, 5 | clean |
| Manual gates above | end of each phase | user confirms |

## Risks and safeguards

- **Shell refactor breaks navigation state** (Phase 2): keep all state and `go()` in `Shell.svelte`; new components are presentational with callbacks; run the Phase 2 gate list fully.
- **Sticky top bar hides anchor targets:** `scroll-margin-top` on anchored elements; tested via search hits and Labs chips.
- **ECharts colors stale after theme change:** options rebuilt on `theme.dark`; tested by switching the OS theme with charts visible.
- **Footer overlapping sidebar items at small heights:** explicit check in Phase 2 at 480×400.
- **`read_config` slow or failing on network/removed drives:** errors swallowed to empty names; `exists` check first; max 10 entries.
- **Lucide icon names differ across versions:** verify against the installed package in Phase 1 step 4.
