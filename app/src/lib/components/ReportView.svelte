<script lang="ts">
  import { msgText, type Report } from "$lib/api";
  import { t } from "$lib/i18n";
  let { report }: { report: Report } = $props();
</script>

<ul>
  {#each report.steps as s}<li>{msgText(s)}</li>{/each}
</ul>
{#each report.warnings as w}<div class="warn">{msgText(w)}</div>{/each}
{#if report.new_files.length}
  <div class="warn">
    {t("report.new_files")}
    {#each report.new_files as f}<code> {f}</code>{/each}.
    {t("report.new_files_ask")}
    {#if report.new_files.includes("AGENTS.md.new")}{t("report.agents_md_new")}{/if}
  </div>
{/if}
{#if report.violations.length}
  <div class="error">
    {t("report.violations", { count: report.violations.length })}
    <pre>{report.violations.join("\n")}</pre>
  </div>
{:else}
  <div class="ok">{t("report.ok")}</div>
{/if}
