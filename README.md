# Anamnesis

Desktop app (Windows and Linux) for keeping your own health record with the help of an AI agent. The record is a plain folder of Markdown and CSV files that you own; the app has no AI and no database.

## How it works

1. **Create the record.** A wizard creates the record folder: one folder per person, reference tables, a validator, and an `AGENTS.md` with the rules your agent follows. It can also adopt an existing folder in the original prototype format.
2. **Your agent fills it in.** Open the folder in your own AI agent (Claude Code, Codex, etc.) and ask in plain words, such as "import my exams"; the app shows a short request for each task, and the folder tells the agent how to do it. It covers the first interview, importing documents dropped in `inbox/`, lab analysis, recommendations, health questions, visits, measurements, the health summary, and fixing validation errors.
3. **The app shows it.** The app watches the folder and displays it live, read-only: a home screen with the next step, lab and measurement charts, imaging reports, history, recommendations, health questions, a printable health summary (written by your agent, emergency data first, to take to a new doctor or leave with someone you trust) next to an automatic summary, search, and alerts for urgent or overdue actions.

The UI and the record can each be in Portuguese (pt-BR) or English. A fictitious demo record lets you look around before creating your own.

The whole record can be saved as a `.zip` in **Settings** and restored into a new folder from the home screen.

## Install

Download the latest installer from [Releases](https://github.com/Thiagojm/tjm-health-app/releases/latest).

- **Windows 11:** run `Anamnesis_<version>_x64-setup.exe`. It installs for the current user, without admin rights. The installer is not code-signed, so SmartScreen shows "Windows protected your PC": click **More info**, then **Run anyway**.
- **Linux:** run the AppImage (`chmod +x Anamnesis_<version>_amd64.AppImage`) or install the `.deb` (`sudo apt install ./Anamnesis_<version>_amd64.deb`).
  - The AppImage needs FUSE 2; without it, start it with `APPIMAGE_EXTRACT_AND_RUN=1`.
  - Blank or flickering window on Wayland with an NVIDIA GPU: start the app with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

The app updates itself (Windows and AppImage); a `.deb` install shows a download link instead. Versions up to 0.1.1 were called `tjm-health-app`: on Windows, uninstall it before installing Anamnesis. Records and settings are kept.

## Privacy

The app never sends your health data anywhere. Its only network use is the update: a check each time the app opens, which downloads `latest.json` from this repository's releases, and the installer when you choose to update. You can turn the check off under **Settings**; then the app makes no network connections at all. No telemetry, no crash reports.

Your AI agent is a separate program. What it reads in the record is sent to the AI provider you chose, under that provider's terms, and when you ask for recommendations it may search the web for guidelines using only age, sex and conditions. If the record folder is inside a synced folder (OneDrive, Dropbox, etc.), that service copies it too.

This repository contains no personal health data: the demo record and test fixtures are fictitious.

## Development

Requirements: Rust (stable), Node.js 22, and on Linux the Tauri system packages:

```sh
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev
```

```sh
cd app
npm ci
npm run tauri dev      # development window
npx tauri build        # installers in target/release/bundle/
```

Tests (the Rust tests need the built frontend in `app/build`):

```sh
cd app && npm run check && npm test && npm run build && cd ..
cargo test --workspace
```

CI also runs `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

### Layout

- `app/` — the Tauri app: Svelte 5 frontend in `app/src/`, Rust backend in `app/src-tauri/`.
- `crates/hr-core/` — data model, loader, validator (`hr-validate`), and method generation and upgrades.
- `method/` — the files installed into a record: agent rules, task skills, per-language templates and short requests, reference tables, demo record.
- `docs/` — project context, decisions and next steps (`CONTEXT.md`), and dated specs and plans.
- `prototype/` — frozen snapshot of the original method.

Contributors and agents start with [`AGENTS.md`](AGENTS.md).

### Releasing

1. Bump the version in `app/src-tauri/tauri.conf.json`, `app/src-tauri/Cargo.toml` (package and `hr-core` dependency), `crates/hr-core/Cargo.toml` and `app/package.json` (plus the matching lines in `app/package-lock.json` and `Cargo.lock`), commit as `chore: release X.Y.Z`, and push.
2. Run `gh workflow run release.yml`. It builds signed installers into a draft release `v<version>`.
3. Check the draft, then publish it: `gh release edit v<version> --draft=false`.

The updater signing key is kept offline by the maintainer and stored in the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## License

[MIT](LICENSE)
