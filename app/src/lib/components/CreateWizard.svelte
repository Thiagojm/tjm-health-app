<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { join } from "@tauri-apps/api/path";
  import { api, errorText, PROFILES, type FolderInfo, type Identity, type Profile, type Report } from "$lib/api";
  import { label, t } from "$lib/i18n";
  import IdentityFields from "./IdentityFields.svelte";
  import ReportView from "./ReportView.svelte";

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

  let step = $state(1);
  let parent = $state("");
  let folderName = $state(t("create.default_folder"));
  let folder: FolderInfo | null = $state(null);
  let name = $state("");
  let id = $state("");
  let idEdited = $state(false);
  let profile: Profile = $state("lay");
  // svelte-ignore state_referenced_locally
  let git = $state(gitAvailable);
  let identityMissing = $state(false);
  let identity: Identity = $state({ name: "", email: "" });
  let error = $state("");
  let busy = $state(false);
  let report: Report | null = $state(null);

  const idValid = $derived(/^[a-z0-9-]+$/.test(id));

  async function pickParent() {
    const p = await openDialog({ directory: true, title: t("create.pick_title") });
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

  async function onName() {
    if (!idEdited) id = await api.suggestId(name);
  }

  async function toGit() {
    step = 4;
    if (git && folder) identityMissing = await api.gitIdentityMissing(parent);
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
        identity: git && identityMissing ? identity : null,
      });
      step = 6;
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="panel">
  <h1>{t("create.title")}</h1>
  <p class="muted">{t("create.step", { n: Math.min(step, 5) })}</p>

  {#if step === 1}
    <h2>{t("create.where")}</h2>
    <p>{t("create.where_text")}</p>
    <div class="row">
      <button onclick={pickParent}>{t("create.pick")}</button>
      <code>{parent || t("create.no_location")}</code>
    </div>
    <label class="field"><span>{t("create.folder_name")}</span><input type="text" bind:value={folderName} onchange={check} /></label>
    {#if folder}
      <p class="muted">{t("create.will_create")} <code>{folder.path}</code></p>
      {#if folder.sync_warning}<div class="warn">{t("sync_warning")}</div>{/if}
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
    <label class="field"><span>{t("common.name")}</span><input type="text" bind:value={name} oninput={onName} /></label>
    <label class="field">
      <span>{t("create.id_label")}</span>
      <input type="text" bind:value={id} oninput={() => (idEdited = true)} />
    </label>
    {#if id && !idValid}<div class="error">{t("common.id_invalid")}</div>{/if}
    <div class="actions">
      <button onclick={() => (step = 1)}>{t("common.back")}</button>
      <button class="primary" disabled={!name.trim() || !idValid} onclick={() => (step = 3)}>{t("common.next")}</button>
    </div>
  {:else if step === 3}
    <h2>{t("create.lang_profile")}</h2>
    <label class="field"><span>{t("create.language")}</span><select disabled><option>{t("create.language_ptbr")}</option></select></label>
    <label class="field"><span>{t("create.country")}</span><select disabled><option>{t("create.country_br")}</option></select></label>
    <h3>{t("create.who")}</h3>
    {#each PROFILES as value}
      <label class="row"><input type="radio" bind:group={profile} {value} /> {label("profile", value)}</label>
    {/each}
    <p class="muted">
      {t("create.lay_note")}
    </p>
    <div class="actions">
      <button onclick={() => (step = 2)}>{t("common.back")}</button>
      <button class="primary" onclick={toGit}>{t("common.next")}</button>
    </div>
  {:else if step === 4}
    <h2>{t("create.history")}</h2>
    <label class="row">
      <input type="checkbox" bind:checked={git} disabled={!gitAvailable} onchange={toGit} />
      {t("create.git_toggle")}
    </label>
    {#if !gitAvailable}
      <p class="muted">{t("create.no_git")}</p>
    {/if}
    {#if git && identityMissing}<IdentityFields bind:identity />{/if}
    <div class="actions">
      <button onclick={() => (step = 3)}>{t("common.back")}</button>
      <button class="primary" disabled={git && identityMissing && (!identity.name.trim() || !identity.email.trim())} onclick={() => (step = 5)}>{t("common.next")}</button>
    </div>
  {:else if step === 5}
    <h2>{t("create.summary")}</h2>
    <ul>
      <li>{t("create.sum_folder")} <code>{folder?.path}</code></li>
      <li>{t("create.sum_person")} {name} (<code>{id}</code>)</li>
      <li>{t("create.sum_language")}</li>
      <li>{t("create.sum_profile")} {label("profile", profile)}</li>
      <li>{t("create.sum_git")} {git ? t("common.yes") : t("common.no")}</li>
    </ul>
    <div class="actions">
      <button onclick={() => (step = 4)} disabled={busy}>{t("common.back")}</button>
      <button class="primary" onclick={install} disabled={busy}>{busy ? t("create.installing") : t("create.submit")}</button>
    </div>
  {:else if step === 6 && report}
    <h2>{t("create.done")}</h2>
    <ReportView {report} />
    <div class="actions">
      <button class="primary" onclick={() => folder && onopen(folder.path)}>{t("common.open_record")}</button>
    </div>
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>
