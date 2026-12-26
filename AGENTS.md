# Agent instructions

Anamnesis: a Tauri desktop app (Rust + Svelte 5) that scaffolds a personal health-record folder (Markdown + CSV) and then shows it as a read-only dashboard. The user's own AI agent writes the record; the app has no AI.

## Reading order

1. `docs/PROJECT_CONTEXT.md` — what the product is, layout, vocabulary.
2. `docs/DECISIONS.md` — contracts that bind any change (security boundary, privacy, schema, i18n).
3. `docs/TODO.md` — current state and next steps.
4. For the area you touch: the base design `docs/specs/2026-12-12-desktop-app-design.md`, then the matching phase spec in `docs/specs/` and its plan in `docs/plans/` (plans own execution state and approval evidence).
5. `README.md` for install, build and release steps. The old pt-BR `ROADMAP.md` (all items shipped) was retired on 2026-12-16; it remains in git history and is cited by the phase specs as their source.

## Verified commands

Checked 2026-12-26 on Windows 11 (Node 24, Rust stable; `npm ci` not rerun); CI runs the same checks with Node 22 on Windows and Ubuntu (`.github/workflows/ci.yml`).

- `cd app && npm ci` — install frontend dependencies.
- `cd app && npm run check` — svelte-check (0 errors, 0 warnings).
- `cargo test --workspace` — all Rust tests pass (one test ignored in `app/src-tauri/tests/dashboard.rs`). Needs the built frontend in `app/build` (`cd app && npm run build`), since the app embeds it.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- `cd app && npm run tauri dev` — development window. Before testing validation in it, run `node app/scripts/sidecar.mjs` from the root and, if `target/debug/hr-validate-sidecar.exe` is still older, copy the new binary from `app/src-tauri/binaries/` over it.

Unverified here: `npx tauri build` (installers; runs `app/scripts/sidecar.mjs` to bundle `hr-validate`), `scripts/upgrade-test.ps1` (manual method-upgrade test).

## Repository conventions

- Code, identifiers, docs, specs and plans in English; talk with the user in pt-BR. New ideas go to the `docs/TODO.md` backlog, not a separate roadmap file. UI strings live only in `app/src/lib/i18n/pt-BR.ts` and `en.ts` with identical keys — never hard-code UI text in components.
- Commits: Conventional Commits with a scope (`feat(app)`, `feat(core)`, `feat(method)`, `docs(plan)`, `fix(app)`); releases are `chore: release X.Y.Z`.
- Substantial work: a dated spec in `docs/specs/`, then a plan in `docs/plans/` with an "Execution state" table, implemented phase by phase with a user-validation gate after each phase. Work on a feature branch and merge through a PR.
- Agent rules for record folders are generated from `method/` (rules in `method/rules/*.md`, per-language templates and `prompts.toml` in `method/locales/<lang>/`). Task procedures live in `method/skills/<name>.md` (English, one source); `prompts.toml` holds only the short requests, each naming an existing skill, and nothing the agent needs may live only there. Golden `AGENTS.md` and skill files live in `crates/hr-core/tests/golden/` (`UPDATE_GOLDEN=1 cargo test -p hr-core --test method` rewrites them; review the diff).
- Any change to a managed method file or the data format goes through the versioned upgrade flow (`.health/method.toml`); a format change bumps `SCHEMA_VERSION` in `crates/hr-core/src/load.rs`.
- Releases, version bumps, merges and pushes happen only when the user asks. A release bumps the version in `app/src-tauri/tauri.conf.json`, `app/src-tauri/Cargo.toml` (package and `hr-core` dependency), `crates/hr-core/Cargo.toml` and `app/package.json`, then follows the `README.md` steps.
- Public repository: no personal health data. Demo and fixtures are fictitious. Never read or copy anything from the private prototype repository's `people/` folder.
- `prototype/` is a frozen snapshot of the original method; its `CLAUDE.md` is prototype content, not instructions for this repository.

## Context maintenance

Update existing memory documents when their content changes: current work in `docs/TODO.md`, durable decisions in `docs/DECISIONS.md`, and stable product facts in `docs/PROJECT_CONTEXT.md`. Update this file only for recurring, verified instructions. Remove duplication and stale history while preserving active constraints, approval references, and explicit backlog items; retain necessary detail even when a document is long.
