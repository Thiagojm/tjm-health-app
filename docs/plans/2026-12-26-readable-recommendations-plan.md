# Readable Recommendations — Implementation Plan

- Spec: [`docs/specs/2026-12-26-readable-recommendations-design.md`](../specs/2026-12-26-readable-recommendations-design.md) (approved 2026-12-26)
- Date: 2026-12-26
- Branch: `feat/readable-recommendations`, to be created from `main` when implementation is authorized

## Execution state

| Field | Value |
|-------|-------|
| Approval | Spec approved 2026-12-26 ("Aprovo a spec"). Plan presented the same day; implementation not authorized yet. |
| Authorized phase | None. |
| Completed phases | None. |
| Verification status | Nothing run yet. |
| Blockers | None. |
| Next action | The user chooses how to implement. |

## Goal

The two recommendation analyses read well from start to end and open from prominent cards. Below them, the screen shows what to do by period and subject, in plain language, with data and sources one click away (spec R1–R13).

## Out of scope

Schema change, new CSV columns or validator rules; the app interpreting data or rewriting notes; weaker evidence rules; editing actions in the app; links from a subject into the document; changes to Início, the health summary or the visit list; version bump, release or merge unless the user asks.

## Prerequisites

1. `cd app && npm ci` if needed, and `npm run build` before `cargo test --workspace`.
2. The user's real record is never written by the implementer and none of its data enters the repository. The user makes the test copy and runs the agent on it.
3. No version bump is needed to test: the app also offers the update when the generated method files differ from `.health/base/` (`base_outdated` in `crates/hr-core/src/upgrade.rs`).

## Decision authority

- **Resolved (spec):** notes format and labels; two-part analysis; plain language in every profile; cards first; three sections grouped by subject; old notes collapsed; native `<details>`; no backend change.
- **Delegated:** helper, prop, class and i18n key names; card and list styling with existing tokens; exact wording of rules, templates, demo and UI strings within the spec; test names.
- **Needs renewed approval:** a schema or validator change; a new dependency; a new Tauri command; looser evidence rules; raising the 14,000-byte `AGENTS.md` limit in `crates/hr-core/tests/method.rs` (largest file today: 12,478).

## Phase 1 — How the agent writes (spec R1–R6)

Goal: a refreshed record has readable analyses and structured notes. The current screen still works and shows the new notes as text.

### 1.1 Rules and labels

- Files: `crates/hr-core/src/method.rs`, `method/rules/core.md`, `method/rules/profile-health-professional.md`, `method/locales/{pt-BR,en}/format.md`.
- `placeholders()`: replace `reason` with `subject`, `why`, `how` and `data`; keep `source`. Values as in spec §4.1.
- **Problems and actions:** the notes format, required fields, one line, no ` | ` inside a field, and the exception for urgent findings. It covers every other `origin = ai` action.
- **Evidence** item 5: one line right after each suggestion, link on the source name. Keep the date requirement, `(not verified)` and the rest. In `actions.csv` the citation goes in the source field, with the plain link.
- Health-professional profile: plain titles, summary, situation, reasons and instructions, with the technical name in parentheses; technical language stays for the technical part. `profile-lay.md` is unchanged.
- `format.md`: the `notes` description in both languages.

### 1.2 Template and skills

- Files: `method/locales/{pt-BR,en}/templates/recommendations.md` (new), `method/skills/{recommendations,analyze,health-question}.md`.
- Template: the headings and order of spec §4.3, with the notice, frontmatter with `kind`, and disclaimer.
- `recommendations.md`: use the new template; the reading-part rules; subject names; unmet conditions; `due` before a dated event; refresh of titles and notes, written only after confirmation.
- `analyze.md`: the steps it shares with recommendations must not contradict the new template. `analyze.md` and `health-question.md` point to the notes format instead of repeating it.
- `format.md` lists the headings the app reads, so they are not renamed: `Resumo`/`Summary` and `Por assunto`/`By subject`.

### 1.3 Tests and golden files

- Files: `crates/hr-core/tests/method.rs`, `crates/hr-core/tests/golden/`.
- Add `templates/recommendations.md` to the installed-files list. Add one test, for both languages: `AGENTS.md` contains the five labels of its language, the skill names the template, and the template contains the two headings the app reads.
- Run `UPDATE_GOLDEN=1 cargo test -p hr-core --test method` and review the whole diff. `tests/fixtures/method-v0.6.0` is history and does not change.

### Phase 1 verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Generated text read in full, in both languages and both profiles; no unresolved `{{…}}`.
- An upgrade of a fictitious record created by v0.9.0 adds the template, keeps `actions.csv` byte for byte, and validates.

