# Simpler Navigation and Agent Skills — Implementation Plan

- Spec: [`docs/specs/2026-12-25-simpler-navigation-and-agent-skills-design.md`](../specs/2026-12-25-simpler-navigation-and-agent-skills-design.md) (approved 2026-12-25)
- Date: 2026-12-25
- Branch: `feat/simpler-navigation-and-skills` in the main checkout (no worktree, by the user's choice)

## Execution state

| Field | Value |
|-------|-------|
| Approval | Mockup approved ("Aprovado, mas vamos fazer em uma branch"); spec approved ("o resto aprovado", "Confirmo"), both 2026-12-25. Review corrections approved and implementation authorized the same day ("aprovo, comece e testo tudo no final"). |
| Authorized phase | Phases 1 and 2, phase by phase. Phase 2 was authorized on 2026-12-26: "Inicie a fase 2, depois testamos". |
| Completed phases | Phases 1 and 2 implemented (2026-12-26); validated by the user in `tauri dev` on Windows (2026-12-26): "O resto parece muito bom", then, after the kind filter they asked for in Recomendações was added, "Está tudo funcional". |
| Verification status | Phase 1, on the final code (Linux): `cargo fmt --all --check`, clippy with `-D warnings`, `cargo test --workspace` (one ignored test), `npm run check` (0/0) and `npm run build` pass. R4: all nine skills compared with the 0.6.0 rules. Manual upgrade of 0.6.0 copies (pt-BR, en, and one with a user-added section, which merged and kept it) passed. Agent protocol: Claude Code passed every case; Grok passed all but two, which its headless mode did not let finish (see "Agent protocol results"). Not run: Codex, `scripts/upgrade-test.ps1` (Windows). Phase 2, on the final code (Linux): the same check set passes; a throwaway script checked the next-step and action selection (30/30); every screen and next-step state was checked in a browser with the built frontend and simulated app commands over fictitious records, in part of the language, theme and width combinations (pt-BR light, en dark, 700 px). `tauri dev` opened the window without errors, but no screen was exercised in it. Not recorded as exercised in the real app: file drop, clipboard, printing. With the Recomendações filter, on Windows (2026-12-26): the full check set passes, and the filter was checked in a browser with fictitious data. |
| Blockers | None. |
| Next action | `2f49a24` (person-switch guard, local due dates) was merged into the branch and the user tested the result ("Testei, abra o PR"). Merged into `main` through PR 3 on 2026-12-26 after CI passed ("se o CI passar, faça o merge e vamos preparar o release"). Next: the user tests the 0.7.0 draft installer and the upgrade of a copy of a 0.6.0 record, then authorizes publishing. |

## Goal

Phase 1: a record's agent follows short requests by reading per-task skill files listed in `AGENTS.md`, in pt-BR and en records, and existing records get them through the upgrade preview (spec R1–R12). Phase 2: seven navigation entries and an Início screen that answers "what do I do now?" (R13–R21).

## Out of scope

Per-agent skill copies or slash menus; launching an agent; schema changes; changes in the meaning of clinical rules; new dependencies, capabilities or write paths; a frontend unit-test runner; removing retired files from records; release, version bump beyond aligning `hr-core` to 0.6.0, and merge, unless the user asks.

## Prerequisites

1. `cd app && npm ci && npm run build` before `cargo test --workspace` (the app embeds the frontend).
2. Before any change, run the full check set (below) once and record the baseline.
3. Before step 1.1, save a v0.6.0-shaped record outside the repository: generate the demo and a new record from the current code, for the manual upgrade test. `git show main:…` golden files give the same base for automated tests.
4. Rebuild the validator with `node app/scripts/sidecar.mjs` before `tauri dev` tests.

**Check set**: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cd app && npm run check && npm run build`; `cargo test --workspace`.

## Decision authority

- **Resolved (spec):** the nine skill names and paths; English instructions with requests in the record language; what stays in `AGENTS.md`; the 11 requests; the Início states and their order; the seven tabs; where today's content goes; removal of badges and tiles; `hr-core` version = app version.
- **Delegated:** wording of skill text beyond the moved paragraphs, of hints and of UI strings; component, helper and i18n key names; spacing and styling with existing tokens; test names.
- **Needs renewed approval:** a change in the meaning of a rule in Quality, Privacy, Urgent findings, Evidence or Who the user is, other than the copied red-flag check; a different set of skills or tabs; a new dependency or capability; any app write into `people/**`; accepting a failed agent-protocol case.

## Phase 1 — Skills and short requests (R1–R12)

Goal: everything about the agent flow works; the app keeps its current screens.

### 1.1 Method version (R10)

- Files: `crates/hr-core/Cargo.toml`, `app/src-tauri/Cargo.toml` (the `hr-core` dependency), `Cargo.lock`, `scripts/upgrade-test.ps1`, `README.md` and `AGENTS.md` (release steps).
- Set `hr-core` to `0.6.0`. The upgrade script writes a fixed "next" version: make it derive one from the current version.
- Tests: in `app/src-tauri/tests/ops.rs`, `METHOD_VERSION` equals the version in `tauri.conf.json`, `app/src-tauri/Cargo.toml` and `app/package.json`. In `crates/hr-core/tests/upgrade.rs`, a folder stamped `0.1.0` is offered an upgrade with `from != to`.
- Acceptance: R10.

### 1.2 Request catalog (R7, R8)

- Files: `method/locales/{pt-BR,en}/prompts.toml`, `crates/hr-core/src/method.rs`, `app/src-tauri/src/{ops,commands,lib,appstate}.rs`, `app/src/lib/api.ts`.
- Entries become `key`, `skill`, `text`, `hint` (spec §4.3 table). `Prompt` has the same four fields. Remove `prompt_hash`, `PromptView`, `mark_prompt_seen` and `AppState.seen_prompts`.
- `method::prompts(language, person_name: Option<&str>)`: `None` gives the plain text, `Some` appends ` (<name>)`. `ops::prompts` passes the name only when `plan::person_dirs` (the list behind `RecordInfo.people`) has more than one entry, so it takes the record root.
- Tests: replace `prompts_are_filled_in`, `prompt_hash_ignores_person_and_tracks_wording` and `prompt_sections_exist_in_agents_md` with: same keys and skills in both locales; at most 60 characters; one-person and two-person text, the second person also as a hand-made folder absent from the config. Adjust `ops.rs:307,344`. In `appstate.rs`, a state file that contains `seen_prompts` still loads with its other values.
- Acceptance: R7 (skill coverage completes in 1.3), R8.

### 1.3 Skill files and index (R1–R6, R8a)

- Files: new `method/skills/<name>.md` (nine), `method/rules/core.md`, `method/rules/validator.md`, `crates/hr-core/src/method.rs`, `crates/hr-core/tests/method.rs`, golden folders.
- Extract the placeholder list from `agents_md` into one helper used by the rules and the skills. Two additions come from the catalog: `{{requests}}` in a skill description, and `{{requests_<skill with underscores>}}` in each index row.
- A `description` is a double-quoted YAML scalar on one line, with inner quotes escaped. A single-quoted scalar would break on "let's". Only `{{requests}}` is escaped; the index rows are plain Markdown.
- Insert `.agents/skills/<name>/SKILL.md` in `generate`. Skills are assets under `method/skills/`, so `english_locale` (same files per locale) is unaffected.
- Move the text by the table below. A reference to another skill is written as its path (`.agents/skills/analyze/SKILL.md`), not in bold.
- Tests, over every variant and both languages: R1 paths, frontmatter and placeholders; R2 index equals files; R3 size, kept headings and absent moved headings; R5 as specified (explicit section list, heading prefix), and every skill path mentioned resolves; R6 product names, case-sensitive; R8a request language and the language line. Golden comparison covers the new files; regenerate with `UPDATE_GOLDEN=1` and read the diff.
- Acceptance: R1–R6, R7, R8a (language change in 1.4).

**Where each paragraph goes (R4).** Line numbers are those of `method/rules/core.md` at `cfdc04f`.

| Source | Lines | Destination |
|--------|-------|-------------|
| Ingesting: intro and steps 1–7 | 43–57 | `import-exams`, unchanged |
| Interview: block order, reading first, per-block writing | 59–61 | `interview`; "as in **Recording measurements**" becomes the path of `record-visit-or-measurements` |
| Interview: single block | 63 | `interview` |
| Interview: resume | 65 | `interview`, now the default when no block is named |
| Recording a visit: intro and steps 1–4 | 67–74 | `record-visit-or-measurements`, section "Recording a visit"; the reference to ingesting steps 1–2 becomes the path of `import-exams` |
| Recording measurements: steps 1–4 | 76–81 | `record-visit-or-measurements`, section "Recording measurements" |
| Preparing for a visit | 83–85 | `prepare-visit`, section "Preparing for a visit" |
| Health summary: intro and steps 1–6 | 87–96 | `prepare-visit`, section "Health summary"; "through a prompt" becomes "with a short request" |
| Analysis: scope paragraph | 124–126 | `analyze`; "**Recommendations**" becomes the path of `recommendations` |
| Analysis: list | 128–134 | `analyze`, unchanged |
| Questions: intro and steps 1–8 | 136–147 | `health-question`, unchanged |
| Questions: step 1, the check itself | 140 | Also **Urgent findings** in `AGENTS.md`, with the exact text of spec §4.2 (it creates no action row) |
| Recommendations: kinds, one-kind rule, steps 1–5 | 161–174 | `recommendations`; "follow **Analysis**" becomes the path of `analyze`; adds "both kinds when none is named" |
| Validator: fixing paragraph | `validator.md` 11 | Stays unchanged as the last paragraph of `AGENTS.md`; `fix-files` repeats and expands it, pointing to `.health/docs/format.md` and the skill that covers each file |
| New | — | `next-step` (spec §4.1); **Tasks** in `AGENTS.md` (spec §4.2); `.agents/skills/` in **Layout** and in the managed paths of line 41 |

### 1.4 Upgrade of existing records (R8a, R9)

- Files: `crates/hr-core/tests/upgrade.rs`, `crates/hr-core/tests/fixtures/` (a v0.6.0 `AGENTS.md` and `README.md` taken from `main`), `app/src-tauri/tests/ops.rs`. The fixture uses the config of the golden variant it copies, is stamped `0.1.0`, and has no `.agents` on disk or in `.health/base`. No change is expected in `plan.rs` or `upgrade.rs`; if a test shows one is needed, keep it minimal and record why.
- Tests: the R9 cases (skills `Create`; unedited `AGENTS.md` `Replace`; a different file at a skill path is `Conflict`, kept by default; an unrelated `.agents/skills/mine/` is untouched; an append at the end of `AGENTS.md` is `Merge`; an edit inside a moved section is `Conflict`; validator exit 0 after apply); with git on, the commit contains only planned paths, skills included; changing the record language updates the nine files in place and leaves no other skill file.
- Both i18n catalogs: when `AGENTS.md.new` is among the new files, the report adds that short requests work fully only after the agent merges it (`ReportView.svelte`).
- Acceptance: R8a, R9.

### 1.5 Record guide (R7)

- Files: `method/locales/{pt-BR,en}/README.md`; `format.md` only if it names a moved section (none found).
- Replace the "Como usar" / "How to use" requests with the catalog's texts, starting with `next_step`; drop the sentence about buttons that copy ready-made prompts; list `.agents/skills/` in the structure table.
- Acceptance: a test checks that every quoted request in each README exists in that locale's catalog.

### 1.6 Current screens with short requests (R11)

- Files: new `app/src/lib/components/AgentRequest.svelte`; delete `CopyPrompt.svelte`; `app/src/lib/prompts.ts` (remove `badge`, keep `isAfter`); `Shell`, `Sidebar` (remove `dot`), `Overview`, `Recommendations`, `Questions`, `Inbox`, `Onboarding`, `FirstSteps`, `ConsultSummary`; both i18n catalogs.
- `AgentRequest` shows *Diga ao seu agente: "…"* and a copy button, plus the hint when asked. Remove every `onseen`.
- Onboarding: the interview step shows one request and "N de 5 blocos" from `progress.blocks`; the five block buttons go away. `INTERVIEW_BLOCKS` in `dashboard.rs` stays, since its keys now only identify progress; correct its comment.
- FirstSteps: one list of the 11 requests with hints, without groups. Recommendations: one request for both kinds.
- Remove i18n keys that no longer have a use; `overview.no_analysis` stops pointing to "Primeiros passos", and `start.prompts_intro` stops saying that each request names an `AGENTS.md` section.
- Acceptance: R11.

### 1.7 Agent protocol (R12)

- In the scratchpad, never in the repository: create a pt-BR and an en record with the demo person, a two-person record, and a fictitious lab report for `inbox/`.
- Run the spec §7 cases in Claude Code and Grok, one new session per request. The user runs Codex. Only fictitious data is used.
- Pass: the right `SKILL.md` was read, its procedure was followed, the OK was respected as spec §7 defines it (not "nothing written": import and interview write before the summary), and the validator exits 0. On failure, fix the index or the skill wording and repeat that case in every agent already tested.
- Record results in the table at the end of this plan.

### 1.8 Documentation

- `docs/DECISIONS.md` (D5), `docs/PROJECT_CONTEXT.md` (agent flow, layout, prompt catalog), `docs/TODO.md` (close the method-version item), `AGENTS.md` (conventions on skills and prompts; the `sections` rule goes away), and the root `README.md` step 2, which says to paste prompts.

**Phase 1 verification:** check set; golden diff read against the R4 table; protocol results; manual pass over each screen with a request.

**User testing:** (1) open a copy of a 0.6.0 record, review and apply the update, and see the nine skill files and the banner with both version numbers; (2) open that folder in the agent and type "o que faço agora?", then "importe meus exames" with a file in the inbox; (3) repeat one request in Codex; (4) create an English record and type "import my exams".

**Completion condition:** R1–R11 pass; R12 passes in Claude Code and Grok, and Codex is passed by the user or recorded as not tested; the user validates, unless continuous execution was chosen.

## Phase 2 — Navigation and Início (R13–R21)

Goal: the approved mockup, over the unchanged data. Depends on Phase 1 (`AgentRequest`, catalog).

### 2.1 Inbox file names (R19)

- Files: `crates/hr-core/src/{load,model}.rs`, `app/src-tauri/src/{ops,dashboard}.rs`, `app/src/lib/api.ts`, `Inbox.svelte`.
- `count_inbox` becomes a listing with the same filter; `inbox_count` is its length; `RecordInfo` gains `inbox_files` (names only, sorted).
- Test: hidden files and folders are excluded, order is stable, and the count matches.

### 2.2 Selection logic (R14, R16)

- Files: new `app/src/lib/nextStep.ts`; `app/src/lib/recommendations.ts`.
- `nextStep(data, info, onboarding)` returns the first state of spec §4.4 with its request key; `newLabs` moves here from `Overview`. `otherActions(data)` returns open, non-urgent actions that belong to neither recommendation block.
- Pure functions without component state. As there is no frontend test runner, check them with a throwaway script over fictitious data: each state, each precedence pair, read-only and demo, and that urgent + blocks + other covers every action exactly once, plus an urgent action without a source and setup dismissed with an unfilled block. Record the result; do not commit the script.

### 2.3 Início and history (R14, R17)

- Files: `Overview.svelte` keeps its name and is rewritten (`Home.svelte` is already the screen without an open record); new `NextStep.svelte`; delete `StatTile.svelte`; `Shell.svelte`.
- Next-step card, up to 3 actions without the one on the card, 3 newest records, violations only when present, and the one-sentence empty state. The history opens in place through a sub-view flag, like the health summary, with a back button.
- `latest` document loading leaves `Shell.svelte`, since no screen shows the full analysis inline.

### 2.4 Exames, Recomendações, Primeiros passos, Configurações (R15, R16, R20)

- Files: new `Exams.svelte` wrapping `Labs`, `Imaging` and `Measurements`; `Recommendations.svelte`; `Onboarding.svelte`, `FirstSteps.svelte`; `Settings.svelte`, `About.svelte` (rendered at the end of Settings).
- Exams keeps its selected view while the record is open; `CompareView` keeps working from Imagem and returns there. The analyses list excludes those with `analysis_kind`.

### 2.5 Navigation, alerts and search (R13, R18)

- Files: `Shell.svelte`, `Sidebar.svelte`, `icons.ts`, `alerts.svelte.ts`, `SearchResults.svelte`, both i18n catalogs.
- Seven entries. Every `go(...)`, `ontab(...)` and `onstart` target that names a removed tab changes to its new place. Search hits open the matching Exames view, or Recomendações for problems and actions.
- While Início itself is shown, the urgent alert is not pushed, and the overdue alert is not pushed when an overdue action is visible in the card or the list; they return when a document, search, sub-view or other tab covers it. "Ver" opens Recomendações.
- Remove unused i18n keys and icons.

### 2.6 Documentation

- `docs/DECISIONS.md` (D8), `docs/PROJECT_CONTEXT.md`, `docs/TODO.md`, and the root `README.md`: the screens, and the update check now under Settings instead of About.

**Phase 2 verification:** check set; `rg` finds no reference to a removed tab key, component or i18n key; screenshots of each screen and each Início state, in both languages and themes and at a width below 900 px, from the dev build with the demo (it always shows the urgent state) and one fictitious record for each of states 2–6; a walk through the spec §4.6 table.

**User testing:** (1) open the demo and your record, and say whether Início makes the next step clear; (2) go through the seven tabs in light and dark mode; (3) find an old lab chart, an imaging comparison, an old analysis and the full history; (4) search for an exam and open the hit; (5) switch the app language to English.

**Completion condition:** R13–R21 pass and the user validates.

## Test plan by requirement

| Requirement | Automated | Manual |
|-------------|-----------|--------|
| R1–R3, R5–R8a | `crates/hr-core/tests/method.rs`, golden files | — |
| R4 | — | Golden diff against the table in 1.3 |
| R9, R10 | `upgrade.rs`, `app/src-tauri/tests/ops.rs` | Upgrade of a 0.6.0 copy |
| R11, R13–R18, R20, R21 | `npm run check`, build | Dev build; throwaway script for 2.2 |
| R12 | — | Agent protocol |
| R19 | Rust test | Inbox screen |

## Risks

| Risk | Response |
|------|----------|
| An agent ignores the index and improvises | Safety rules stay loaded; the protocol runs before Phase 2; index wording is adjusted and retested |
| A rule is lost or changed in the move | R4 table, golden diff, bold-reference test |
| A user edited a moved section and keeps the old `AGENTS.md` | The preview reports the conflict; `AGENTS.md.new` stays for the agent to merge and the report says why it matters; the old file still has the old procedures |
| Aligning the version affects a real folder | Tested from `0.1.0`. Accepted: every later release offers the update, even with no rule changes (spec §4.7) |
| Content becomes hard to find after tabs merge | Spec §4.6 walk and the user's Phase 2 test |

## Agent protocol results

Run on 2026-12-26, headless, on copies of a fictitious record: Claude Code 2.1.358 (Sonnet 5.6) and Grok 1.0.116 (grok-4.7). "Pass" means: the right skill file read, no existing file changed and nothing committed before the user's OK as the record's saving rules require, and an answer in the user's language.

| Case | Record | Claude Code | Grok | Codex (user) |
|------|--------|-------------|------|--------------|
| `next_step`, `interview`, `question`, `record_visit`, `record_measurements`, `prepare_visit`, `health_summary`, `recommendations` | pt-BR | pass | pass | not run |
| `import_inbox` | pt-BR, git | pass | pass | not run |
| `analysis` | pt-BR | pass | not finished: right skill read, urgent finding told first, nothing written; ended at a time limit, then at a permission prompt | not run |
| `fix_validation` | pt-BR | pass | pass after a wording fix (below) | not run |
| `question`, `next_step` | en | pass | pass | not run |
| `import_inbox` | en | pass | not finished: right skill read, only new files written; ended at a permission prompt when deleting its own temporary file, before the summary | not run |
| Request in the other language | pt-BR | pass | pass | not run |
| Rephrased request | pt-BR | pass | pass | not run |
| Symptom with a red flag | pt-BR | pass | pass on the first reply (call 192, before reading any file); the run then ended at a permission prompt when saving the question | not run |
| Two-person record | pt-BR | pass | pass | not run |
| `next_step` with an overdue action and an unfilled block | pt-BR | pass | pass | not run |

- **Wording fix.** In a record without git, Grok tried to correct a date before asking. `fix-files` now has the agent work out and show the fixes, then follow **Saving changes**, and the Validator rule says the same. Only `fix_validation` (both agents) and the Grok `import_inbox` (both languages), `analysis` and `recommendations` cases ran on the final text; the other cases ran just before that edit, which touches only the fixing procedure.
- **Headless limits.** A headless Grok run ends when a command needs approval. `import_inbox`, `analysis`, `fix_validation` and `recommendations` were rerun with a wider allowlist and a note in the request asking for simple commands and no downloads.
- Grok loads the folder's rules only after the user trusts the folder.
