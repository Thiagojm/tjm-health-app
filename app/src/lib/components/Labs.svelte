<script lang="ts">
  import type { Panel } from "$lib/api";
  import { labOption, FLAG_COLOR } from "$lib/charts";
  import { brDate, FLAG_LABEL, PANEL_LABEL } from "$lib/text";
  import Chart from "./Chart.svelte";

  let { panels, onopen }: { panels: Panel[]; onopen: (path: string) => void } = $props();
  let filter = $state("");
  const shown = $derived(
    panels
      .map((p) => ({
        ...p,
        analytes: p.analytes.filter((a) => !filter || a.label.toLowerCase().includes(filter.toLowerCase())),
      }))
      .filter((p) => p.analytes.length),
  );
</script>

{#if panels.length === 0}
  <p class="muted">Nenhum resultado em <code>exams/labs/lab-results.csv</code> ainda.</p>
{:else}
  <div class="row top">
    <input type="text" placeholder="Filtrar exames…" bind:value={filter} />
    <span class="legend muted">
      <span class="dot" style="background:{FLAG_COLOR.H}"></span> alto
      <span class="dot" style="background:{FLAG_COLOR.L}"></span> baixo
      <span class="dot" style="background:{FLAG_COLOR.A}"></span> alterado
      <span class="dot hollow"></span> valor “menor/maior que”
      <span class="band"></span> faixa de referência do laudo
    </span>
  </div>
  <nav class="panels">
    {#each shown as p}<a href="#panel-{p.panel}">{PANEL_LABEL[p.panel] ?? p.panel}</a>{/each}
  </nav>
  {#each shown as p (p.panel)}
    <h2 id="panel-{p.panel}">{PANEL_LABEL[p.panel] ?? p.panel}</h2>
    {#each p.analytes as a (a.id)}
      <section class="panel analyte">
        <h3>{a.label} {#if a.unit}<span class="muted">({a.unit})</span>{/if}</h3>
        {#if a.points.length}
          <Chart option={labOption(a)} />
        {:else}
          <p class="muted">Sem valores numéricos para o gráfico.</p>
        {/if}
        <table>
          <thead>
            <tr><th>Data</th><th>Exame</th><th>Valor</th><th>Unidade</th><th>Referência</th><th>Laboratório</th><th>Fonte</th></tr>
          </thead>
          <tbody>
            {#each a.rows.toReversed() as r}
              <tr class:off={r.off_chart}>
                <td>{brDate(r.date)}</td>
                <td>{r.label}</td>
                <td class="value">
                  {r.value}
                  {#if r.flag}<span class="flag" style="color:{FLAG_COLOR[r.flag] ?? 'inherit'}">{FLAG_LABEL[r.flag] ?? r.flag}</span>{/if}
                </td>
                <td>{r.unit}</td>
                <td>{r.reference}</td>
                <td>{r.lab}</td>
                <td>{#if r.source}<button class="link" onclick={() => r.source && onopen(r.source)}>laudo</button>{/if}</td>
              </tr>
              {#if r.off_chart || r.notes}
                <tr class="note"><td></td><td colspan="6" class="muted">{[r.off_chart, r.notes].filter(Boolean).join(" · ")}</td></tr>
              {/if}
            {/each}
          </tbody>
        </table>
      </section>
    {/each}
  {/each}
{/if}

<style>
  .top { justify-content: space-between; }
  .legend { display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap; font-size: 0.8rem; }
  .dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; margin-left: 0.5rem; }
  .dot.hollow { border: 2px solid var(--accent); background: #fff; }
  .band { display: inline-block; width: 18px; height: 10px; background: rgba(47, 111, 94, 0.18); margin-left: 0.5rem; }
  .panels { display: flex; gap: 0.75rem; flex-wrap: wrap; margin: 0.75rem 0; font-size: 0.9rem; }
  .panels a { color: var(--accent); }
  .analyte { margin-bottom: 1rem; }
  h3 { margin-top: 0; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; margin-top: 0.5rem; }
  th, td { text-align: left; padding: 0.25rem 0.4rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; }
  tr.note td { border-bottom: 1px solid var(--line); padding-top: 0; font-size: 0.8rem; }
  .flag { font-size: 0.75rem; margin-left: 0.25rem; font-weight: 600; }
  tr.off td.value { font-style: italic; }
</style>
