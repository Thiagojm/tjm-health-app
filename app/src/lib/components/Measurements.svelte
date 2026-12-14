<script lang="ts">
  import type { MetricChart } from "$lib/api";
  import { metricOption } from "$lib/charts";
  import { fmtDate, fmtDecimals, named, t } from "$lib/i18n";
  import Chart from "./Chart.svelte";

  let { charts }: { charts: MetricChart[] } = $props();
</script>

{#if charts.length === 0}
  <p class="muted">{t("measurements.empty.a")} <code>measurements.csv</code> {t("measurements.empty.b")}</p>
{:else}
  {#each charts as c (c.id)}
    <section class="panel" id="metric-{c.id}">
      <h3>{named(c.label, c.label_en)} {#if c.unit}<span class="muted">({c.unit})</span>{/if}</h3>
      {#if c.lines.some((l) => l.points.length)}<Chart option={metricOption(c)} />{/if}
      <table>
        <thead><tr><th>{t("labs.col.date")}</th><th>{t("measurements.col.metric")}</th><th>{t("labs.col.value")}</th><th>{t("labs.col.unit")}</th><th>{t("measurements.col.context")}</th><th>{t("labs.col.source")}</th></tr></thead>
        <tbody>
          {#each c.rows.toReversed() as r}
            <tr>
              <td>{fmtDate(r.date)}</td><td>{named(r.metric, r.metric_en)}</td><td>{fmtDecimals(r.value)}</td><td>{r.unit}</td><td>{r.context}</td><td>{r.source}</td>
            </tr>
            {#if r.notes}<tr><td></td><td colspan="5" class="muted">{r.notes}</td></tr>{/if}
          {/each}
        </tbody>
      </table>
    </section>
  {/each}
{/if}

<style>
  section { margin-bottom: 1rem; scroll-margin-top: 4rem; }
  h3 { margin-top: 0; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; margin-top: 0.5rem; }
  th, td { text-align: left; padding: 0.25rem 0.4rem; border-bottom: 1px solid var(--line); }
  th { color: var(--muted); font-weight: 500; }
</style>
