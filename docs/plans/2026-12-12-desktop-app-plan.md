# Personal Health Record Desktop App — Implementation Plan

- **Spec:** [`docs/specs/2026-12-12-desktop-app-design.md`](../specs/2026-12-12-desktop-app-design.md) (approved 2026-12-12; amended the same day: public repo, MIT, Linux via CI). Section references below (§) point to the spec.
- **Date:** 2026-12-12

## Execution state

| Field | Value |
|-------|-------|
| Spec approval | Approved by the user, 2026-12-12 |
| Plan approval | Approved by the user, 2026-12-12 |
| Authorized phase | Phase 7 (authorized 2026-12-12) |
| Completed phases | Phase 1 implemented and verified 2026-12-12 (commit 9d659b0). Phase 2 implemented and verified locally 2026-12-12 (commit 0dd0a88). Phase 3 implemented and validated by the user 2026-12-12 (commit 4f7776a). Phase 4 committed (c34f04e). Phase 5 committed (eae53a8). Phase 6 closed by the user 2026-12-12: packaging config, sidecar, CI workflows and README done; the Windows installer builds locally; Linux CI green; Windows 11 install test passed; Omarchy install and Linux network check passed on the 0.1.0 AppImage; window minimum size lowered after an Omarchy tiling bug and the fix re-tested; the cross-OS folder check was skipped at the user's decision (generation is OS-independent by design) |
| Verification status | Phase 1: CI run 49003024771 green on windows-latest and ubuntu-latest. Phases 2-5, Windows, local: `cargo test --workspace` green (hr-core: 22 unit, 5 ported Go, 11 method, 8 schema-v1, 8 plan, 12 upgrade; app: 10 unit, 9 ops including upgrade with and without git, 3 dashboard); parity harness green; `cargo fmt` and `cargo clippy --workspace --all-targets -D warnings` clean; `npm run check` 0 errors; `npm run build` succeeds; Phase 4 reload timing 36 ms (limit 200 ms). `scripts/upgrade-test.ps1` ran: both debug builds produced and the edited sources restored byte for byte. Phase 6: `npx tauri build` on Windows produced `tjm-health-app_0.1.0_x64-setup.exe` (2.9 MiB) with the sidecar. CI run 49018031145 (commit 863f16d) green on windows-latest and ubuntu-latest (fmt, clippy, tests, parity, svelte-check). Build run 49018031104 green: NSIS on Windows; AppImage and .deb on ubuntu-22.04 with `usr/bin/hr-validate-sidecar` in the .deb and the `xvfb-run` smoke test still running at 20 s. Artifacts: `gh run download 49018031104`. Go validator retired 2026-12-12 at the user's decision: fixture moved to `crates/hr-core/tests/fixtures/valid`, `prototype/tools/validate`, `prototype/go.mod` and the parity harness deleted (last present in 45b1829), Go steps removed from CI. The user installed, opened and uninstalled the NSIS build on Windows 11 successfully (2026-12-12). Omarchy (2026-12-12, Hyprland/Wayland, Intel UHD 620, 1920x1080 at scale 1.5, no `fuse2`): the AppImage from build run 49025750491 runs with `APPIMAGE_EXTRACT_AND_RUN=1`; the user created and opened a record (`install: done, 0 warning(s)`). Network: `ss -tuapn` polled every second for the app, WebKit and validator processes during the whole session recorded zero TCP/UDP sockets (only Unix sockets). Bug found: tiled, Hyprland gives the window 621x670 logical pixels, but `minWidth` 800 makes GTK commit an 800-wide geometry (`WAYLAND_DEBUG`: `configure(621, 670)` then `set_window_geometry(0, 0, 800, 670)`); Hyprland shrinks the drawing but not the pointer mapping, so clicks land off target (the notices checkbox could not be ticked). Worked when floating. Fix: minimum size 480x400 (commit 87e8e40; CI 49038941635 and Build 49038941695 green). Re-test of that build tiled: the window commits `set_window_geometry(0, 0, 621, 670)` and the user ticked the notices checkbox. The user checked the other screens at narrow widths in a `tauri dev` window on Windows and found them working (2026-12-12). Cross-OS folder check: skipped at the user's decision, not run. Phase 7 (2026-12-13): CI and Build green on 4977b78; release run 49058988110 produced the v0.1.0 draft (NSIS, AppImage, .deb, `.sig` files, `latest.json` with windows/linux targets; signature key id matches the configured public key); the user approved publishing it and installed v0.1.0 on Windows. Release run 49061370415 produced v0.1.1 (commit 4f277da), published at the user's request; the public `releases/latest/download/latest.json` served 0.1.1. The user reported that the installed v0.1.0 detected v0.1.1, installed it and restarted. Not yet run: AppImage update on Linux; traffic capture during an update check. |
| Blockers | Each release needs the user's explicit request. |
| Next action | Remaining Phase 7 acceptance, by the user: the same update test on Linux with the AppImage (install v0.1.1, then a later release). The traffic capture was dropped by the user on 2026-12-26, not run. Then the user's final v1 acceptance. |

