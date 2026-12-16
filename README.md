# Anamnesis

Desktop app (Tauri) for an individual, AI-assisted personal health record. The repository keeps its original name, `tjm-health-app`.

- After installation, the app scaffolds a health-record folder (structure, AI-agent instructions, reference tables, validator) so the user runs the interview and document ingestion with their own AI agent.
- Afterwards, the app is a read-only dashboard over that folder (Markdown + CSV, no database).

## Status

The v1 plan is implemented and was first released as v0.1.1 with signed auto-update (Windows and Linux): the Rust validator, schema v1 and method generation, the install/adoption wizard, the read-only live dashboard, the method upgrade flow, packaging, and the release pipeline. The method version (`hr-core` crate) is still 0.1.0.

Roadmap phases 1–4 are implemented, validated (2026-12-14), merged into `main`, and released in v0.2.0: string catalog, versioned prompt catalog, alerts area with overdue and urgent actions, record backup, a 4-step create flow with tips and "+ Pessoa", the onboarding checklist, the imaging tab, the read-only demo record, schema v2 with recommendations, the visit summary, record search, and a switchable English UI with English records and demo. v0.3.0 added the visual redesign (sidebar navigation, new home screen, dark mode); v0.4.0 added evidence rules for recommendations and clickable links and DOIs in recommendation notes; v0.5.0 (latest, 2026-12-16) added the Overview main + side layout and health questions ("Dúvidas", schema v3).

- Design: [`docs/specs/2026-12-12-desktop-app-design.md`](docs/specs/2026-12-12-desktop-app-design.md)
- v1 plan and execution state: [`docs/plans/2026-12-12-desktop-app-plan.md`](docs/plans/2026-12-12-desktop-app-plan.md)
- Roadmap phases: per-phase specs in `docs/specs/` and execution state in `docs/plans/*-roadmap-phase*-plan.md`
- Project memory for contributors and agents: [`AGENTS.md`](AGENTS.md), with current work and backlog in [`docs/TODO.md`](docs/TODO.md)

## Install (test builds)

Installers come from the `Build` GitHub Actions workflow (workflow artifacts, not releases): `gh run download <run-id>`.

- **Windows 11:** run `Anamnesis_<version>_x64-setup.exe`. It installs for the current user, without admin rights. The installer is not code-signed, so Windows SmartScreen shows "Windows protected your PC": click **More info**, then **Run anyway**. If WebView2 is missing, the installer downloads it from Microsoft. Uninstall from Settings > Apps.
- **Linux:** either `chmod +x Anamnesis_<version>_amd64.AppImage` and run it, or install the `.deb` (`sudo apt install ./Anamnesis_<version>_amd64.deb`). On Wayland with an NVIDIA GPU, a blank or flickering window is a known WebKitGTK issue; start the app with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. The AppImage needs FUSE 2 (`fuse2` on Arch); without it, start it with `APPIMAGE_EXTRACT_AND_RUN=1`.
- **From v0.1.1 or earlier:** those releases were named `tjm-health-app`. On Windows, uninstall `tjm-health-app` from Settings > Apps before installing Anamnesis; otherwise the update installs Anamnesis beside it. The `anamnesis` `.deb` replaces the `tjm-health-app` package. Records and settings are kept, since the app identifier did not change.

## Build from source

Requirements: Rust (stable), Node.js 22, and on Linux the Tauri system packages (`libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev`).

```sh
cd app
npm ci
npm run tauri dev      # development window
npx tauri build        # installers in target/release/bundle/
```

### Releases and updates

Updates are signed with the updater key pair; its private half is kept by the maintainer, offline, and stored in the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. To release: bump the version in `app/src-tauri/tauri.conf.json`, `app/src-tauri/Cargo.toml` and `app/package.json`, push, run `gh workflow run release.yml`, check the draft release `v<version>`, then publish it (`gh release edit v<version> --draft=false`). Installed apps see it at their next daily check. Windows (NSIS) and the AppImage update in place; a `.deb` install shows a download link instead.

`tauri build` first runs `app/scripts/sidecar.mjs`, which builds the validator (`hr-validate`) and bundles it next to the app. Tests: `cargo test --workspace` and `npm run check` (in `app/`). `scripts/upgrade-test.ps1` builds two app versions to test the method upgrade by hand.

## `prototype/`

Generic "method" copied from the working personal prototype (a private repository; **no personal data here**):

- `CLAUDE.md`, `README.md` — agent rules and usage of the prototype.
- `docs/specs/` — prototype design spec (data model, file formats, validator rules).
- `reference/` — canonical analytes and metrics.
- `templates/` — event templates and the per-person skeleton.

The prototype's Go validator (`tools/validate/`) was removed after the Rust port reached parity; its fixture lives in `crates/hr-core/tests/fixtures/valid`, and the prototype's own `CLAUDE.md`/`README.md` still mention it because they are a snapshot. The Go code and the parity harness remain in git history (last present in commit `45b1829`).

## Privacy

The only network use is the update check: at startup, at most once a day, the app downloads `latest.json` from this repository's GitHub Releases. It is on by default and can be turned off under **Sobre**; turned off, the app makes no network connections. No telemetry, no crash reports, and no health data is ever sent. The record folder stays where the user puts it.

Public repository (MIT). It contains no personal health data: `prototype/` holds only the generic method and fictitious fixtures. Never read or copy files from the private prototype repository's `people/` folder.

## License

[MIT](LICENSE)
