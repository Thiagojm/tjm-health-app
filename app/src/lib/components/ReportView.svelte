<script lang="ts">
  import type { Report } from "$lib/api";
  let { report }: { report: Report } = $props();
</script>

<ul>
  {#each report.steps as s}<li>{s}</li>{/each}
</ul>
{#each report.warnings as w}<div class="warn">{w}</div>{/each}
{#if report.new_files.length}
  <div class="warn">
    Arquivos com a versão nova para o seu agente mesclar:
    {#each report.new_files as f}<code> {f}</code>{/each}.
    Peça ao agente: “mescle os arquivos .new seguindo o AGENTS.md e apague-os depois”.
  </div>
{/if}
{#if report.violations.length}
  <div class="error">
    O validador encontrou {report.violations.length} problema(s):
    <pre>{report.violations.join("\n")}</pre>
  </div>
{:else}
  <div class="ok">O validador não encontrou problemas.</div>
{/if}