Phase 3 notes (choices where the plan was silent):
- The §4.6 three-way/adoption planner lives in `hr-core::plan`, so it is tested without Tauri; the app's `ops` module adds git, the inbox copy and the read-only guard.
- A folder is adoptable when `people/` exists and `.health/config.toml` does not.
- App commits stage only the paths the app wrote (plus `.health/base`, `config.toml`, `method.toml`); `.new` files and unrelated user changes stay unstaged.
- The validator is resolved next to the app executable; `externalBin` bundling is deferred to Phase 6.
- `prompts.toml` placeholders are `{{name}}` and `{{person}}`.
- The app crate is rlib-only (no cdylib) and the template's release profile was dropped; revisit in Phase 6.
- CSP keeps `style-src 'unsafe-inline'` because Svelte/Vite inject style tags in dev.
- The plan preview shows unified diffs, not side-by-side.
- `app_state.app_version` is the app's package version.

Phase 4 notes (choices where the plan was silent):
- Series building, action sorting, timeline merge and document splitting live in Rust (`app/src-tauri/src/dashboard.rs`) and are unit-tested there, not in TS.
- Only `notify-debouncer-mini` is a direct dependency; `notify` is used through its re-export, so the two versions cannot drift.
- The watcher also ignores `.health/bin/`; `inbox/` changes reload everything (the count is shown on the overview).
- Overdue: a `YYYY-MM` due date is overdue once its month has passed; only `open` actions are listed.
- Points from `value_converted` are drawn as diamonds and get no reference band (row bounds are in the original unit).
- The band is drawn per row as stepped rectangles (ECharts markArea), extended by a small margin after the last point; one-sided bounds are dashed threshold segments.
- The Markdown viewer strips images, styles and embeds (no remote resources); external links go through an `open_external` command limited to http, https and mailto.
- The separate Validação tab was folded into the overview's validation panel.
- The record opens on the overview, or on Primeiros passos when it has no data yet.

Phase 5 notes (choices where the plan was silent):
- The three-way logic lives in `plan.rs` (shared by config changes and upgrades); `upgrade.rs` adds version comparison, the open-time status, and `plan_upgrade`. Apply writes the plan's own N as the new base, so tests can simulate a later build.
- An upgrade is offered when `method_version` is older than this build's, or when `.health/base/` no longer matches what `config.toml` generates (config edited outside the app). A folder from a newer app gets a notice and no plan.
- Nothing is applied on open: the banner leads to the preview, where unedited files are marked automatic. Cancel keeps the banner.
- A clean merge whose result equals C is treated as "kept" (no write, no review). This makes a re-plan after an interrupted apply converge without asking again; conflicts with `.new` files are offered again.
- Reference CSV merge applies whenever C differs from both B and N (no review needed; shown as a diff). The header follows N unless the user changed it. Rows compare after stripping `\r`.
- Deleted files kept deleted are stored as `deleted = [...]` in `method.toml` (before `files`), shown as "apagado (mantido)" and not offered again; a file restored by hand drops out of the list.
- Migrations are a table of steps keyed by `schema_version` in `plan.rs`; only 0 → 1 exists. A v1 folder no longer gets missing `problems.csv`/`actions.csv` recreated by config changes.
- The diff view has a side-by-side mode (default) and the unified mode.
- Commit message: `chore: method <old> -> <new>`, paths as in config changes.

