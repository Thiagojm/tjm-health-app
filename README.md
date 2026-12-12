# tjm-health-app

Desktop app (Tauri) for an individual, AI-assisted personal health record.

- After installation, the app scaffolds a health-record folder (structure, AI-agent instructions, reference tables, validator) so the user runs the interview and document ingestion with their own AI agent.
- Afterwards, the app is a read-only dashboard over that folder (Markdown + CSV, no database).

## Status

Design approved; implementation not started.

- Design: [`docs/specs/2026-12-12-desktop-app-design.md`](docs/specs/2026-12-12-desktop-app-design.md)
- Plan and execution state: [`docs/plans/2026-12-12-desktop-app-plan.md`](docs/plans/2026-12-12-desktop-app-plan.md)

## `prototype/`

Generic "method" copied from the working personal prototype (a private repository; **no personal data here**):

- `CLAUDE.md`, `README.md` — agent rules and usage of the prototype.
- `docs/specs/` — prototype design spec (data model, file formats, validator rules).
- `reference/` — canonical analytes and metrics.
- `templates/` — event templates and the per-person skeleton.
- `tools/validate/` — Go validator with tests and fixtures (`cd prototype && go test ./...`). This is the behavior to port to Rust, kept until the Rust validator reaches parity.

## Privacy

Public repository (MIT). It contains no personal health data: `prototype/` holds only the generic method and fictitious fixtures. Never read or copy files from the private prototype repository's `people/` folder.

## License

[MIT](LICENSE)
