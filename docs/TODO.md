# TODO

## Done (orientation)

- v1 desktop app (scaffold, adopt, validator, dashboard, upgrade, packaging, signed auto-update) — [plan](plans/2026-12-12-desktop-app-plan.md).
- Roadmap phases 1–4 (i18n, prompt catalog, alerts, backup, create flow, onboarding, imaging, demo, recommendations, visit summary, search, English) — plans `plans/2026-12-1[34]-roadmap-phase*-plan.md`.
- Visual redesign — [plan](plans/2026-12-14-visual-redesign-plan.md). All on `main`, released as v0.4.0.
- Overview layout and health questions ("Dúvidas", schema v3) — [plan](plans/2026-12-16-overview-and-questions-plan.md). Validated and released as v0.5.0.

## Active

- Health summary to carry ([plan](plans/2026-12-16-health-summary-plan.md), execution state there): Phases A and B implemented on branch `feat/health-summary` (worktree `D:/Projetos/tjm-health-app--feat-health-summary`); user validation of both phases pending, then merge.

## Next

- Roadmap phase 1 leftovers ([plan](plans/2026-12-13-roadmap-phase1-plan.md) "Next action"): the user decides on the method version bump and runs test 7; explicit user validation of phase 1 was never recorded.
- Finish v1 acceptance (user): AppImage update test on Linux (install an older release, update to a newer one) and a traffic capture during an update check showing only GitHub hosts.

## Backlog / deferred

- Legal review of the notices (base design §4.9) before any wider public distribution.
- Idea, not approved (from the retired `ROADMAP.md`, item 6): restore a record from a backup `.zip` into a new folder and open it.
- Idea, not approved (`ROADMAP.md`, item 5): `modality` and `region` frontmatter fields on imaging reports for reliable filters; needs a validator rule and an import-prompt change (today the comparison uses the filename slug).

New ideas go here first; a substantial one becomes a spec in `docs/specs/` before any plan.
