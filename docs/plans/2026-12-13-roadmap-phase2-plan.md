# Roadmap Phase 2 — Implementation Plan

Spec: [`docs/specs/2026-12-13-roadmap-phase2-design.md`](../specs/2026-12-13-roadmap-phase2-design.md) (approved 2026-12-13; §10 amendments approved 2026-12-13). Requirement ids (R1–R14) refer to its §3.

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-13; §10 amendments approved 2026-12-13. Plan written 2026-12-13. Phase 2A authorized 2026-12-13 ("Implementar 2A aqui"); Phase 2B authorized 2026-12-13 ("Commit, siga para o próximo passo. Vamos testar tudo no fim da fase 2"): the user tests every sub-phase together at the end of Phase 2, so the per-sub-phase gates become checkpoints. Phase 2C authorized 2026-12-14 ("Pode seguir"); Phase 2D authorized 2026-12-14 ("Commit e siga para 2D"). |
| Authorized phase | 2D |
| Completed phases | 2A implemented and committed 2026-12-13; 2B implemented and committed 2026-12-13 (`20fb244`); 2C implemented and committed 2026-12-14 (`66c116c`); 2D implemented and committed 2026-12-14 (`ead8aeb`). Phase 2 validated by the user 2026-12-14 ("Testei tudo aqui, ficou bom"), after an agent-driven dev-build run of 2D tests 1 and 3–5 (drag and drop not simulated; the "Novo" badge was checked in the app state rather than in a real record). Phase 1 ends at `dc466ac` on `feat/roadmap` (pushed; not on `main`). |
| Verification status | 2A: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check` (0 errors, 0 warnings), `npm run build` passed. 2A.1 confirmed statically, not at runtime: `core:default` in `capabilities/default.json` includes `core:path:default`, which allows `resolve_directory` (the command behind `documentDir()`); no capability changed. User tests: covered by the Phase 2 validation. Implementation notes: the id is shown on the summary step in the create flow (`PersonForm` with `withId={false}`) and under "Opções avançadas" in "+ Pessoa"; the advanced panel opens by itself when the id is invalid; the git identity is checked on entering the summary, and the default stops applying once the user touches the checkbox; the tip text shows under the label, not under the input; "+ Pessoa" shows the form in place of the tab content. 2B: the same five checks passed; the golden diff is the one new `## Interview` sentence; new unit tests `dashboard::tests::onboarding_progress` and the extended `appstate` round-trip/v0.1.1 tests. User tests: covered by the Phase 2 validation (2B.7, the agent test, is qualitative). Implementation notes: `Onboarding.svelte` is rendered by `Shell` above `FirstSteps` (keyed by person), not inside it; the grouped catalog already lists only start/routine/maintenance, so `FirstSteps` needed no change; the auto-open fires once per person per record open (the first data load for that person); only the medications block prompt has a "Antes:" note; `has_analysis` ignores every dot file, not only `.gitkeep`; "Prontuário inicial pronto" shows when the last step completes while the checklist is mounted, and afterwards the checklist is a collapsed one-line summary with "Ver os passos". 2C: the same five checks passed; the golden diff is the one new imaging-naming sentence in `## Ingesting a report` step 3; new unit tests `dashboard::tests::imaging_slug_and_conclusion` and `imaging_order_and_previous`. User tests: covered by the Phase 2 validation. Implementation notes: the conclusion heading is matched at any heading level, case-insensitively; `_` inside a word is kept when emphasis is stripped; a stem without a `YYYY-MM-DD_` prefix is used whole as the exam; the comparison state lives in `Shell` (so opening a link from it and going back returns to the comparison) and is ignored once its newer report is not in the current person's list; the "Imagem" tab uses the wide layout only while comparing. 2D: the same five checks passed; new tests `demo_record_validates_clean` (hr-core: the demo person validates with zero violations, generation omits `demo/`, unknown language refused) and `demo::tests::{prefix_matching, cleanup_removes_only_demo_folders, create_and_remove}`; `capabilities/default.json`, `tauri.conf.json`, and the Cargo dependency lists unchanged. User tests: confirmed by the user. Implementation notes: the demo folder is `<temp>/tjm-health-demo-<pid>-<nanos hex>` (std only); a refused write answers "a demonstração é somente leitura"; `record_info` in the demo also reports `read_only` with no reason and no upgrade, and skips the backup date and stored onboarding; `mark_prompt_seen` is a no-op in the demo on the backend as well as skipped in `CopyPrompt`; opening another record over the demo (`set_root`) also deletes the demo folder; startup cleanup runs in the Tauri `setup` hook, after the single-instance plugin has exited a second launch, and removes only directories (never files or symlinks) named `tjm-health-demo-*` directly under the temp dir; the Settings backup button is disabled in the demo, and the read-only state already disables the profile/git options, the inbox copy, drag and drop, and hides "+ Pessoa"; in the demo onboarding step 1 shows done and its checkbox and "Dispensar" are not offered. |
| Blockers | None. |
| Next action | Phase 2 complete. Next: the user decides on merging `feat/roadmap`, a release, or the next roadmap phase. Commit only when the user asks; a release (version bump, tag, publish) is a separate explicit request. |

