<script lang="ts">
  import type { MetricChart } from "$lib/api";
  import { metricOption } from "$lib/charts";
  import { brDate } from "$lib/text";
  import Chart from "./Chart.svelte";

  let { charts }: { charts: MetricChart[] } = $props();
</script>

{#if charts.length === 0}
  <p class="muted">Nenhuma medida em <code>measurements.csv</code> ainda.</p>
{:else}
  {#each charts as c (c.id)}
    <section class="panel">
      <h3>{c.label} {#if c.unit}<span class="muted">({c.unit})</span>{/if}</h3>
      {#if c.lines.some((l) => l.points.length)}<Chart option={metricOption(c)} />{/if}
      <table>
        <thead><tr><th>Data</th><th>Medida</th><th>Valor</th><th>Unidade</th><th>Contexto</th><th>Fonte</th></tr></thead>
        <tbody>
          {#each c.rows.toReversed() as r}
            <tr>
              <td>{brDate(r.date)}</td><td>{r.metric}</td><td>{r.value}</td><td>{r.unit}</td><td>{r.context}</td><td>{r.source}</td>
            </tr>
            {#if r.notes}<tr><td></td><td colspan="5" class="muted">{r.notes}</td></tr>{/if}
          {/each}
        </tbody>
      </table>
    </section>
  {/each}
{/if}

<style>
  section { margin-bottom: 1rem; }
  h3 { margin-top: 0; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; margin-top: 0.5rem; }
  th, td { text-align: left; padding: 0.25rem 0.4rem; border-bottom: 1px solid var(--line); }
  th { color: var(--muted); font-weight: 500; }
</style>
