# tjm-health-app

Desktop app (Tauri) for an individual, AI-assisted personal health record.

- After installation, the app scaffolds a health-record folder (structure, AI-agent instructions, reference tables, validator) so the user runs the interview and document ingestion with their own AI agent.
- Afterwards, the app is a read-only dashboard over that folder (Markdown + CSV, no database).

## Status

Phases 1-5 of the plan are implemented: the Rust validator (ported from the prototype's Go validator, which was retired after byte-for-byte parity on Windows and Linux), schema v1 and method generation, the install/adoption wizard, the read-only live dashboard, and the method upgrade flow. Phase 6 (packaging and Linux verification) is in progress. There are no releases and no auto-update yet.

- Design: [`docs/specs/2026-12-12-desktop-app-design.md`](docs/specs/2026-12-12-desktop-app-design.md)
- Plan and execution state: [`docs/plans/2026-12-12-desktop-app-plan.md`](docs/plans/2026-12-12-desktop-app-plan.md)
- Feature ideas (pt-BR): [`ROADMAP.md`](ROADMAP.md)

## Install (test builds)

Installers come from the `Build` GitHub Actions workflow (workflow artifacts, not releases): `gh run download <run-id>`.

- **Windows 11:** run `tjm-health-app_<version>_x64-setup.exe`. It installs for the current user, without admin rights. The installer is not code-signed, so Windows SmartScreen shows "Windows protected your PC": click **More info**, then **Run anyway**. If WebView2 is missing, the installer downloads it from Microsoft. Uninstall from Settings > Apps.
- **Linux:** either `chmod +x tjm-health-app_<version>_amd64.AppImage` and run it, or install the `.deb` (`sudo apt install ./tjm-health-app_<version>_amd64.deb`). On Wayland with an NVIDIA GPU, a blank or flickering window is a known WebKitGTK issue; start the app with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. The AppImage needs FUSE 2 (`fuse2` on Arch); without it, start it with `APPIMAGE_EXTRACT_AND_RUN=1`.

## Build from source

Requirements: Rust (stable), Node.js 22, and on Linux the Tauri system packages (`libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev`).

```sh
cd app
npm ci
npm run tauri dev      # development window
npx tauri build        # installers in target/release/bundle/
```

`tauri build` first runs `app/scripts/sidecar.mjs`, which builds the validator (`hr-validate`) and bundles it next to the app. Tests: `cargo test --workspace` and `npm run check` (in `app/`). `scripts/upgrade-test.ps1` builds two app versions to test the method upgrade by hand.

## `prototype/`

Generic "method" copied from the working personal prototype (a private repository; **no personal data here**):

- `CLAUDE.md`, `README.md` — agent rules and usage of the prototype.
- `docs/specs/` — prototype design spec (data model, file formats, validator rules).
- `reference/` — canonical analytes and metrics.
- `templates/` — event templates and the per-person skeleton.

The prototype's Go validator (`tools/validate/`) was removed after the Rust port reached parity; its fixture lives in `crates/hr-core/tests/fixtures/valid`, and the prototype's own `CLAUDE.md`/`README.md` still mention it because they are a snapshot. The Go code and the parity harness remain in git history (last present in commit `45b1829`).

## Privacy

The app makes no network connections: no telemetry, no crash reports, no update check (an opt-in update check is planned). The record folder stays where the user puts it.

Public repository (MIT). It contains no personal health data: `prototype/` holds only the generic method and fictitious fixtures. Never read or copy files from the private prototype repository's `people/` folder.

## License

[MIT](LICENSE)