## Goal

Ship roadmap Phase 2 as four gated sub-phases: 2A a 4-step create flow with tips, a shared person form, and "+ Pessoa" in the header; 2B a per-person onboarding checklist with 5 interview block prompts and progress read from the files; 2C an "Imagem" tab with conclusion excerpts and side-by-side comparison; 2D a read-only demo record in the OS temp dir.

## Out of scope (spec §2)

Data format, `schema_version`, or validator changes; English demo data or UI; editing or deleting a person; renaming or moving the record; hover tooltips; a `METHOD_VERSION` bump (spec §10.6); releases, tags, commits, and pushes unless the user asks.

## Prerequisites

- `feat/roadmap` at or after `dc466ac`; toolchain as in the base plan (`cargo`, Node, `npm ci` in `app/`).
- Test records are scaffolded under `target/` with `cargo run -q -p hr-core --example scaffold -- <dir> --name Ana --id ana` and deleted afterwards. The user's real record is never opened, read, or copied.

## Decision authority

- **Resolved (spec §9, §10):** 4-step create flow with "Opções avançadas" on the summary step; git default rule (R3); interview as 5 block prompts shown only in the checklist; demo person `demo` "Ana Demonstração" under `method/demo/pt-BR/`; demo writes refused in the backend; imaging comparison by filename slug; auto-open replaces the "no data" rule; no method version bump.
- **Delegated to the implementer:** catalog key names, component and helper names, CSS, exact pt-BR wording of new texts (same tone as today), the fictitious demo content, test file layout, the sub-phase commit split.
- **Needs renewed approval:** any new Tauri capability, plugin, or dependency (R14; including if `documentDir()` needs a permission), any data-format or validator change, scope changes, changing the alert order beyond spec §4.4, a method version bump.

## Phase 2A — Create flow, tips, person form, add person

**Goal:** R1–R4, R9 (the new person opens on "Primeiros passos"; the checklist arrives in 2B).

### 2A.1 Confirm `documentDir()` (spike, no commit)
- In the dev build, call `documentDir()` from `@tauri-apps/api/path` in `CreateWizard`.
- Acceptance: returns the Documents path with `capabilities/default.json` unchanged. If it is refused, **stop and ask** (fallback per spec §9: no pre-filled parent).

### 2A.2 `Tip` and `PersonForm`
- Files: create `app/src/lib/components/Tip.svelte`, `app/src/lib/components/PersonForm.svelte`; modify `app/src/lib/i18n/pt-BR.ts`.
- `Tip`: "?" button with `aria-expanded` and `aria-controls`, toggles a muted paragraph (`tip.*` keys); native button, so Enter/Space work.
- `PersonForm`: name (with tip), "Opções avançadas" `<details>` with the id (tip; auto from `api.suggestId` until edited; `^[a-z0-9-]+$`), bindable `name`, `id`, and a `valid` flag.
- Acceptance: `npm run check`.

