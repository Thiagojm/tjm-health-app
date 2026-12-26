# Project context

## Product

**Anamnesis** (repository, cargo package and app identifier keep `tjm-health-app` / `io.github.thiagojm.tjmhealth`) is a desktop app for an individual, AI-assisted personal health record. Public on GitHub (`Thiagojm/tjm-health-app`), MIT, Windows 11 and Linux (Ubuntu, Omarchy).

1. **Scaffold or adopt.** A wizard creates a record folder: per-person skeleton, reference tables, a generated `AGENTS.md` for the user's agent (with `CLAUDE.md` importing it), one procedure per task in `.agents/skills/`, the validator binary in `.health/bin/`, optional git. It can also adopt a prototype-format folder after a preview.
2. **Agent does the work.** The user opens the folder in their own agent (Claude Desktop Code tab is the primary guide; Codex etc. also work) and makes short requests in plain words, which the app also shows and copies ("importe meus exames"). `AGENTS.md` sends the agent to the matching skill file: interview, import inbox, analysis, recommendations, visits, measurements, fix validation…
3. **Read-only dashboard.** The app watches the folder and shows it live in seven screens: Início (the next step, open actions, what is new, and the full history), Exames (labs, imaging with report comparison, measurements, and the agent's analyses), Dúvidas (health questions), Recomendações (recommendations, open actions, problems), Inbox, Primeiros passos, and Configurações (with the update check and About). It also has the health summary (the agent's saved `health-summary.md` plus the app's automatic summary, print / copy), search, alerts, validation.

The user is the owner of the record (lay or health professional profile). The maintainer is a physician; talk with the maintainer in pt-BR.

## Repository layout

- `crates/hr-core/` — data model, loader, validator (`hr-validate` CLI), method generation and upgrade planning. Method assets from `method/` are embedded in the binary.
- `app/src-tauri/` — Tauri backend: commands, path confinement (`confine.rs`), dashboard assembly, file watching, backup, search, demo, updater.
- `app/src/` — SvelteKit (static adapter) + Svelte 5 + TypeScript frontend; ECharts charts, Lucide icons, Inter font, i18n catalogs, components in `app/src/lib/components/`.
- `method/` — what gets installed into a record: `rules/` (blocks of the generated `AGENTS.md`), `skills/` (one procedure per task, installed in `.agents/skills/<name>/SKILL.md`), `locales/{pt-BR,en}/` (templates, `format.md`, `README.md`, `prompts.toml`), `reference/` (`analytes.csv`, `metrics.csv`, `labels-en.csv`), `demo/{pt-BR,en}/` (fictitious demo person), `root/`.
- `prototype/` — frozen snapshot of the original generic method. `docs/specs/`, `docs/plans/` — designs and execution plans.
- `.github/workflows/` — `ci.yml` (check, fmt, clippy, tests), `build.yml` (installers as artifacts), `release.yml` (manual, signed draft release).

## Record folder (installed)

`people/<id>/` per person: `00-clinical-summary.md` … `07-measurements.md`, `timeline.md`, `measurements.csv`, `problems.csv`, `actions.csv`, `exams/{labs,imaging,other}/`, `visits/`, `analyses/`, `questions/` (health questions answered by the agent, one file per subject), `health-summary.md` (optional summary written by the agent for a new doctor or an emergency, emergency part first), `attachments/` (originals). Plus `AGENTS.md`, `CLAUDE.md`, `.agents/skills/` (nine task procedures), `inbox/` (drop zone), `reference/`, and `.health/` (`method.toml` with schema/method versions and a hash manifest of managed files, `config.toml`, `bin/`, `docs/format.md`, `backups/`). Current schema: **v4** (v2 added recommendations: `kind` `prevention` / `specific` analyses and urgent actions; v3 added `questions/`, listed in the "Dúvidas" tab, the timeline and search; v4 added `health-summary.md`, shown in the "Resumo de saúde" view, and emergency rows in `01-personal-data.md`).

## Vocabulary

- **Method** — the managed files the app installs (rules, skills, templates, reference tables); versioned and upgraded with a per-file preview.
- **Profile** — `lay` (default) or `health-professional`; changes the tone blocks of `AGENTS.md`.
- **Record language** (content of the folder, chosen at creation) vs **UI language** (app preference, switchable anytime); both pt-BR or en.
- **Skill** — the procedure of one task, `.agents/skills/<name>/SKILL.md`, in English, listed in the task index of `AGENTS.md`.
- **Request** — a short sentence that starts a task; the 11 the app shows live in `prompts.toml` (`skill`, `text`, `hint`), in the record language.
- **Actions** (`actions.csv`: category, priority, due, status, origin) and **problems** (`problems.csv`); **urgent** actions show in the alerts area.
- **Health summary** — `health-summary.md`, written whole by the agent through the `health-summary` skill (emergency part first, then the visit part); the app shows it next to its own automatic summary and flags it as out of date when dated record items are newer.
- **Demo record** — read-only fictitious person ("Ana Demonstração") for first-time users.

## Current state (2026-12-26)

v1, roadmap phases 1–4, the visual redesign, and the Overview layout with health questions ("Dúvidas", schema v3), and the health summary (schema v4) are on `main` and released up to **v0.6.0**; the simpler navigation and agent skills are on `main` for **v0.7.0**; `hr-core` follows the app version. Base v1 acceptance still lacks the Linux AppImage update test and a traffic capture (see `docs/TODO.md`).
