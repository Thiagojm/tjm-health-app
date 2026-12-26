# Project context

## What it is

Anamnesis: a Windows and Linux desktop app (Tauri, Svelte 5) that creates a personal health-record folder and shows it read-only. The user's own AI agent writes the record. Public repository, MIT. The maintainer is a physician.

## Map

- `crates/hr-core/` — the single parser, the validator (`hr-validate`, also copied into each record), method generation and upgrades.
- `app/src-tauri/` — backend commands; path confinement in `confine.rs`. `app/src/` — frontend.
- `method/` — what gets installed into a record: rules, skills, per-language templates and requests, reference tables, demo.
- `prototype/` — frozen snapshot of the original method. `docs/specs/`, `docs/plans/` — designs, and plans with their execution state.
- **Method** — the managed files the app installs. **Skill** — the procedure of one task. **Request** — the short sentence that starts it.
- **Profile** — `lay` (default) or `health-professional`; changes the tone of the generated `AGENTS.md`.
- **Actions** (`actions.csv`) and **problems** (`problems.csv`); urgent actions show as alerts.

## Decisions and constraints

The specs cite these groups as D1–D8. Base design: [desktop app](specs/2026-12-12-desktop-app-design.md).

**D1 — No AI in the app**
- The app launches no agent, calls no LLM and stores no API key. The user's agent does all interpretation, research and clinical writing; the app only reacts to the files.

**D2 — Write and security boundary.** Changing it needs renewed approval.
- In a record the app writes only: install, adopt, upgrade and settings changes (after a preview), add person, copies into `inbox/` (sources untouched), and git limited to those paths. A backup `.zip` goes outside the root, to a place chosen in a native dialog.
- It never writes `people/**` beyond a new person's skeleton and schema-migration files.
- File access only through Rust commands that reject anything outside the opened root, symlinks included. No frontend fs plugin, strict CSP, no remote scripts.

**D3 — Privacy and network**
- The only network use is the updater: a check at startup, at most once per 24 h, that can be turned off (then zero connections). No telemetry, crash reports or health data sent.

**D4 — Data format and upgrades**
- Markdown and CSV, no database. Schema v4; a folder with a newer schema opens read-only, so a format change locks out older apps.
- Upgrades are three-way merges with preview, backup and per-file choice; reference CSVs merge by id.
- An `origin=ai` action may cite `questions/…` as its source only from v3 on. Follow-ups of a question and new emergency rows in `01-personal-data.md` are written only after the user approves them.
- Recommendations go stale on newer labs or imaging, or after 12 months; the health summary, when a newer dated item exists.

**D5 — Agent rules, skills and requests**
- The generated `AGENTS.md` holds the rules and the task index. Each procedure lives once, in English, in `.agents/skills/`; no copies for a specific agent. Nothing the agent needs may exist only in a request.
- Urgent findings: in every profile the agent warns in the conversation and records an urgent action.
- Evidence: guidelines first, then systematic reviews, with grade, date, disagreements and a citation per item. Only age, sex and conditions go into web searches.
- The method version equals the app version, so every release offers existing records the upgrade preview.

**D6 — Languages**
- UI language and record language are separate. No i18n library. English dates are ISO. English analyte names come from the UI-only `method/reference/labels-en.csv`.

**D7 — Platform and releases**
- Windows NSIS per user, Linux AppImage and `.deb`. No code signing; the updater key stays offline with the maintainer. No WSL: Linux builds run in GitHub Actions.
- The product is Anamnesis; identifiers keep `tjm-health-app`. Commits use the GitHub noreply e-mail.

**D8 — Design**
- Seven navigation entries; new content goes into one of them, not into a new tab. Início answers "what do I do now?": one next step, at most 3 open actions, the 3 newest records.
- Colors only from design tokens (except print rules); Lucide icons; bundled Inter; dark mode.
- Labs (Exames) is a compact list, one row per analyte, with chart and table on demand; "Só alterados" follows the latest result's flag and no trend is shown as good or bad ([spec](specs/2026-12-21-labs-tab-design.md)).

## Where we are

v0.7.0 is published ([plan](plans/2026-12-25-simpler-navigation-and-agent-skills-plan.md)). The compact Labs list is implemented on branch `feat/labs-list`, approved by the user on 2026-12-26, not merged or released ([plan](plans/2026-12-21-labs-tab-plan.md)).

## Next

1. User tests not recorded yet: upgrading a copy of a 0.6.0 record with the installed 0.7.0; AppImage update on Linux; traffic capture during an update check, showing only GitHub hosts; [roadmap phase 1](plans/2026-12-13-roadmap-phase1-plan.md) validation.
2. Before any wider distribution: legal review of the notices (base design §4.9).
3. Ideas, not approved: restore a record from a backup `.zip` into a new folder; `modality` and `region` fields on imaging reports for reliable filters (needs a validator rule and an import change).