Phase 6 notes (choices where the plan was silent):
- The sidecar is named `hr-validate-sidecar` so Tauri's dev-time copy into `target/<profile>/` never overwrites the workspace's own `hr-validate`. `app/scripts/sidecar.mjs` (beforeBuildCommand) builds it in release and copies it to `app/src-tauri/binaries/` (ignored by git). `build.rs` writes an empty placeholder when it is missing so tests and `tauri dev` still compile; `bundled_validator` skips empty files and falls back to the workspace build.
- NSIS: per-user install, WebView2 download bootstrapper (contacts Microsoft only during install, and only if WebView2 is missing), installer languages PortugueseBR and English.
- `.github/workflows/build.yml` runs on push to main and on demand; Linux builds on `ubuntu-22.04` (older glibc, so the AppImage runs on more distributions). The smoke test runs the release binary under `xvfb-run` and passes if it is still running after 20 s.
- `ci.yml` now installs the WebKitGTK packages on Linux and builds the frontend before cargo, because the app embeds `app/build/`; Phases 2-5 had not been through CI yet.
- CI's rustfmt (Rust 1.100) formats `csv_row!` invocations differently from 1.98; they carry `#[rustfmt::skip]` so both versions agree.
- Go retirement: the parity harness was dropped rather than kept, since it cannot run without the Go code; git history keeps it. The prototype's `CLAUDE.md`/`README.md` were left as a snapshot even though they still mention `go run ./tools/validate`.
- Product name stays `tjm-health-app` (the repository name), as the placeholder the spec asks for.
- Window minimum size is 480x400 (was 800x560): a tiling compositor may give the window less than its minimum, and on Hyprland that offsets every click. 480 fits half of a 1280-wide logical screen with room to spare.

Phase 7 notes (choices where the plan was silent):
- The user generated the updater key pair on 2026-12-12 (`tauri signer generate`, private key in `~/.tauri/`, to be kept offline and in a password manager) and set the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The public key is in `tauri.conf.json`.
- The check and install run in Rust (`app/src-tauri/src/updater.rs`), so the webview gets no updater or process permission; the state lives in the existing `update_check`/`last_update_check` fields of the app state file. A failed startup check is logged and silent; the manual "Verificar agora" shows the error.
- `createUpdaterArtifacts` is enabled only by `tauri.release.conf.json`, used by `release.yml`, so local builds and `build.yml` need no private key.
- `release.yml` runs only by `workflow_dispatch` and creates a DRAFT release `v<version>`; the updater sees it only after it is published, which keeps each release an explicit step.
- The toggle and "Verificar agora" are under "Sobre" (app-level settings; the record "Configurações" belong to the folder). The banner sits above every screen.
- A `.deb` install is detected as Linux without `APPIMAGE` set and gets a "Baixar no GitHub" link (the updater could install a `.deb` only through root).
- Windows install mode is `passive` (progress bar, no prompts; the NSIS install is per-user, so no UAC).

The implementing agent updates this block at the end of every phase.

## Goal

Ship v1 as specified: the `hr-core` library and the `hr-validate` CLI at parity with the Go validator and extended with schema v1; a Tauri app (Windows + Linux) that installs or adopts a record folder, guides onboarding, shows a live read-only dashboard, upgrades the method with a previewed three-way merge, and is packaged as NSIS/AppImage/`.deb`. The GitHub-based auto-update pipeline is the last phase.

## Out of scope (from spec §2)

- Built-in AI, OCR, and PDF parsing.
- Editing clinical data in the app (only copies into `inbox/`).
- macOS, mobile, sync, encryption, and backup services.
- Locales other than pt-BR.
- Code signing.
- Launching agents.
- Databases or caches.

## Prerequisites

- **Toolchain (verified 2026-12-12 on the dev machine):** Rust 1.98.1, Node 24.21 / npm 12.2, Go 1.27.1, and git 2.55. Go is needed only for the parity harness.
- **Tauri v2 system prerequisites:**
  - Windows: WebView2 (present on Windows 11) and MSVC build tools; check with `cargo tauri info` at the start of Phase 3.
  - Linux: `webkit2gtk-4.1` and friends, installed in the GitHub Actions `ubuntu-latest` job.
- **Linux verification:** GitHub Actions only (`ubuntu-latest`). Do **not** install WSL. The user tests Linux artifacts manually on Omarchy.
- **CI:** `.github/workflows/ci.yml` on `windows-latest` and `ubuntu-latest`, on push and pull request. Every phase keeps it green. CI results are read with `gh run list` / `gh run view` after a push the user asked for.
- **Dependencies:** new crates and npm packages beyond those listed per phase need the user's approval. Listed and pre-approved by the spec:
  - crates: `include_dir`, `notify` (+ debouncer), `diffy` (3-way line merge), `sha2`, `toml`/`serde`, `regex`, `tauri` v2 + official plugins (`dialog`, `opener`, `single-instance`, and `updater` in Phase 7 only);
  - npm: `svelte`, `typescript`, `vite`, `@tauri-apps/api`, `echarts`, a Markdown renderer (`marked`), and `dompurify`.
