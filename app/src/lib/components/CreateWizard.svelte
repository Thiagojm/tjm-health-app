<script lang="ts">
  // Create flow in 4 steps (roadmap phase 2 spec §4.1): where, person,
  // profile, summary. Id, git, and the git identity sit under "Opções
  // avançadas" on the summary, so a record needs only location, name, profile.
  import { onMount } from "svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { documentDir, join } from "@tauri-apps/api/path";
  import { api, errorText, PROFILES, type FolderInfo, type Identity, type Profile, type Report } from "$lib/api";
  import { label, locale, t } from "$lib/i18n";
  import IdentityFields from "./IdentityFields.svelte";
  import PersonForm, { validPersonId } from "./PersonForm.svelte";
  import PersonIdField from "./PersonIdField.svelte";
  import RecordLocaleFields, { defaultCountry } from "./RecordLocaleFields.svelte";
  import ReportView from "./ReportView.svelte";
  import Tip from "./Tip.svelte";
  import StepIndicator from "./StepIndicator.svelte";

  let {
    gitAvailable,
    oncancel,
    onopen,
    onadopt,
  }: {
    gitAvailable: boolean;
    oncancel: () => void;
    onopen: (path: string) => void;
    onadopt: (info: FolderInfo) => void;
  } = $props();

  const STEPS = 4;
  let step = $state(1);
  let parent = $state("");
  let folderName = $state(t("create.default_folder"));
  let folder: FolderInfo | null = $state(null);
  let name = $state("");
  let id = $state("");
  let idEdited = $state(false);
  let profile: Profile = $state("lay");
  // Record language defaults to the UI language (roadmap Phase 4C, R16).
  let language: string = $state(locale.current);
  let country = $state(defaultCountry(locale.current));
  let git = $state(false);
  /** The user changed the git checkbox: the default no longer applies. */
  let gitTouched = $state(false);
  /** null until checked on entering the summary. */
  let identityMissing: boolean | null = $state(null);
  let identity: Identity = $state({ name: "", email: "" });
  let advanced = $state(false);
  let error = $state("");
  let busy = $state(false);
  let report: Report | null = $state(null);
  const nameInput = $props.id();

  const identityNeeded = $derived(git && identityMissing === true);
  const canInstall = $derived(
    validPersonId(id) && (!identityNeeded || (!!identity.name.trim() && !!identity.email.trim())),
  );

  // Spec R2: start in the OS Documents folder; without one, the user picks.
  onMount(async () => {
    try {
      const docs = await documentDir();
      if (!parent) {
        parent = docs;
        await check();
      }
    } catch {
      // No Documents folder: "Escolher outro local…" is required.
    }
  });

  // An invalid id cannot be fixed with the panel closed.
  $effect(() => {
    if (step === 4 && !validPersonId(id)) advanced = true;
  });

  async function pickParent() {
    const p = await openDialog({ directory: true, title: t("create.pick_title"), defaultPath: parent || undefined });
    if (typeof p === "string") parent = p;
    await check();
  }

  async function check() {
    error = "";
    folder = null;
    if (!parent || !folderName.trim()) return;
    try {
      folder = await api.inspectFolder(await join(parent, folderName.trim()));
    } catch (e) {
      error = errorText(e);
    }
  }

  async function toSummary() {
    step = 4;
    if (identityMissing == null && gitAvailable) {
      identityMissing = await api.gitIdentityMissing(parent).catch(() => true);
    }
    // Spec R3: on only when git is installed and already has an identity.
    if (!gitTouched) git = gitAvailable && identityMissing === false;
  }

  async function install() {
    if (!folder) return;
    busy = true;
    error = "";
    try {
      report = await api.installRecord({
        path: folder.path,
        personId: id,
        personName: name.trim(),
        profile,
        git,
        language,
        country,
        identity: identityNeeded ? identity : null,
      });
      // Spec R5: a clean install goes straight to the record, where the
      // onboarding opens; warnings or violations keep the report on screen.
      if (!report.warnings.length && !report.violations.length) {
        onopen(folder.path);
        return;
      }
      step = 5;
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="panel">
  <h1>{t("create.title")}</h1>
  {#if step <= STEPS}<StepIndicator {step} total={STEPS} />{/if}

  {#if step === 1}
    <h2>{t("create.where")}</h2>
    <p>{t("create.where_text")}</p>
    <div class="field">
      <div class="field-head">
        <span class="label">{t("create.location")}</span>
        <Tip text="tip.location" />
      </div>
      <div class="row">
        <code>{parent || t("create.no_location")}</code>
        <button onclick={pickParent}>{t("create.pick")}</button>
      </div>
    </div>
    <div class="field">
      <div class="field-head">
        <label for={nameInput}>{t("create.folder_name")}</label>
        <Tip text="tip.folder_name" />
      </div>
      <input id={nameInput} type="text" bind:value={folderName} onchange={check} />
    </div>
    {#if folder}
      <p class="muted">{t("create.will_create")} <code>{folder.path}</code></p>
      {#if folder.kind === "missing" || folder.kind === "empty"}
        <pre class="tree" aria-label={t("create.tree")}>{folderName.trim()}/
├── AGENTS.md
├── inbox/
└── people/
    └── {id || t("create.tree_person")}/</pre>
      {/if}
      {#if folder.sync_warning}
        <div class="warn sync">
          <div class="field-head"><span>{t("sync_warning")}</span><Tip text="tip.sync" /></div>
        </div>
      {/if}
      {#if folder.kind === "adoptable"}
        <div class="warn">
          {t("create.adoptable.a")} <code>.health/</code>{t("create.adoptable.b")}
          <button class="link" onclick={() => folder && onadopt(folder)}>{t("create.adopt")}</button>
        </div>
      {:else if folder.kind === "record"}
        <div class="warn">
          {t("create.is_record")} <button class="link" onclick={() => folder && onopen(folder.path)}>{t("common.open")}</button>
        </div>
      {:else if folder.kind === "other"}
        <div class="error">{t("create.other")}</div>
      {/if}
    {/if}
    <div class="actions">
      <button onclick={oncancel}>{t("common.cancel")}</button>
      <button class="primary" disabled={!folder || (folder.kind !== "missing" && folder.kind !== "empty")} onclick={() => (step = 2)}>{t("common.next")}</button>
    </div>
  {:else if step === 2}
    <h2>{t("create.person")}</h2>
    <p>{t("create.person_text")}</p>
    <PersonForm bind:name bind:id bind:idEdited withId={false} />
    <div class="actions">
      <button onclick={() => (step = 1)}>{t("common.back")}</button>
      <button class="primary" disabled={!name.trim()} onclick={() => (step = 3)}>{t("common.next")}</button>
    </div>
  {:else if step === 3}
    <h2>{t("create.profile")}</h2>
    <div class="field-head">
      <span>{t("create.who")}</span>
      <Tip text="tip.profile" />
    </div>
    <div class="cards" role="radiogroup" aria-label={t("create.who")}>
      {#each PROFILES as value}
        <label class="card" class:selected={profile === value}>
          <input type="radio" bind:group={profile} {value} />
          <span>
            <strong>{label("profile", value)}</strong>
            <span class="muted">{t(`create.profile_desc.${value}`)}</span>
          </span>
        </label>
      {/each}
    </div>
    <RecordLocaleFields bind:language bind:country />
    <div class="actions">
      <button onclick={() => (step = 2)}>{t("common.back")}</button>
      <button class="primary" onclick={toSummary}>{t("common.next")}</button>
    </div>
  {:else if step === 4}
    <h2>{t("create.summary")}</h2>
    <ul>
      <li>{t("create.sum_folder")} <code>{folder?.path}</code></li>
      <li>{t("create.sum_person")} {name.trim()}</li>
      <li>{t("create.sum_profile")} {label("profile", profile)}</li>
      <li>{t("create.sum_language")} {t(`language.${language as "pt-BR" | "en"}`)} · {label("country", country)}</li>
      <li>{t("create.sum_git")} {git ? t("common.yes") : t("common.no")}</li>
    </ul>
    <details class="advanced" bind:open={advanced}>
      <summary>{t("common.advanced")}</summary>
      <PersonIdField bind:id bind:edited={idEdited} />
      <div class="field-head git">
        <label class="row">
          <input type="checkbox" bind:checked={git} disabled={!gitAvailable} onchange={() => (gitTouched = true)} />
          {t("create.git_toggle")}
        </label>
        <Tip text="tip.git" />
      </div>
      {#if !gitAvailable}<p class="muted">{t("create.no_git")}</p>{/if}
      {#if identityNeeded}<IdentityFields bind:identity />{/if}
    </details>
    <div class="actions">
      <button onclick={() => (step = 3)} disabled={busy}>{t("common.back")}</button>
      <button class="primary" onclick={install} disabled={busy || !canInstall}>{busy ? t("create.installing") : t("create.submit")}</button>
    </div>
  {:else if step === 5 && report}
    <h2>{t("create.done")}</h2>
    <ReportView {report} />
    <div class="actions">
      <button class="primary" onclick={() => folder && onopen(folder.path)}>{t("common.open_record")}</button>
    </div>
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>

<style>
  .tree { background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0.5rem 0.75rem; margin: 0.4rem 0; }
  .sync .field-head > span { color: inherit; font-size: inherit; }
  .cards { display: grid; gap: 0.6rem; margin-top: 0.4rem; }
  .card { display: flex; gap: 0.6rem; align-items: flex-start; border: 1px solid var(--line); border-radius: 8px; padding: 0.7rem 0.9rem; cursor: pointer; }
  .card.selected { border-color: var(--accent); background: var(--accent-soft); }
  .card > span { display: flex; flex-direction: column; }
  .git { margin-top: 0.75rem; }
  .git > label { font-size: inherit; color: inherit; }
</style>