### 2A.3 Create wizard in 4 steps
- Files: `app/src/lib/components/CreateWizard.svelte`, `app/src/lib/i18n/pt-BR.ts`.
- Step 1 "Onde guardar": parent pre-filled from `documentDir()` (then `check()`), "Escolher outro local…", folder name, computed path, tree preview (`<pasta>/`, `people/<id>/`, `inbox/`, `AGENTS.md`; id from step 2 or a placeholder), sync warning with tip, adopt/open/other messages as today.
- Step 2 "Pessoa": `PersonForm`. Step 3 "Perfil": two radio cards with one-line explanations and the lay-rule tip; language/country selects removed. Step 4 "Resumo": choices, "Opções avançadas" with the git checkbox (default `gitAvailable && !identityMissing`, identity checked on entering the step via `api.gitIdentityMissing(parent)`) and `IdentityFields` only when git is on and identity is missing.
- Step counter "Passo n de 4"; remove unused catalog keys (`create.language*`, `create.country*`, `create.history`, …) so `npm run check` stays the guard.
- After install keep the report view for now (R5 lands in 2B).
- Acceptance: `npm run check`, `npm run build`.

### 2A.4 Shared plan runner and "+ Pessoa"
- Files: create `app/src/lib/plan.svelte.ts`; modify `Settings.svelte`, `Shell.svelte`, `pt-BR.ts`.
- `runPlan(make)`: plan → automatic apply or pending `PlanView`, with `apply`, `cancel`, `busy`, `error`, `report` state; `Settings` uses it for profile/git and loses the add-person block.
- Shell header: "+ Pessoa" button next to the selector (shown with one or more people; hidden when `info.read_only`); opens a panel with `PersonForm` → `api.planAddPerson` via `runPlan` → `PlanPreview` when not automatic. On success: `refresh()`, select the new id, `go("start")`.
- Acceptance: `npm run check`, `npm run build`; existing `ops` add-person tests pass.

### Phase 2A verification
- Automated: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm run build`.
- **User testing** (`npm run tauri dev` in `app/`):
  1. Home → Criar: step 1 shows Documents and the tree; "Escolher outro local…" works; a folder inside OneDrive shows the sync warning.
  2. Every listed field (R4) shows "?" and toggles with click and with Tab + Enter/Space.
  3. Create with only location, name, and profile → record installed; the summary's "Opções avançadas" shows id (from the name), git default per R3.
  4. On a machine (or `GIT_CONFIG_GLOBAL` pointing to an empty file) without git identity: git starts off; turning it on shows the identity fields.
  5. In a record: "+ Pessoa" → "Bruno" → selector shows Bruno selected, "Primeiros passos" open. Settings no longer has the add-person form; profile/git change still previews and applies.
- Completion condition: user confirms 1–5.
- **Gate:** report and stop. Phase 2B needs explicit authorization.

## Phase 2B — Onboarding checklist

**Goal:** R5–R8. **Depends on:** 2A.

### 2B.1 Agent rule and block prompts
- Files: `method/rules/core.md`, golden `AGENTS.md` files, `method/locales/pt-BR/prompts.toml`, `crates/hr-core/tests/method.rs`.
- `## Interview` gains one sentence: when asked for a single block, do only that block (then the usual summary and **Saving changes**).
- Add `interview_personal`, `interview_history`, `interview_family`, `interview_medications`, `interview_habits` (group `interview`, sections `["Interview"]`), after the existing entries; update the file's group comment and the group test.
- Regenerate goldens (`UPDATE_GOLDEN=1 cargo test -p hr-core --test method agents_md_golden`) and review the diff: only the new sentence.
- Acceptance: `cargo test -p hr-core` green.

### 2B.2 Onboarding data
- Files: `app/src-tauri/src/dashboard.rs`.
- `PersonData.onboarding: Onboarding { blocks: BTreeMap<String, bool> /* block key → done */, has_exams, has_analysis }`. Block → files map per spec §4.2; a file is done when it differs from `templates/person/<file>` after normalizing CRLF and trailing whitespace; missing template → done when the person file exists and is non-empty. `has_exams`: a `lab-results.csv` data row or any document under `exams/`; `has_analysis`: any file in `analyses/` except `.gitkeep`. Reads stay under the record root.
- Unit tests: skeleton equal / different / CRLF-only difference / missing template; exams; analysis.
- Acceptance: `cargo test -p tjm-health-app` (the app crate) green.