- **Privacy:** never read `D:\Projetos\tjm-health\people\`. All test data is fictitious and lives in the repo fixtures.
- **Git:** public repository `github.com/Thiagojm/tjm-health-app` (MIT). Author e-mail is the GitHub noreply address (repo-local git config). Commit only after the user's OK, ending messages with the harness attribution line. Push only when the user asks.

## Decision authority

- **Resolved:** everything in spec §10 "Resolved decisions" and "Implementer-chosen details".
- **Delegated to the implementer:** internal module layout of `hr-core`, helper names, Svelte component structure, CSS, test helper organization, and the exact wording of UI strings that the spec does not fix. Follow existing patterns.
- **Requires renewed approval:**
  - any dependency not listed above;
  - any change to a CSV header, a validation rule, the folder layout, managed-file list, or upgrade semantics;
  - any network behavior;
  - any deviation from Go parity;
  - anything touching the deferred decisions (product name, updater keys, Go retirement).

## Phases

Every phase ends at a **user validation gate**. The implementing agent then:

1. reports what changed;
2. reports which automated checks passed and which remain unverified;
3. gives the user testing instructions and known limitations;
4. updates the Execution state;
5. stops.

The next phase starts only after the user tests and explicitly authorizes it. Approval of this plan or an earlier phase never authorizes a later one, and never authorizes commits, pushes, or releases.

---

### Phase 1 — `hr-core` validator port and Go parity

**Goal:** `hr-validate` reproduces the Go validator exactly (spec §4.4, R5-CLI semantics, R6 on Windows).

**Steps**

1. **Workspace.**
   - Create root `Cargo.toml` (workspace with `crates/hr-core`) and `crates/hr-core/Cargo.toml` (lib + `[[bin]] hr-validate`); dependencies `regex` only, plus dev-dependencies as needed. (Implemented with no dependencies at all: the three patterns are hand-written matchers.)
   - Update `.gitignore` with `target/`.
   - Acceptance: `cargo build -p hr-core` succeeds.
2. **Strict CSV reader** (`src/csv.rs`).
   - RFC 4180 with Go `encoding/csv` semantics: `LazyQuotes` off, variable field count, bare-quote errors, `""` escapes, CRLF handling, and a line number per record as Go's `FieldPos(0)` (start line of the record).
   - Acceptance: unit tests for quoted commas and newlines, bare `"`, an empty trailing line, and CRLF.
3. **Primitives** (`src/primitives.rs`).
   - `valid_date` with the semantics of Go's `time.Parse("2006-01-02")`: exactly 10 chars, calendar and leap years checked.
   - `is_number` mirroring Go's `strconv.ParseFloat(s, 64)` acceptance: signs, exponents, `inf`/`infinity`/`nan` case-insensitive, hex floats, underscores only where Go allows them, no surrounding spaces.
   - Regexes: `[0-9]` instead of `\d`.
   - BOM stripping.
   - Acceptance: table tests that include the edge numbers and dates from spec §4.4.3.
4. **Validator** (`src/validate.rs`, `src/frontmatter.rs`, `src/violation.rs`).
   - Line-by-line port of `prototype/tools/validate/main.go`: reference loading; `lab-results.csv`; `measurements.csv`; event dirs; the frontmatter subset parser (comments, quotes, inline and block lists, duplicate keys, unclosed block); violation formatting; stable sort by (path, line); `person` filter; and a fatal error when `people/` is missing or the person is unknown.
   - The check order inside each function must match Go so that the order of ties matches.
   - Acceptance: compiles; the public functions are `validate(root, person)` and `Violation`.
5. **CLI** (`src/bin/hr-validate.rs`).
   - Flags `--root`/`-root` and `--person`/`-person`; stdout lines and `N violation(s)`; exit codes 0/1/2; fatal errors to stderr as `validate: <msg>`.
   - Acceptance: running on `prototype/tools/validate/testdata/valid` prints `0 violation(s)` and exits 0.
6. **Ported tests** (`tests/go_ported.rs`).
   - All Go tests, reading the fixture from `../../prototype/tools/validate/testdata/valid`, with `copy_valid`, `replace_in`, and `append_to` helpers.
   - Acceptance: `cargo test -p hr-core` is green.
7. **Parity harness** (`tests/parity.rs`, `#[ignore]`).
   - Case list: the Go cases plus the §4.4.3 extra corpus, defined as mutations of the valid fixture or small standalone trees.
   - For each case: build a temp tree, run `go run ./tools/validate -root <tmp>` with cwd `prototype/` and the built `hr-validate -root <tmp>`, and compare the exit code and stdout. (Implemented with a `go build` binary instead of `go run`, which rewrites exit codes, and with byte-exact comparison: no normalization was needed. See spec §4.4.3 item 5 for the documented deviations.)
   - Print a unified diff per failing case.
   - Acceptance: `cargo test -p hr-core --test parity -- --ignored` reports zero diffs on Windows.