### User validation gate 1

Report changes, results and limits, then stop. For the user, on a **copy** of the record folder:

1. Run `cd app && npm run tauri dev`, open the copy and apply the offered update.
2. Ask the agent, in the copy: "atualize minhas recomendações". Confirm the proposed titles and notes.
3. Read the first part of both analyses. Is each subject clear without looking anything up? Is anything important missing?
4. Check a few citations and values against the old analyses.

Findings adjust the rules before Phase 2. Complete when the user confirms. Phase 2 needs explicit authorization.

## Phase 2 — The screen (spec R7–R13)

Goal: the cards and the organized list, with a demo that shows them.

### 2.1 Pure logic and its tests

- Files: `app/src/lib/recNotes.ts` (new), `app/unit/recNotes.test.mjs` (new).
- `parseNotes`, `section`, `situation` and `bucket` as in spec §4.5, with type imports only.
- Tests: labels in both languages; optional fields missing; old `Motivo: … Fonte: …`, free, empty and malformed notes give `null`; links containing `:` survive; CRLF; a missing section; a subject that is also in the technical part; subject case and spaces; `bucket` one day before, on and after the 3-month limit, from a day-31 date, with `YYYY-MM`, overdue and empty.

### 2.2 Grouping

- File: `app/src/lib/recommendations.ts`.
- One function takes the open non-urgent actions of the selected view and returns the three sections, each with its subjects in order and "Outros assuntos" last. The view "Todas" includes actions of neither kind, so `otherActions` is removed if nothing else uses it. `topActions`, `urgentActions` and `isStale` are unchanged.
- "Outros assuntos" is one group for every action without parsed notes.

### 2.3 Cards and list

- Files: `app/src/lib/components/Recommendations.svelte`, `app/src/lib/i18n/{pt-BR,en}.ts`.
- Order: selector, notice, urgent block, cards, "O que fazer", problems (only in "Todas", as today), request, privacy note.
- Cards: read each latest analysis with `api.readDocument` when its path or the loaded data changes; ignore a late answer; a failure leaves the card without its summary. Title, date, stale badge and hint, summary through `Markdown.svelte`, and the primary button calling `onopen`. When the agent request is also primary because an analysis is stale, the cards keep the emphasis and the request becomes a normal button; it stays primary only when an analysis is missing.
- Items as in spec §4.4. Notes that do not parse go whole into "Dados e fontes" for `ai`, and stay visible for `user` and `clinician`. Links keep `linkParts` and `openLink`.
- "Mais tarde" and "Dados e fontes" are native `<details>`; headings follow the page's order (h2 section, h3 subject).
- Remove unused strings from both catalogs.

### 2.4 Demo

- Files: `method/demo/{pt-BR,en}/people/demo/actions.csv` and both recommendation analyses in each language.
- Rewrite the analyses from the new template and the notes in the new format; the urgent item and the rows of other sources stay. The two kinds together show at least three subjects, one item without a date, one due in 2028 or later, and one old free note, so every section can be seen. All fictitious, with sources marked as such.
- Keep both languages equivalent: same ids, dates and order.

### 2.5 Project memory

- Files: `docs/CONTEXT.md` (the new notes format and screen, citing the spec; "Where we are"), a note in the roadmap phase 3 spec that §4.2 and §4.3 are superseded where spec §4.6 says so, and this plan's execution state.

### Phase 2 verification

- `npm run check`, `npm test`, `npm run build`, then the Rust checks of Phase 1, which include validating the demo.
- Demo at 1100 × 700 and 480 px, light and dark, keyboard only: each view, both cards and their buttons, returning from a document, every action exactly once, working links inside "Dados e fontes", and no console errors. R9 is checked with a scratch copy of the demo without the urgent item.
- A record with old notes: everything readable, nothing lost.

### User validation gate 2

1. Open the demo, then the copy from gate 1. Is it clear what to do first?
2. Open both analyses from the cards and come back.
3. Open "Dados e fontes" on two items and "Mais tarde".
4. Open the original record without applying the update: old notes must still be there, collapsed.

Complete when the user confirms. Merge, version bump and release only when asked.

## Risks

- **The agent ignores part of the format.** Items fall back to "Outros assuntos" with their notes intact. Gate 1 measures this with the user's own agent before the screen depends on it.
- **Readable text loses a clinical caveat.** The rules require uncertainty that changes the advice in the reading part; the user compares old and new at gate 1.
- **Rollback:** no data format change, so reverting the branch is enough. A record already updated keeps readable notes in older apps, and the upgrade makes its usual backup.