### 2B.3 Onboarding state and command
- Files: `app/src-tauri/src/appstate.rs`, `commands.rs`, `ops.rs` (`RecordInfo`), `lib.rs`, `app/src/lib/api.ts`.
- `AppState.onboarding: BTreeMap<root, BTreeMap<person, OnboardingState { agent_done, dismissed }>>` (serde default; root key = the canonical root, as `backup_key`). Command `set_onboarding(person, agent_done?, dismissed?)`. `RecordInfo.onboarding` filled like `last_backup`. Round-trip and v0.1.1-state tests.
- Acceptance: `cargo test --workspace` green; `npm run check`.

### 2B.4 Checklist UI and auto-open
- Files: create `app/src/lib/components/Onboarding.svelte`; modify `FirstSteps.svelte`, `Shell.svelte`, `CreateWizard.svelte`, `app/src/routes/+page.svelte`, `pt-BR.ts`.
- Checklist above the guide and catalog: 4 steps with status; step 1 guide + "Abrir pasta" + "Feito"; step 2 the 5 block prompts with done marks and badges (`CopyPrompt`); step 3 link to the Inbox tab + `import_inbox`; step 4 `analysis`. "Dispensar" at the top; on completion a one-time "Prontuário inicial pronto" then a one-line summary that expands.
- The grouped catalog excludes group `interview`; `promptsPending` ignores it.
- Shell: replace the "no data" rule; open "start" on record open and on person change when not complete and not dismissed.
- Create flow: clean report (no warnings, no violations) → `onopen(path)` directly; otherwise report then open.
- Acceptance: `npm run check`, `npm run build`.

### Phase 2B verification
- Automated: full suite as in 2A.
- **User testing:**
  1. Create a record → opens on "Primeiros passos" with the checklist; only step 1 can be ticked.
  2. Edit `people/<id>/02-past-history.md` → that block shows done within a second.
  3. Add a lab row or an `exams/` document → step 3 done; add a file to `analyses/` → step 4 done.
  4. "Dispensar" → reopen the record → opens on Visão geral; the tab is still there.
  5. Complete all steps → "Prontuário inicial pronto" once, then the one-line summary.
  6. An existing record with all prompts copied → no tab dot from the new block prompts.
  7. Paste one block prompt into the agent on a test record → it does only that block (qualitative).
- Completion condition: user confirms 1–7.
- **Gate:** report and stop. Phase 2C needs explicit authorization.

## Phase 2C — Imaging tab

**Goal:** R12–R13. **Depends on:** 1A (catalog) only; independent of 2A/2B.

### 2C.1 Agent rule
- Files: `method/rules/core.md`, golden `AGENTS.md` files.
- `## Ingesting a report` gains the imaging file-naming sentence (spec §4.5). Regenerate and review goldens.
- Acceptance: `cargo test -p hr-core` green.

### 2C.2 Imaging data
- Files: `app/src-tauri/src/dashboard.rs`.
- `PersonData.imaging: Vec<ImagingItem { date, title, path, attachments, exam, conclusion, previous }>` from events under `exams/imaging/*.md`: `exam` = lower-cased stem after `YYYY-MM-DD_`; `conclusion` from the `## Conclusão` section (blockquote markers and `*`/`_` emphasis stripped, one paragraph, ≤300 chars on a word boundary with "…", empty for `—`); `previous` = newest earlier item with the same `exam` (same date → by path). Newest first.
- Unit tests: slug, conclusion extraction/truncation/empty, `previous` chain, same-date order.
- Acceptance: `cargo test --workspace` green.

### 2C.3 Imaging UI
- Files: create `app/src/lib/components/Imaging.svelte`, `CompareView.svelte`; modify `Shell.svelte`, `api.ts`, `pt-BR.ts`.
- Tab "Imagem" between "Exames" and "Medidas": list (date, title, excerpt, attachments, "Abrir laudo", "Comparar com <data>"), exam filter when ≥2 exams, empty state. `CompareView`: both documents via `readDocument` and `Markdown`, newer left, stacked below 900 px, "Voltar".
- Acceptance: `npm run check`, `npm run build`.

### Phase 2C verification
- Automated: full suite.
- **User testing:** scaffold record with two `*_us-abdomen.md` reports and one other exam:
  1. Tab lists 3 reports newest first with conclusion excerpts and attachment links.
  2. Newer `us-abdomen` offers "Comparar com <data>"; the view shows both, newer left; narrow window stacks them.
  3. Filter by exam works; a report without "Conclusão" shows no excerpt.
