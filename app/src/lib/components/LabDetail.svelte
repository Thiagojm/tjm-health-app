<script lang="ts">
  // Expanded analyte of the labs list: legend, chart and every row verbatim.
  import type { AnalyteSeries } from "$lib/api";
  import { labOption, FLAG_COLOR } from "$lib/charts";
  import { fmtDate, fmtDecimals, label, t } from "$lib/i18n";
  import Chart from "./Chart.svelte";

  let { a, onopen }: { a: AnalyteSeries; onopen: (path: string) => void } = $props();
</script>

<div class="legend muted">
  <span class="dot" style="background:{FLAG_COLOR.H}"></span> {t("flag.H")}
  <span class="dot" style="background:{FLAG_COLOR.L}"></span> {t("flag.L")}
  <span class="dot" style="background:{FLAG_COLOR.A}"></span> {t("flag.A")}
  <span class="dot hollow"></span> {t("labs.comparator")}
  <span class="band"></span> {t("labs.band")}
</div>
{#if a.points.length}
  <Chart option={labOption(a)} />
{:else}
  <p class="muted">{t("labs.no_numbers")}</p>
{/if}
<div class="scroll">
  <table>
    <thead>
      <tr><th>{t("labs.col.date")}</th><th>{t("labs.col.exam")}</th><th>{t("labs.col.value")}</th><th>{t("labs.col.unit")}</th><th>{t("labs.col.reference")}</th><th>{t("labs.col.lab")}</th><th>{t("labs.col.source")}</th></tr>
    </thead>
    <tbody>
      {#each a.rows.toReversed() as r}
        <tr class:off={r.off_chart}>
          <td>{fmtDate(r.date)}</td>
          <td>{r.label}</td>
          <td class="value">
            {fmtDecimals(r.value)}
            {#if r.flag}<span class="flag" style="color:{FLAG_COLOR[r.flag] ?? 'inherit'}">{label("flag", r.flag)}</span>{/if}
          </td>
          <td>{r.unit}</td>
          <td>{fmtDecimals(r.reference)}</td>
          <td>{r.lab}</td>
          <td>{#if r.source}<button class="link" onclick={() => r.source && onopen(r.source)}>{t("labs.report")}</button>{/if}</td>
        </tr>
        {#if r.off_chart || r.notes}
          <tr class="note"><td></td><td colspan="6" class="muted">{[r.off_chart && label("labs.off_chart", r.off_chart), r.notes].filter(Boolean).join(" · ")}</td></tr>
        {/if}
      {/each}
    </tbody>
  </table>
</div>

<style>
  .legend { display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap; font-size: 0.8rem; }
  .dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; margin-left: 0.5rem; }
  .dot.hollow { border: 2px solid var(--accent); background: var(--surface); }
  .band { display: inline-block; width: 18px; height: 10px; background: color-mix(in srgb, var(--brand-600) 18%, transparent); margin-left: 0.5rem; }
  .scroll { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; margin-top: 0.5rem; }
  th, td { text-align: left; padding: 0.25rem 0.4rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 600; font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.03em; background: var(--surface-2); }
  tbody tr:hover td { background: var(--surface-2); }
  tr.note td { border-bottom: 1px solid var(--line); padding-top: 0; font-size: 0.8rem; }
  .flag { font-size: 0.75rem; margin-left: 0.25rem; font-weight: 600; }
  tr.off td.value { font-style: italic; }
</style>