8. **CI workflow** (`.github/workflows/ci.yml`).
   - Matrix `windows-latest` + `ubuntu-latest`: set up Rust and Go; run `cargo test -p hr-core`, the parity harness (`--ignored`), and `go test ./...` in `prototype/`.
   - Acceptance: after the user-approved push, the CI run is green on both OSes (this gives R6 on Linux).

**Automated verification**

```powershell
cargo test -p hr-core
```

```powershell
cargo test -p hr-core --test parity -- --ignored
```

```powershell
cd prototype; go test ./...
```

The Go suite must still pass because the reference is untouched.

**User testing:** run the CLI on the fixture and on a broken copy, and compare with `go run ./tools/validate -root <same dir>` from `prototype/`. Optionally run both validators on the user's own folder **by the user**: the agent never runs them there.

**Completion condition:** all of the above are green locally on Windows and in CI on Windows and Linux. The Go code stays as the reference.

**Gate:** stop and wait for authorization of Phase 2.

---

### Phase 2 — Schema v1, loader, and method generation

**Goal:** `hr-core` validates the new files (§4.3), exposes `load()` (§4.4.1), and generates the managed files from config (§4.5). The user can generate a folder with a dev example and use it with their agent.

**Depends on:** Phase 1.

**Steps**

1. **Model and loader** (`src/model.rs`, `src/load.rs`).
   - `Record { reference, people, violations }`; per person: lab rows, measurements, events (including `analyses/` as type `analysis`), problems, actions, timeline entries (prototype line format), and an inbox count at the root.
   - Refactor `validate()` to run its checks over the loaded structures, with an unchanged output.
   - Acceptance: ported tests and parity are still green; a test asserts that `load(fixture).violations == validate(fixture)`.
2. **Schema v1 rules.**
   - `problems.csv` and `actions.csv` header and column rules, cross-reference `problem_id`, the `origin: ai` → `source` in `analyses/` rule, and `analyses/` as an event dir with `type: analysis`.
   - `schema_version` read from `.health/method.toml` when present; a newer version is a fatal error (exit 2).
   - Acceptance: one positive and one negative test per rule. The fixture gains `crates/hr-core/tests/fixtures/v1/` (a copy of the valid tree plus problems, actions, an analysis, mixed units, comparators, and flags) with 0 violations.
3. **Method assets** (`method/`).
   - Copy the prototype `reference/` and `templates/` into `method/reference/` and `method/locales/pt-BR/templates/`, and add `analysis.md` plus the `problems.csv`/`actions.csv` skeletons.
   - Write the rule fragments in `method/rules/`: `core.md`, generalized from `prototype/CLAUDE.md` per the §4.5 table plus the new rules; `profile-lay.md`; `profile-health-professional.md`; `locale-comma-decimal.md`; `git.md`; `no-git.md`; `validator.md`.
   - Write `method/locales/pt-BR/README.md` (user guide), `prompts.toml` (interview, import inbox, analysis), and `format.md` (full data format, derived from the prototype spec §4.2–4.7 and spec §4.3).
   - Acceptance: user review of the generated `AGENTS.md` text at the gate.
4. **Generator** (`src/method.rs`).
   - `generate(config) -> BTreeMap<PathBuf, Vec<u8>>` using `include_dir`, plus `Config` (serde/TOML) and `MethodManifest` (sha256 per managed file).
   - `scaffold_person(id)` returns the skeleton files.
   - Acceptance: golden-file tests for the four combinations {lay, health-professional} × {git, no-git}; deterministic output.
5. **Dev example** (`crates/hr-core/examples/scaffold.rs`).
   - Writes a full new folder to a given empty directory (managed files, `.health/` with base, manifest, and config, the first person, and the validator binary copied from `target/`) and runs validation.
   - Acceptance: an integration test scaffolds into a temp dir with 0 violations.

