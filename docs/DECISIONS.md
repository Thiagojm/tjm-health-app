# Decisions

Durable contracts. Each cites where it was approved; details and rationale live in the cited spec.

## D1 — The app has no AI and does not write clinical content

Status: accepted (user, 2026-12-12; base design §10 items 7, 13, 16; reaffirmed in every roadmap spec).

- All interpretation, research and writing happen in the user's agent after the user makes a short request (typed, or copied from the app) and approves what it saves. Features that need "intelligence" (urgency, recommendations, questions) must fit that copy-and-paste flow; the app only reacts to what is already in the files.
- The app never launches an agent, calls an LLM API or stores API keys.

## D2 — Write and security boundary

Status: accepted (base design §4.8, 2026-12-12; backup added by phase 1 spec §4.3, approved 2026-12-13).

- App writes only: install, adopt (after preview), upgrade (after preview), add person, settings changes through the upgrade preview, copy into `inbox/` (no move or alteration of sources; collisions get ` (2)`), a backup `.zip` of the whole folder to a destination outside the root chosen in a backend-opened native dialog, and git init/commits limited to those paths.
- Never writes `people/**` beyond a new person's skeleton and schema-migration files.
- All file access goes through Rust commands that canonicalize paths and reject anything outside the opened root (including `..` and escaping symlinks). No frontend fs plugin, strict CSP, no remote scripts. Changing this boundary needs renewed approval.

## D3 — Privacy and network

Status: accepted (base design R16 and §10 item 10, 2026-12-12).

- The only network use is the Tauri updater: at startup, at most once per 24 h, `latest.json` from GitHub Releases. On by default, can be turned off; off means zero connections. No telemetry, crash reports, or health data ever sent.
- Public repo with no personal data; fixtures and demo are fictitious.

## D4 — Data format, validator and upgrades

Status: accepted (base design §10 items 3, 5, 6, 2026-12-12; schema v2 in phase 3 spec, approved 2026-12-13; schema v3 in the overview and questions spec, approved 2026-12-16; schema v4 in the health summary spec, approved 2026-12-16).

- Markdown + CSV, no database. `hr-core` is the single parser for the dashboard and the `hr-validate` CLI, which is copied into `.health/bin/` and called by relative path (exit codes 0/1/2).
- Managed method files are versioned in `.health/method.toml` with hashes; upgrades are three-way merges with preview, backups and per-file choices; reference CSVs merge by id. A folder with a newer `schema_version` opens read-only.
- Schema v2 (recommendations) was a version-only migration. Analyses carry `kind` `prevention` / `specific`; actions note format `Motivo: … Fonte: …`; recommendations go stale on newer labs/imaging or after 12 months.
- Schema v3 (health questions) creates `questions/.gitkeep` per person on upgrade. A question is an event note (`type: question`, `generated_by`); an action with `origin=ai` may cite `questions/…` as its `source` only at v3 or later. Follow-ups reach `actions.csv` / `problems.csv` only after the user approves them in the conversation.
- Schema v4 (health summary) is a version-only migration. `people/<id>/health-summary.md` is optional, written whole by the agent from `templates/health-summary.md` (`type: health-summary`, `title`, `date` not in the future, UTC with one day of slack); new emergency rows in `01-personal-data.md` are written only after the user approves them. The app shows the file read-only and flags it as out of date when a timeline item or measurement row is newer than its `date`.

## D5 — Agent rules, skills and requests

Status: accepted (base design R3; phase 1–3 specs, approved 2026-12-13; evidence rules committed in `6db3a0c`, release 0.4.0; skills and short requests in the simpler navigation spec, approved 2026-12-25).

- The generated `AGENTS.md` (English) holds the always-loaded rules and the task index; `CLAUDE.md` contains only `@AGENTS.md`. The procedure of each task lives once in `.agents/skills/<name>/SKILL.md`. The index gives the path of every skill, so any agent that reads `AGENTS.md` finds them; there are no copies for a specific agent.
- Skills are written in English, from one source, for every record; the agent talks and writes in the record language. The app shows short requests in the record language, and the user may use their own words. No instruction the agent needs may exist only in a request.
- Urgent findings apply to all profiles: warn in conversation and record an urgent action. Evidence: established guidelines first, then systematic reviews, with grade, date, disagreements and a citation (DOI or link) next to each item. Only the profile (age, sex, conditions) goes into web searches.
- The method version is the `hr-core` crate version and equals the app version, so every release offers existing records the upgrade preview.

## D6 — Languages

Status: accepted (phase 1 and 4 specs, approved 2026-12-13).

- UI language and record language are separate. UI strings in a typed flat dictionary per language (no i18n library), same keys in `pt-BR.ts` and `en.ts`. English dates are ISO `YYYY-MM-DD`.
- English analyte names come from the UI-only `method/reference/labels-en.csv`, with no schema change. Changing a record's language goes through the upgrade preview.

## D7 — Platform, packaging and releases

Status: accepted (base design §10 items 8–11, 15, 17–19, 2026-12-12; product name 2026-12-14).

- Tauri + Svelte 5 + TypeScript + ECharts. Windows NSIS per-user installer, Linux AppImage (auto-updates) and `.deb`; no code signing; updater signatures with a key the maintainer keeps offline. No WSL: Linux builds run in GitHub Actions.
- Product name **Anamnesis**; identifiers keep `tjm-health-app`. Commits use the GitHub noreply e-mail.
- Each release needs the user's explicit request.

## D8 — Visual design

Status: accepted (visual redesign spec, approved 2026-12-14; navigation and Início in the simpler navigation spec, approved 2026-12-25).

- Seven navigation entries: Início, Exames, Dúvidas, Recomendações, Inbox, Primeiros passos, Configurações. New content goes into one of them instead of a new tab. Início answers "what do I do now?": one next-step card, at most 3 open actions and the 3 newest records; everything else lives on the other screens.
- Sidebar navigation; teal clinical palette from the icon via design tokens (no color literals in components outside print rules); Lucide icons; Inter Variable bundled; dark mode following the OS with a theme option in Settings.
