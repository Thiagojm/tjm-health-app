<script lang="ts">
  import { api, PROFILES, type Profile, type RecordInfo } from "$lib/api";
  import { backup } from "$lib/backup.svelte";
  import { fmtDate, fmtNumber, label, localISO, t } from "$lib/i18n";
  import { PlanRunner } from "$lib/plan.svelte";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";

  let { info, onchanged }: { info: RecordInfo; onchanged: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let profile: Profile = $state(info.config?.record.profile ?? "lay");
  // svelte-ignore state_referenced_locally
  let git = $state(info.config?.record.git ?? false);
  const runner = new PlanRunner(() => onchanged());

  const changed = $derived(profile !== info.config?.record.profile || git !== info.config?.record.git);
</script>

{#if runner.plan}
  <h2>{t("common.preview_title")}</h2>
  <p class="muted">{t("settings.preview_note")}</p>
  <PlanPreview plan={runner.plan} busy={runner.busy} onapply={(c) => runner.apply(c)} oncancel={() => runner.cancel()} />
{:else}
  {#if runner.report}<div class="panel result"><ReportView report={runner.report} /></div>{/if}

  <h2>{t("settings.profile_git")}</h2>
  {#each PROFILES as value}
    <label class="row"><input type="radio" bind:group={profile} {value} disabled={info.read_only} /> {label("profile", value)}</label>
  {/each}
  <label class="row git">
    <input type="checkbox" bind:checked={git} disabled={info.read_only || (!info.git_available && !git)} />
    {t("settings.git_toggle")}
  </label>
  <p class="muted">{t("settings.rules_note.a")}<code>AGENTS.md</code>{t("settings.rules_note.b")}</p>
  <button disabled={info.read_only || runner.busy || !changed} onclick={() => runner.run(() => api.planSettings(profile, git))}>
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
  <button disabled={backup.busy || info.demo} onclick={() => backup.run(onchanged)}>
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
{#if runner.error}<div class="error">{runner.error}</div>{/if}

<style>
  .git { margin-top: 0.5rem; }
  .result { margin-top: 1rem; }
</style>