**Implementation notes (2026-12-12):**
- The checks keep each file's parse issues in the loaded `Table`/`Event` and emit them before the row rules, so the Go message order is unchanged; `validate(root, person)` is `load(root, person)?.violations`.
- Missing `problems.csv`, `actions.csv`, and `analyses/` are allowed (as for `lab-results.csv`), so prototype-format folders stay valid and Go parity holds. An unreadable or unparseable `.health/method.toml` is fatal (exit 2), like a newer `schema_version`.
- `generate` returns `BTreeMap<String, Vec<u8>>` keyed by slash paths (the manifest's path form) instead of `PathBuf`. The install steps 1–4 live in `method::write_new_record` so the example, the tests, and the Phase 3 wizard share them; the example adds the validator build/copy and `git init` + initial commit.
- Added `method/rules/locale-point-decimal.md` so every `number_format` value has a Number format block; `.gitignore`/`.gitattributes` are stored as `method/root/gitignore`/`gitattributes` so they do not apply to this repository. `build.rs` makes Cargo rebuild when `method/` changes.
- `.health/bin/` is git-ignored in the generated `.gitignore` (user decision 2026-12-12: the binaries are platform-specific and would add a copy to history on every update); spec §4.2 amended.
- Golden files: `crates/hr-core/tests/golden/<profile>-<git|no-git>/AGENTS.md`; rewrite with `UPDATE_GOLDEN=1 cargo test -p hr-core --test method`.

**Automated verification:** `cargo test -p hr-core` and the parity harness (unchanged prototype behavior).

**User testing:**

```powershell
cargo run -p hr-core --example scaffold -- D:\tmp\hr-teste --name Ana --profile lay --git
```

Then open the folder in Claude Desktop (Code tab), run a short interview block, ingest a fictitious report, and confirm that the agent calls `.health/bin/hr-validate.exe` and fixes what it reports. Review `AGENTS.md` for tone and correctness.

**Completion condition:** tests green; the user is satisfied with the generated rules.

**Gate:** stop and wait for authorization of Phase 3.

---

### Phase 3 — App shell, wizard, adoption, and onboarding

**Goal:** an installable dev build of the Tauri app that creates or adopts a folder, shows the first-steps screen with copy prompts, copies files into the inbox, and adds people (R1–R5, R13–R15, R17; R2 adoption preview; settings).

**Depends on:** Phase 2.

**Steps**

1. **Scaffold the app.**
   - `app/` with create-tauri-app's Svelte + TS template (Tauri v2); add `app/src-tauri` to the workspace, depending on `hr-core`.
   - Set a strict CSP; minimal capabilities (`dialog`, `opener`, `single-instance`; no fs or http plugin).
   - Acceptance: `npm run tauri dev` opens a window; `cargo tauri info` is clean.
2. **Backend core** (`src-tauri/src/`).
   - Root-confined path resolver (canonicalize and reject escapes, including symlinks); app-level state in the OS config dir (recent folders, update-check flag reserved for Phase 7); local rotating log without clinical content.
   - Acceptance: unit tests for path confinement (`..`, absolute paths, symlink escape).
3. **Install.**
   - Command `install(path, config)` per the §4.5 install sequence: git detection; `git init` plus the initial commit through the `git` executable (asking for name and email only when no identity is configured); copy the validator binary from the app's resources.
   - Bundle `hr-validate` as a Tauri sidecar/resource.
   - Acceptance: an integration test installs into a temp dir with 0 violations, with and without git.
4. **Adoption.**
   - Detect a prototype-format folder; plan migration 0→1 and the managed-file additions per spec §4.6 "Adoption (no base exists)".
   - Preview screen: a file list with action badges and a diff per file; apply with backups.
   - The minimal shared upgrade-plan types from §4.6 are implemented here and completed in Phase 5.
   - Acceptance: an integration test adopts a temp copy of `prototype/` (method files plus fixture `people/`) and asserts that pre-existing data files are byte-identical and the validation result is unchanged.
5. **Wizard UI** (Svelte).
   - Notices (blocking checkbox); create or open; sync-folder warning; person name → slug; language, country, and profile; git checkbox; summary; progress; errors.
   - Acceptance: manual checklist (spec §8, R14/R15).
6. **First steps and shell.**
   - Recent-folders picker; person selector; "Abrir pasta"; the agent guide (pt-BR, Claude Desktop Code tab as primary); copy-prompt buttons filled from `prompts.toml`; "Sobre" with the notices; permanent footer disclaimer.
   - Add a person: skeleton plus regenerated `AGENTS.md` through the plan (auto-apply when unedited, preview otherwise).
   - Settings: profile change through the plan.
   - Acceptance: manual checklist.
7. **Inbox drop.**
   - Drag-and-drop into the window, plus a "Adicionar à inbox" picker. The backend streams the copy into `inbox/` with a ` (2)` suffix on collision. Per-file result toast.
   - Acceptance: a test asserts the source is unchanged, the copy is identical, and the suffix is applied.
8. **Read-only mode.** A newer `schema_version` shows the banner and disables install, upgrade, and inbox actions (R10). Acceptance: integration test.

**Automated verification:** `cargo test --workspace`; `npm run check` (svelte-check) in `app/`; the parity harness.

**User testing (Windows; Linux if a host is available):**

1. Install a new folder with each profile.
2. Adopt a **copy** of the user's own record folder (the user does this; the agent does not open it), then inspect the preview and confirm data files are untouched with `git status`/`git diff` in that copy.
3. Use the copy-prompt buttons with Claude Desktop.
4. Drop PDFs into the window.

**Completion condition:** checklist passes; tests green.

**Gate:** stop and wait for authorization of Phase 4.

---

### Phase 4 — Dashboard

**Goal:** the read-only, live dashboard (R7, R11, R12).

**Depends on:** Phase 3.

**Steps**

1. **Data commands.** `load_person(id)` returns the serialized model plus violations; `read_document(rel_path)` returns raw Markdown; `open_attachment(rel_path)` validates the path and calls the opener. Acceptance: backend tests on the v1 fixture.
2. **Watcher.**
   - `notify` + debouncer (500 ms) on the root, ignoring `.git/` and `.health/backups/`; maps the changed path to a person (or all people, for `reference/` and `.health/`); emits `record-changed`.
   - The UI reloads the affected view.
   - Acceptance: a test edits a CSV in a temp folder and observes the event within 2 s.
3. **Overview page.** Open actions (sorting rule and origin badges), problems with `active`/`monitoring` status, latest analysis plus history, validation panel, inbox count, and the five most recent timeline entries. Acceptance: manual checklist on the v1 fixture.
4. **Labs page.**
   - Panels from the reference table; an ECharts chart per analyte with stepped per-row reference band, threshold line for one-sided bounds, flag-colored markers from the CSV only, hollow markers for comparators, and the main-unit and conversion rules from §4.7.
   - A verbatim table below each chart.
   - Acceptance: unit tests for the series-building function (unit selection, conversion use, comparator parsing, qualitative exclusion) in TS or Rust; manual check.
5. **Measurements page.** Per-metric charts, with blood pressure combined; the table shows context and source.
6. **Timeline and document viewer.**
   - Merge event files with `timeline.md` lines (deduplicated by link target).
   - Render Markdown with `marked` + `dompurify` and no remote resources; relative links open in-app and external links open in the system browser; attachments open through `open_attachment`.
   - AI banner on `type: analysis` documents.
   - Acceptance: manual check; a test for timeline deduplication.
7. **Performance check.** Measure a full person reload on the v1 fixture scaled to roughly 500 lab rows and 100 events (a generated test tree); it must take under 200 ms in a release build. Acceptance: a timing test (ignored by default) with the result reported at the gate.

**Automated verification:** `cargo test --workspace`; `npm run check`; the parity harness.

**User testing:**

1. Open the scaffolded test folder and the adopted copy of the user's folder (the user runs this).
2. Let the agent import a fictitious report while the dashboard is open and watch it update.
3. Check the charts against the CSV values.

**Completion condition:** checklist passes; the user approves the dashboard.

**Gate:** stop and wait for authorization of Phase 5.

---

### Phase 5 — Upgrade flow

**Goal:** the full §4.6 upgrade between app versions and config changes (R9, R10).

**Depends on:** Phases 3 and 4.

**Steps**

1. **Plan computation** in `hr-core` (`src/upgrade.rs`).
   - Every row of the §4.6 table, using `diffy` for the 3-way merge.
   - The reference CSV merge by id (unchanged rows take new, user rows kept, no deletions, row diff).
   - The deleted-file record in the manifest; the validator binary always replaced; migration hooks keyed by `schema_version`.
   - Acceptance: one unit test per table row plus the CSV merge cases.
2. **Apply.**
   - Recompute and abort when any planned file hash changed since the preview.
   - Back up to `.health/backups/<timestamp>/`; write; update base and manifest (`method.toml` last); validate; commit only the changed paths when git is enabled; a git failure only produces a warning.
   - Acceptance: integration tests for the happy path, the hash-changed abort, the interrupted-apply recovery (kill after writes, before the manifest), and the git and no-git variants.
3. **UI.** Upgrade banner when opening an older folder; preview with per-file choices (keep mine / take new / keep both → `.new`) and side-by-side diffs; Cancel leaves everything untouched. Acceptance: manual check.
4. **Two-build test procedure.** A script or documented steps to build version N and N+1 with a changed rule fragment, template, and reference row. Acceptance: the user runs it at the gate.

**Automated verification:** `cargo test --workspace`; `npm run check`; the parity harness.

**User testing:**

1. Install with build N.
2. Edit `AGENTS.md`, one template, and one reference row.
3. Open with build N+1.
4. Review the preview, apply it, and confirm the edits survived and the backups exist.

**Completion condition:** all §4.6 behaviors are observed; tests green.

**Gate:** stop and wait for authorization of Phase 6.

---

### Phase 6 — Packaging and Linux verification

**Goal:** installable artifacts and the platform matrix (R18), plus Linux parity (R6 Linux part).

**Depends on:** Phase 5.

**Steps**

1. **Windows.** NSIS bundle, per-user install, WebView2 bootstrapper, sidecar `hr-validate.exe`, product name placeholder from the repository name. Acceptance: install, launch, uninstall on Windows 11; the SmartScreen prompt is documented in the README.
2. **Linux build in CI.** Extend CI (or add `build.yml`) to build the AppImage and `.deb` (with the sidecar `hr-validate`) on `ubuntu-latest`, run an `xvfb-run` launch smoke test, and upload them as workflow artifacts. Build the Windows NSIS installer there too.
   - Acceptance: CI is green; artifacts are downloadable with `gh run download`.
3. **Omarchy test.** The user downloads the Linux artifacts and installs and launches them on Omarchy. The Wayland/NVIDIA workaround is documented if needed.
4. **Cross-OS folder.** Open a folder created on Windows from Linux (copy or shared drive) and confirm that `hr-validate` for Linux is added and no other managed file changes.
5. **Privacy check.** Run with no updater present (Phase 7 not done) and confirm zero network connections (Windows: Resource Monitor/Wireshark; Linux: `ss -tp`). Acceptance: the R16 first half holds.
6. **Docs.** Update the repository `README.md` with build instructions and status.

**User testing:** install the artifacts on the user's machines and repeat the Phase 3 and 4 checklists on Linux.

**Completion condition:** the matrix passes. The user decides whether to retire the Go validator (if yes, move the fixtures into `crates/hr-core/tests/fixtures/`, delete `prototype/tools/validate` and `prototype/go.mod`, and drop the parity harness or keep it as history, per the user's choice).

**Gate:** stop. Phase 7 requires explicit authorization.

---

### Phase 7 — Updater and release pipeline (blocked)

**Needs from the user:** the updater key pair (generated and kept by the user) and an explicit request to create each release. The legal review (§4.9) is recommended before announcing public distribution.

**Steps (once unblocked)**

1. The user generates the Tauri updater key pair (`cargo tauri signer generate`) and stores the private key offline. The public key goes into `tauri.conf.json`.
2. Add the `updater` plugin with endpoint `https://github.com/<owner>/<repo>/releases/latest/download/latest.json` and `createUpdaterArtifacts: true`. Startup check at most every 24 h, on by default, with a toggle in settings and the notice text; asks before downloading; `.deb` installs show a "nova versão" link instead of updating in place. The check fails quietly offline.
3. GitHub Actions workflow with `tauri-action` for Windows and Linux, producing installers, `.sig` files, and `latest.json` on a release; signing secrets set by the user.
4. Acceptance: release two versions and observe detection, signature verification, and install on Windows NSIS and Linux AppImage. A traffic capture shows only GitHub hosts (R16 second half, R19).

**Gate:** final v1 acceptance by the user.

## Test plan (summary)

| Check | Command or method | Expected |
|-------|-------------------|----------|
| Unit and integration | `cargo test --workspace` | green |
| Go reference | `cd prototype; go test ./...` | green (until retired) |
| Parity | `cargo test -p hr-core --test parity -- --ignored` | zero diffs (Windows in Phase 1, Linux in Phase 6) |
| Frontend types | `npm run check` in `app/` | no errors |
| Generated rules | golden tests + user review | match the approved text |
| Upgrade semantics | unit tests per §4.6 row + two-build manual test | edits preserved, backups present |
| Watcher | event test | reload within 2 s |
| Privacy | traffic capture | none (updater off or absent); GitHub only (updater on) |
| Platforms | manual install matrix | Windows 11, Ubuntu LTS, Omarchy |

## Risks and safeguards

- **Subtle parity gaps** (CSV strictness, float parsing, line numbers, tie order): the extra corpus targets each trap, and Go remains the reference until the user retires it.
- **Generated rules regress the agent's behavior:** golden tests freeze the text; the user test with a real agent happens in Phase 2 before any UI is built.
- **Upgrade data loss:** backups before every write, a hash re-check before apply, manifest written last, no deletions of data, and `.new` files instead of overwriting on conflict.
- **Accidental exposure of the user's real data:** the agent never opens `D:\Projetos\tjm-health\people\`; adoption tests use fixtures; the user runs the real-folder checks.
- **Linux WebKitGTK rendering on Wayland/NVIDIA:** tested on Omarchy in Phase 6, with the documented workaround.
- **Updater key loss:** user-held offline key with a backup, documented in Phase 7.
