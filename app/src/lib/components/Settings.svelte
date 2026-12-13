<script lang="ts">
  import { api, errorText, PROFILES, type Choice, type PlanView, type Profile, type RecordInfo, type Report } from "$lib/api";
  import { backup } from "$lib/backup.svelte";
  import { fmtDate, fmtNumber, label, localISO, t } from "$lib/i18n";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";

  let { info, onchanged }: { info: RecordInfo; onchanged: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let profile: Profile = $state(info.config?.record.profile ?? "lay");
  // svelte-ignore state_referenced_locally
  let git = $state(info.config?.record.git ?? false);
  let name = $state("");
  let id = $state("");
  let idEdited = $state(false);
  let plan: PlanView | null = $state(null);
  let report: Report | null = $state(null);
  let busy = $state(false);
  let error = $state("");

  async function run(make: () => Promise<PlanView>) {
    busy = true;
    error = "";
    report = null;
    try {
      const p = await make();
      if (p.automatic) {
        // Spec §4.6: nothing edited by the user is touched, so apply directly.
        report = await api.applyPlan({}, null);
        onchanged();
      } else {
        plan = p;
      }
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function apply(choices: Record<string, Choice>) {
    busy = true;
    try {
      report = await api.applyPlan(choices, null);
      onchanged();
    } catch (e) {
      error = errorText(e);
    } finally {
      plan = null;
      busy = false;
    }
  }

  async function cancel() {
    await api.cancelPlan();
    plan = null;
  }

  async function onName() {
    if (!idEdited) id = await api.suggestId(name);
  }

  const changed = $derived(profile !== info.config?.record.profile || git !== info.config?.record.git);
</script>

{#if plan}
  <h2>{t("common.preview_title")}</h2>
  <p class="muted">{t("settings.preview_note")}</p>
  <PlanPreview {plan} {busy} onapply={apply} oncancel={cancel} />
{:else}
  {#if report}<div class="panel result"><ReportView {report} /></div>{/if}

  <h2>{t("settings.add_person")}</h2>
  <div class="row">
    <label class="field"><span>{t("common.name")}</span><input type="text" bind:value={name} oninput={onName} disabled={info.read_only} /></label>
    <label class="field"><span>{t("settings.id")}</span><input type="text" bind:value={id} oninput={() => (idEdited = true)} disabled={info.read_only} /></label>
  </div>
  <button
    disabled={info.read_only || busy || !name.trim() || !/^[a-z0-9-]+$/.test(id)}
    onclick={() => run(() => api.planAddPerson(id, name)).then(() => { name = ""; id = ""; idEdited = false; })}
  >{t("settings.add")}</button>

  <h2>{t("settings.profile_git")}</h2>
  {#each PROFILES as value}
    <label class="row"><input type="radio" bind:group={profile} {value} disabled={info.read_only} /> {label("profile", value)}</label>
  {/each}
  <label class="row git">
    <input type="checkbox" bind:checked={git} disabled={info.read_only || (!info.git_available && !git)} />
    {t("settings.git_toggle")}
  </label>
  <p class="muted">{t("settings.rules_note.a")}<code>AGENTS.md</code>{t("settings.rules_note.b")}</p>
  <button disabled={info.read_only || busy || !changed} onclick={() => run(() => api.planSettings(profile, git))}>
    {t("settings.save")}
  </button>

  <!-- Works on read-only records too: it only reads the folder. -->
  <h2>{t("settings.backup")}</h2>
  <p>
    {t("settings.backup_last", {
      date: info.last_backup == null ? t("settings.backup_never") : fmtDate(localISO(new Date(info.last_backup * 1000))),
    })}
  </p>
  <p class="muted">{t("settings.backup_advice")}</p>
  <button disabled={backup.busy} onclick={() => backup.run(onchanged)}>
    {backup.busy ? t("settings.backup_busy") : t("settings.backup_button")}
  </button>
  {#if backup.result}
    {@const r = backup.result}
    <div class="panel result">
      <p>{t("settings.backup_done", { path: r.path, files: r.files, size: fmtNumber(Math.round(r.bytes / 1e4) / 100) })}</p>
      {#if r.sync_warning}<p class="warn">{t("settings.backup_sync")}</p>{/if}
      <p class="muted">{t("settings.backup_plain")}</p>
    </div>
  {/if}
  {#if backup.error}<div class="error">{backup.error}</div>{/if}
{/if}
{#if error}<div class="error">{error}</div>{/if}

<style>
  .git { margin-top: 0.5rem; }
  .result { margin-top: 1rem; }
</style>
