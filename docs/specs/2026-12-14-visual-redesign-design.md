# Visual Redesign — Clinical Theme and Sidebar Navigation — Design

- Date: 2026-12-14
- Status: approved by the user 2026-12-14
- Scope: frontend (`app/src/**`, `app/package.json`) plus one small app-shell backend change for the recent-records list (§4.8); no schema, method or record-data change
- Implementation plan: `docs/plans/2026-12-14-visual-redesign-plan.md` (written after this spec is approved)

## 1. Context and problem

The user finds the app "too simple and confusing" and wants a more polished medical look and easier navigation.

Confirmed current state (repository, `main` at `4b2a9b7`):

- **Styling** lives in one 57-line global sheet, `app/src/lib/app.css`: a grey-green accent `#2f6f5e`, warm grey background `#f7f7f5`, system font stack, flat white `.panel` boxes with a 1px border, plain buttons. There are no icons anywhere in the UI.
- **Brand mismatch:** the new app icon (`app/src-tauri/icons/app-icon.svg`) uses teal `#0E5F63`; the UI accent is a different green.
- **Hard-coded colors** outside the tokens: 17 occurrences in components (`Alerts`, `Diff`, `Inbox`, `Labs`, `Markdown`, `Overview`, `SearchResults`, `Shell`, `Timeline`, `ConsultSummary` print rules) and in `app/src/lib/charts.ts` (`FLAG_COLOR`, `NORMAL`, `BAND`, the reference line grey, and the measurement series palette).
- **Record screen** (`Shell.svelte`): a header row with the app name, the raw record path, the search box, a person `<select>`, "+ Pessoa", "Abrir pasta" and "Trocar registro"; then the alerts area; then **10 horizontal tabs** in one row that mix clinical views (Visão geral, Recomendações, Exames, Imagem, Medidas, Linha do tempo) with record/admin views (Inbox, Primeiros passos, Configurações, Sobre). Screens have no title or explanation of what they show.
- **Home** (`Home.svelte`): one panel with the name, tagline, three equal-looking buttons, a language select, and recent records shown as raw folder paths.
- **Recent records** are stored as a list of folder paths (`AppState.recent`, max 10, `app/src-tauri/src/appstate.rs`); `app_state` (`commands.rs`) returns `Recent { path, exists }` where `exists` checks `.health/config.toml`. Person names live in each record's `.health/config.toml` (`config.people`), readable with `hr_core::plan::read_config`. There is no way to remove an entry from the list.
- **Overview** (`Overview.svelte`): lists of actions and problems, the latest analysis, validation, and recent events in uniform boxes; nothing summarizes the person at a glance.
- **Window:** 1100×760 default, minimum 480×400 (`tauri.conf.json`).
- **Checks available:** `npm run check` (svelte-check), `npm run build`; no frontend unit or visual tests. The `pt-BR` catalog defines the `Key` type, so `en.ts` must carry the same keys.

## 2. Goals and non-goals

### Goals

1. A cohesive clinical visual identity based on the icon's teal, applied through design tokens so every screen inherits it.
2. A navigation model where the user always knows where they are and what each section is for: a grouped left sidebar with icons, and a title plus one-line description on each screen.
3. A home screen and an Overview that look like a health product and summarize the essentials at a glance.
4. Icons throughout (navigation, section headers, primary actions, empty states).
5. A dark theme that follows the operating system setting.
6. Recent records on the home screen identified by the people they contain, with a way to remove an entry from the list without touching the record.

### Non-goals

- Any change to features, record data, the record format, the method, or the alert rules. The only Rust change is the recent-records list (§4.8).
- New screens or removed screens; every current view stays reachable.
- ~~A manual light/dark toggle in Settings.~~ Added during Phase 5 at the user's request (2026-12-14): Settings → Aparência offers Seguir o sistema / Claro / Escuro, saved in the app state (`ui_theme`) like the UI language.
- Restructuring wizard logic (`CreateWizard`, `AdoptWizard`, `Upgrade`): they get the new styling and a step indicator, not new steps.
- Mobile layouts below the window minimum (480 px).
- Automated visual regression tests.

## 3. Requirements and acceptance criteria