- Completion condition: user confirms 1–3.
- **Gate:** report and stop. Phase 2D needs explicit authorization.

## Phase 2D — Demo mode

**Goal:** R10–R11, R14. **Depends on:** 2B (onboarding in demo), 2C (imaging content).

### 2D.1 Demo data
- Files: create `method/demo/pt-BR/people/demo/**`; modify `crates/hr-core/src/method.rs` (`demo_person(language) -> Files`), `crates/hr-core/tests/method.rs`.
- Content per spec §4.4 and §10.3 (filled 00–07, labs on ≥3 dates with abnormal values, measurements, a visit, two `us-abdomen` reports, an analysis, open actions with one `due` 2026-01, a problem and a finding, tiny placeholder PDFs). Fictitious only.
- Test: write a new record into a temp dir, copy the demo person, `hr_core` validation → zero violations; generation does not install `demo/`.
- Acceptance: `cargo test -p hr-core` green.

### 2D.2 Open, guard, close, cleanup
- Files: `app/src-tauri/src/commands.rs`, `ops.rs` (`RecordInfo.demo`), `lib.rs`, a small `demo.rs` module; `api.ts`.
- `open_demo`: create `<temp>/tjm-health-demo-<random>/`, `write_new_record` (pt-BR, lay, git off, `demo`/"Ana Demonstração", bundled validator), copy the demo person, set root with `Session.demo = true`; no `remember`. On failure remove the folder.
- Write commands refuse while `demo` (spec §10.4). `close_record` deletes the demo folder. Startup removes `tjm-health-demo-*` dirs directly under the temp dir. Unit test for prefix matching and that nothing else is removed.
- Acceptance: `cargo test --workspace` green.

### 2D.3 Demo UI
- Files: `Home.svelte`, `+page.svelte`, `Shell.svelte`, `alerts.svelte.ts`, `CopyPrompt.svelte`, `Onboarding.svelte`, `pt-BR.ts`.
- Home: "Ver demonstração". Alert `demo` (info, not dismissible, "Criar meu registro" → close demo, open the create wizard); `ORDER` gains `demo` after `read-only`; read-only alert and backup alert suppressed in demo; "+ Pessoa", copy-to-inbox, settings, backup, and upgrade disabled; onboarding per spec §10.3; `CopyPrompt` skips `mark_prompt_seen` in demo.
- Acceptance: `npm run check`, `npm run build`; `capabilities/default.json`, `tauri.conf.json`, and `Cargo.toml` dependency lists unchanged.

### Phase 2D verification
- Automated: full suite.
- **User testing:**
  1. Home → "Ver demonstração": charts, timeline, imaging with comparison, an analysis, an overdue action; demo alert on top; no upgrade or backup alert; does not open on "Primeiros passos".
  2. Drag a file, Settings save, backup, "+ Pessoa": all disabled or refused.
  3. Copy a prompt in the demo → text copied; its "Novo" badge in a real record unchanged.
  4. "Criar meu registro" → demo closed, wizard open; the temp folder is gone; recent list unchanged.
  5. Open the demo, kill the app process, restart → the leftover `tjm-health-demo-*` folder is removed.
- Completion condition: user confirms 1–5.
- **Gate:** report and stop. Release (version bump, tag, publish) is a separate explicit request.

## Test plan (summary)

| Command | Expected |
|---------|----------|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | green, including new `dashboard` onboarding/imaging, `appstate`, demo, and `hr-core` method tests |
| `npm run check` (in `app/`) | 0 errors |
| `npm run build` (in `app/`) | succeeds |
| CI on push (when the user pushes) | green on windows-latest and ubuntu-latest |

## Risks and safeguards

- **`documentDir()` needs a permission.** Safeguard: 2A.1 spike; stop and ask.
- **Skeleton comparison flips on whitespace.** Safeguard: normalization and a CRLF unit test.
- **Demo cleanup deletes the wrong folder.** Safeguard: fixed prefix, only direct children of the temp dir, unit test.
- **A UI control misses demo mode.** Safeguard: backend refusal of every write command.
- **Golden churn hides an unintended rule change.** Safeguard: line-by-line golden review in 2B.1 and 2C.1.
- **Existing records miss the new `AGENTS.md` sentences.** Accepted (spec §10.6): they arrive through the "settings changed" regeneration; the block prompts work without them.
