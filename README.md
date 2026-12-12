# tjm-health-app

Desktop app (Tauri) for an individual, AI-assisted personal health record.

- After installation, the app scaffolds a health-record folder (structure, AI-agent instructions, reference tables, validator) so the user runs the interview and document ingestion with their own AI agent.
- Afterwards, the app is a read-only dashboard over that folder (Markdown + CSV, no database).

## Status

Design phase. Nothing implemented yet.

## `prototype/`

Generic "method" copied from the working personal prototype (a private repository; **no personal data here**):

- `CLAUDE.md`, `README.md` — agent rules and usage of the prototype.
- `docs/specs/` — prototype design spec (data model, file formats, validator rules).
- `reference/` — canonical analytes and metrics.
- `templates/` — event templates and the per-person skeleton.
- `tools/validate/` — Go validator with tests and fixtures (`cd prototype && go test ./...`). This is the behavior to port to Rust, kept until the Rust validator reaches parity.

## Privacy

Local-only git repository. Never add a remote or push without an explicit request. Never read or copy files from the private prototype repository's `people/` folder.