| # | Requirement | Acceptance |
|---|-------------|------------|
| R1 | All colors, radii, shadows and spacing come from CSS custom properties in `app.css`; components and `charts.ts` use no literal colors (except print rules, which force black on white). | `grep` for hex/rgb literals in `app/src/lib/components` finds only `@media print` rules; `charts.ts` reads chart colors from one theme object. |
| R2 | The primary color is the icon teal `#0E5F63`; the palette in §4.1 is applied. | The accent of buttons, active navigation and links matches the icon. |
| R3 | The record screen has a left sidebar with grouped, icon-labeled items: **Saúde** (Visão geral, Recomendações, Exames, Imagem, Medidas, Linha do tempo), **Registro** (Inbox, Primeiros passos), and a footer (Configurações, Sobre). | All 10 current views are reachable from the sidebar; the active item is highlighted; Inbox shows its count as a badge and Primeiros passos a dot when prompts are pending. |
| R4 | The person is shown at the top of the sidebar (initials avatar + name); with 2+ people it opens a person menu; "+ Pessoa" lives in that menu (hidden when read-only). | Switching person from the menu reloads data exactly as today; read-only records show no add option. |
| R5 | A top bar holds the search box (with a search icon), the record name (folder name, full path in a tooltip), "Abrir pasta" and "Trocar registro" as icon buttons with tooltips and accessible labels. | Search behaves as before (2+ chars, 300 ms, Escape clears); each icon button has `aria-label` and `title`. |
| R6 | Below 900 px window width the sidebar collapses to icons only (labels in tooltips); at the 480 px minimum the layout does not overflow horizontally. | Resizing the window to 480 px shows no horizontal scrollbar on the Overview. |
| R7 | Every record view starts with a page header: icon, title, one-line description of what the screen shows (new strings in pt-BR and en). | Each of the 10 views shows its header; descriptions exist in both catalogs (`npm run check` passes). |
| R8 | The Overview starts with a row of summary tiles: open actions (urgent/overdue highlighted), active problems, date of the latest lab, files in the inbox. Each tile navigates to its view. Below them the current sections keep their content, regrouped as in §4.4. | Tiles show the counts derived from the loaded `PersonData`; clicking "Exames" tile opens Exames. |
| R9 | Home shows a hero (icon, name, tagline), three action cards with icon, title and short description (Criar, Abrir, Demonstração; Criar visually primary), and recent records as cards with folder name, muted path and a "não encontrado" state. | Each card triggers the same handler as today; a missing recent record is disabled and labeled. |
| R10 | Empty states show an icon, a short explanation and, where one exists, the next action (for example Exames empty → explain `lab-results.csv` and link to Primeiros passos). | Opening an empty record shows the styled empty states in Exames, Imagem, Medidas, Linha do tempo, Overview lists. |
| R11 | Alerts use a left color bar and an icon per level (info, warn, urgent). | Demo, read-only, urgent and backup alerts render with their icon and color. |
| R12 | Wizards (`CreateWizard`, `AdoptWizard`) show a visual step indicator instead of only "Passo n de N" text. | The indicator marks done, current and upcoming steps; navigation logic unchanged. |
| R13 | A dark theme applies automatically when the OS prefers dark (`prefers-color-scheme: dark`), including charts; it switches live when the OS setting changes. Settings can override it with Claro or Escuro (saved; "Seguir o sistema" restores the OS behavior). | Toggling the OS theme while the app is open restyles the UI and redraws charts; contrast of body text ≥ 4.5:1 in both themes. |
| R14 | Printing the visit summary still produces black text on white in both themes. | Print preview of the summary in dark mode is black on white. |
| R15 | Keyboard focus is visible on every interactive element (`:focus-visible` ring); sidebar items are buttons reachable by Tab. | Tabbing through the sidebar shows a focus ring on each item. |
| R17 | Each recent record on Home shows the names of its people (from the record's config) as the main label, with the folder path below in muted text. If the config cannot be read, the folder name is the label. | A record with Ana and João shows "Ana, João" above its path; a missing folder shows its folder name and "não encontrado". |
| R18 | Each recent record has a remove button (icon `X`, tooltip/`aria-label` "Remover da lista — os arquivos não são apagados"). Removing takes it off the list immediately and persists across restarts; the record folder and its people are untouched. Missing records can be removed too. | After removing and restarting the app, the entry is gone; the folder still exists and reopens normally (and is added back to the list when opened). |
| R16 | No behavior regression: existing flows (open/create/adopt, demo, search, compare, drag-and-drop to inbox, upgrade, backup, visit summary, language switch) work as before. | Manual checklist in the plan passes; `npm run check` and `npm run build` pass. |

## 4. Chosen approach

### 4.1 Design tokens (`app.css`)

Replace the current `:root` block with semantic tokens. Light values:

| Token | Value | Use |
|-------|-------|-----|
| `--brand-700` | `#0B4B4E` | hover/pressed primary |
| `--brand-600` | `#0E5F63` | primary (icon teal) |
| `--brand-500` | `#14787D` | links, active nav text |
| `--brand-100` | `#DDF0EF` | active nav background, soft accents |
| `--brand-50` | `#EEF7F6` | info alert, highlighted sections |
| `--bg` | `#F4F7F8` | app background (cool grey) |
| `--surface` | `#FFFFFF` | cards (replaces `--panel`; keep `--panel` as an alias during migration) |
| `--surface-2` | `#F8FAFB` | table headers, inset areas, sidebar |
| `--text` | `#14212B` | body text |
| `--muted` | `#5B6B75` | secondary text |
| `--line` | `#E1E8EC` | borders |
| `--danger` / `--danger-soft` | `#B42318` / `#FDECEA` | urgent, high flag, errors |
| `--warn` / `--warn-soft` | `#9A5B00` / `#FFF4DB` | overdue, warnings |
| `--ok` / `--ok-soft` | `#1F7A4D` / `#E6F4EC` | valid, success |
| `--info` / `--info-soft` | `#1F5FA8` / `#E7F0FA` | low flag, clinician origin |
| `--ai` / `--ai-soft` | `#6B3FA0` / `#F1EAF8` | AI origin, analyses |
| `--radius-sm/md/lg` | `6px / 10px / 14px` | controls / cards / hero |
| `--shadow-sm` | `0 1px 2px rgb(16 24 40 / 0.06)` | cards |
| `--shadow-md` | `0 4px 12px rgb(16 24 40 / 0.08)` | hover cards, menus |
| `--focus` | `0 0 0 3px rgb(20 120 125 / 0.35)` | focus ring |

Dark values (in `@media (prefers-color-scheme: dark)`) redefine the same tokens: `--bg #0F171C`, `--surface #16222A`, `--surface-2 #1B2A33`, `--text #E6EEF2`, `--muted #9AAAB4`, `--line #2A3A44`, brand lightened for contrast (`--brand-600 #3FB3B0`, `--brand-500 #5CC6C2`, `--brand-100 #173C3F`, `--brand-50 #132D30`), and the status pairs with dark soft backgrounds and lighter foregrounds. Exact dark hex values are routine implementer choices provided R13's contrast criterion holds.

Typography: bundle **Inter Variable** via `@fontsource-variable/inter` (offline; same look on Windows and Linux), falling back to the current system stack. Base size stays 15 px; headings get a defined scale (page title 1.5rem/600, section 1.1rem/600, label 0.8rem uppercase muted for sidebar groups). Tabular numerals (`font-variant-numeric: tabular-nums`) in tables and tiles.

Global component styles in `app.css`: buttons (primary filled teal, secondary outlined, ghost, danger, icon-only square), inputs/selects (taller, focus ring), `.card` (new name for the surface box; `.panel` kept as an alias so untouched components inherit the look), badges as soft pills per status token, tables (header on `--surface-2`, row hover), `:focus-visible` ring, and a subtle scrollbar.

### 4.2 Icons

Add `@lucide/svelte` and import icons per component (tree-shaken). A small map in `app/src/lib/icons.ts` assigns one icon per navigation key and alert level so the sidebar, page headers and tiles stay consistent:

overview `LayoutDashboard`, recommendations `HeartPulse`, labs `FlaskConical`, imaging `ScanLine`, measurements `Activity`, timeline `History`, inbox `Inbox`, start `ListChecks`, settings `Settings`, about `Info`; alerts info `Info`, warn `TriangleAlert`, urgent `Siren`; search `Search`, open folder `FolderOpen`, switch record `ArrowLeftRight`, add person `UserPlus`, create `FilePlus2`, open `FolderSearch`, demo `PlayCircle`. The brand mark is the app icon SVG inline, not a Lucide icon.

Icon names are confirmed against the installed package version during implementation; a missing name is replaced by the nearest equivalent (routine choice).

### 4.3 Record layout (`Shell.svelte` → new `Sidebar.svelte`, `TopBar.svelte`, `PageHeader.svelte`)

```
┌────────────┬───────────────────────────────────────────────┐
│ [logo] Ana │ [🔍 Buscar no registro…]   meu-registro  ⧉  ⇄ │  ← TopBar
│ mnesis     ├───────────────────────────────────────────────┤
│            │ Alerts (full width of content column)        │
│ (AL) Ana ▾ ├───────────────────────────────────────────────┤
│ SAÚDE      │ ▣ Visão geral                                 │  ← PageHeader
│ ▣ Visão g. │   Resumo de ações, problemas e últimos dados.  │
│ ♥ Recom.   │ [tiles…]                                      │
│ ⚗ Exames   │ [content…]                                    │
│ ◫ Imagem   │                                               │
│ ∿ Medidas  │                                               │
│ ⟲ Linha t. │                                               │
│ REGISTRO   │                                               │
│ ⇩ Inbox  2 │                                               │
│ ☑ Primei.• │                                               │
│ ────────── │                                               │
│ ⚙ Config.  │                                               │
│ ⓘ Sobre    │                                               │
└────────────┴───────────────────────────────────────────────┘
```

- **Grid:** `grid-template-columns: 232px 1fr` (collapsed: `64px 1fr` below 900 px). Sidebar is sticky, full height, `--surface-2` background, scrolls independently.
- **Sidebar** receives `tab`, `tabs` (key, label, icon, group, badge), people, selected person, read-only flag; emits `go(key)`, `selectPerson(id)`, `addPerson()`. It owns only presentation state (person menu open). All navigation state and side effects stay in `Shell.svelte` (`go()`, `adding`, `docs`, `compare`, `summary`, search state) — no logic moves.
- **Person block:** initials avatar (from the name; first letters of first and last word) on a `--brand-100` circle. With one person it is static; with 2+ it is a button opening a menu listing people; the menu ends with "+ Pessoa" unless read-only. With one person and not read-only, "+ Pessoa" shows as a small ghost button under the name.
- **TopBar:** search input with icon (same bindings and handlers as today), record display name = last path segment of `info.root` (tooltip = full path), and icon buttons "Abrir pasta" and "Trocar registro". The upgrade "Atualização" stays an alert, not a top-bar item.
- **PageHeader:** `{icon, title, description}` from a `pages` map keyed by tab; shown above the content of each tab view. Document view, search results, add-person, compare and visit summary keep their own headings (they already have back buttons) and get the card styling only.
- **Width:** content column max width 1180 px for wide views (labs, measurements, overview, compare) and 900 px for the rest, centered, matching today's `wide` rule.
- **Drop zone** overlay restyled with tokens.

### 4.4 Overview

1. **Summary tiles** (new `StatTile.svelte`): icon, big number or date, label, optional status line. Derived in the component from `data`:
   - Ações em aberto: `data.actions.length`; status line "n urgente(s)" in danger or "n atrasada(s)" in warn when present → scrolls to the actions card on the Overview.
   - Problemas ativos: `data.problems.filter(p => p.status === "active").length` (status line: monitoring count) → scrolls to problems card.
   - Último exame: newest `timeline` item of kind `lab` (date + title), or "—" → `ontab("labs")`.
   - Inbox: `data.inbox_count` → `ontab("inbox")`.
2. Two-column grid: **Ações** and **Problemas** cards (same content; badges restyled; urgent/overdue with an icon).
3. The "new labs, copy analysis prompt" call-out becomes a highlighted brand-50 banner with an icon.
4. **Última análise** card with the AI banner, full width; previous analyses as a compact list.
5. Two-column grid: **Eventos recentes** (timeline-style list with kind icons) and **Validação do registro** (moved last: it is technical, not clinical).
6. "Resumo para consulta" becomes a primary button in the page header's action slot (`PageHeader` accepts an optional actions snippet).

### 4.5 Other screens

- **Home:** hero card with the app icon (inline SVG from `app-icon.svg`), name, tagline; three action cards in a responsive grid (Criar = primary style with teal background; Abrir; Demonstração with the demo text as its description); recent records as a list of cards (person icon or initials avatar, people names bold — "Ana, João", more than three shown as "Ana, João +2" with the full list in the tooltip — muted full path below, disabled + "não encontrado" badge when missing, remove `X` button on the right per R18); the language select moves to the hero's top-right corner. Notices screen and wizards use the same centered card width.
- **Labs:** sticky panel chips (pills) instead of plain links, analyte cards with header row (name, unit, latest value with flag pill), table restyled; legend with token colors.
- **Imaging, Timeline, Recommendations, Measurements, Inbox, Settings, About, Onboarding/FirstSteps:** inherit tokens and card styles; badges and inline colors move to tokens; Timeline items get a kind icon and a vertical line; Inbox drop area gets an icon and dashed brand border.
- **Wizards:** `StepIndicator.svelte` (numbered circles joined by a line; done = check icon) replaces the "Passo n de N" text in `CreateWizard` and `AdoptWizard`; the existing text key stays for screen readers (`aria-label`).

### 4.6 Charts and dark mode

- `charts.ts` gets a `chartTheme()` function that reads the resolved CSS custom properties (`getComputedStyle(document.documentElement)`) for: normal series, flag colors (H = danger, L = info, A = warn), reference band (brand at 12–18 % alpha), reference line (muted), axis/label text, grid lines, tooltip background, and the measurement series palette (brand, ai, warn). Option builders use it instead of constants. `FLAG_COLOR` keeps its export shape for `Labs.svelte`.
- New `app/src/lib/theme.svelte.ts` exposes a reactive `theme.dark` from `matchMedia("(prefers-color-scheme: dark)")` with a change listener. `Chart.svelte` re-applies its option when `theme.dark` changes (same pattern as the existing locale redraw).
- Print: `ConsultSummary`'s `@media print` rules keep forcing black on white; add `color-scheme: light` and `background: #fff` on `:root` in print so dark tokens never print.
- `:root { color-scheme: light dark; }` so native controls (scrollbars, date inputs, selects) follow the theme.

### 4.7 Copy

New i18n keys (pt-BR and en) for: sidebar group labels, page descriptions (10), tile labels and status lines, empty-state texts, top-bar tooltips, person menu, the recent-record remove label and the "+n" overflow of people names. Existing keys are reused where the text fits; `tab.inbox` and `tab.start_pending` lose their embedded count/dot (the sidebar renders badges), so they are replaced by plain labels and the old keys removed from both catalogs.

### 4.8 Recent records: names and removal (backend)

- `Recent` (`commands.rs`) gains `people: Vec<String>` — the people's display names from `config.people` (a `BTreeMap`, so ordered by person id). Filled by `hr_core::plan::read_config(path)` only when `exists` is true; any read error yields an empty list (logged at `debug`), never an error for `app_state`. The TypeScript `Recent` interface in `api.ts` gains `people: string[]`.
- Cost: at most 10 small TOML reads on each `app_state` call (home screen); acceptable.
- New `AppState::remove_recent(&mut self, path: &str)` (retains entries not equal to `path`) with a unit test next to `round_trip_and_recent`.
- New Tauri command `forget_recent(app, path: String) -> Result<(), AppError>`: loads `AppState`, removes the entry, saves. It never touches the filesystem outside the app config dir. Registered in `lib.rs`; exposed as `api.forgetRecent(path)`.
- Home calls `api.forgetRecent(r.path)` then reloads the app state (the page's existing `home()` path or a local list update); on error it shows the error text in the existing error area.
- No confirmation dialog: the action only edits the list and is undone by opening the record again.

## 5. Alternatives considered

- **Keep top tabs, trimmed to six clinical views** with admin items in a header menu: more horizontal space, but hides Inbox/Primeiros passos, which new users need. Rejected by the user in favor of the sidebar.
- **Blue "hospital" palette:** recognizable but clashes with the teal icon. Rejected.
- **Hand-copied inline SVG icons:** no dependency, but costly to extend. Rejected in favor of Lucide (user choice).
- **A UI component library** (Skeleton, shadcn-svelte, Flowbite): brings a design system but adds Tailwind or heavy dependencies and would restyle the whole app through foreign conventions. Rejected: tokens plus a few local components cover the need.
- **Manual theme toggle:** deferred; following the OS is enough for now and needs no stored setting.

## 6. Failure and edge cases

- **Long names / many people:** names truncate with ellipsis in the sidebar and tooltip shows the full name; the person menu scrolls past ~8 people.
- **Collapsed sidebar:** badges render as a dot on the icon; the person block shows only the avatar (menu still works).
- **Read-only and demo records:** no "+ Pessoa"; drop zone never shows (unchanged logic).
- **No people in the record:** sidebar person block shows the existing "Nenhuma pessoa em people/" text in short form; Saúde items still navigate and show their empty states, as today.
- **Load error / loading:** shown inside the content column under the page header with the existing texts.
- **Dark mode + ECharts:** charts created before a theme change are redrawn; if `getComputedStyle` returns empty (tests/SSR), `chartTheme()` falls back to the light literal values defined in one place.
- **Font missing:** Inter is bundled; if loading fails, the system stack applies.
- **Fragment links** in Labs (`#panel-…`) and `scrollTo` with the sticky layout: `scroll-margin-top` accounts for the top bar height.

## 7. Cross-cutting concerns

- **Dependencies:** adds `@lucide/svelte` and `@fontsource-variable/inter` (both MIT/ISC/OFL, offline). Bundle grows by the used icons and one font file (~300 KB woff2); acceptable for a desktop app.
- **Accessibility:** visible focus, `aria-label` on icon-only buttons, `aria-current="page"` on the active sidebar item, contrast ≥ 4.5:1 for text in both themes, icons `aria-hidden` when next to text.
- **i18n:** every new string in both catalogs; `npm run check` enforces key parity through the `Key` type.
- **Compatibility:** Tauri WebView2 (Windows) and WebKitGTK (Linux) both support CSS custom properties, `color-scheme`, `prefers-color-scheme`, grid and `:focus-visible`.
- **Contracts:** `app_state`'s `Recent` gains a field (additive; the frontend is shipped with the backend, so no compatibility issue); one new command `forget_recent`. No stored-format change: `AppState.recent` stays `Vec<String>`.
- **Security/privacy:** `forget_recent` only rewrites the app's own state file; `read_config` reads files under paths the user already opened.
- **Release:** no version bump or release in this work.

## 8. Validation strategy

- Automated: `npm run check` and `npm run build` after each phase; CI runs the same plus Rust checks (unchanged).
- R1: grep for color literals in components and `charts.ts`.
- R3–R6, R15: manual run with `npm run tauri dev` on the demo record: click every sidebar item, switch person (demo has one person — validate multi-person with a real record or by adding a person), resize to 480 px, Tab through the sidebar.
- R7–R12: visual check of each screen in the demo record and in a freshly created empty record (empty states).
- R13–R14: switch Windows theme (Settings → Personalization → Colors) with the app open; open Exames and Medidas charts; print preview of the visit summary in dark mode.
- R17–R18: Rust unit test for `remove_recent`; `cargo test -p tjm-health-app` and `cargo clippy`; manual: open two records, check names on Home, remove one, restart, confirm it is gone and the folder intact; rename a folder away to see the "não encontrado" state and remove it.
- R16: manual regression checklist in the plan (open/create/adopt, demo, search + hit navigation, imaging compare, drag a file to the inbox, upgrade review, backup from alert, visit summary print/copy, language switch).

## 9. Decisions and assumptions

- Decided with the user: recent records show people names with the path below and can be removed from the list without deleting anything; sidebar navigation; teal clinical palette from the icon; Lucide icons as a dependency; dark mode following the OS, included in this work.
- Decided in this spec (veto at approval): Inter Variable bundled as the UI font; Validation card moves to the end of the Overview; the record name shown is the folder name.
- Assumption: no frontend logic, API call, or stored setting changes; the work is presentation plus derived counts in the Overview.
- Assumption: the work happens on a branch off `main`; committing is not part of this design.
