<script lang="ts">
  import type { Panel } from "$lib/api";
  import { labOption, FLAG_COLOR } from "$lib/charts";
  import { fmtDate, fmtDecimals, label, named, t } from "$lib/i18n";
  import Chart from "./Chart.svelte";

  let { panels, onopen }: { panels: Panel[]; onopen: (path: string) => void } = $props();
  let filter = $state("");
  const shown = $derived(
    panels
      .map((p) => ({
        ...p,
        analytes: p.analytes.filter((a) => !filter || [a.label, a.label_en ?? ""].some((l) => l.toLowerCase().includes(filter.toLowerCase()))),
      }))
      .filter((p) => p.analytes.length),
  );
</script>

{#if panels.length === 0}
  <p class="muted">{t("labs.empty.a")} <code>exams/labs/lab-results.csv</code> {t("labs.empty.b")}</p>
{:else}
  <div class="row top">
    <input type="text" placeholder={t("labs.filter")} bind:value={filter} />
    <span class="legend muted">
      <span class="dot" style="background:{FLAG_COLOR.H}"></span> {t("flag.H")}
      <span class="dot" style="background:{FLAG_COLOR.L}"></span> {t("flag.L")}
      <span class="dot" style="background:{FLAG_COLOR.A}"></span> {t("flag.A")}
      <span class="dot hollow"></span> {t("labs.comparator")}
      <span class="band"></span> {t("labs.band")}
    </span>
  </div>
  <nav class="panels">
    {#each shown as p}<a href="#panel-{p.panel}">{label("panel", p.panel)}</a>{/each}
  </nav>
  {#each shown as p (p.panel)}
    <h2 id="panel-{p.panel}">{label("panel", p.panel)}</h2>
    {#each p.analytes as a (a.id)}
      <section class="panel analyte" id="analyte-{a.id}">
        <h3>{named(a.label, a.label_en)} {#if a.unit}<span class="muted">({a.unit})</span>{/if}</h3>
        {#if a.points.length}
          <Chart option={labOption(a)} />
        {:else}
          <p class="muted">{t("labs.no_numbers")}</p>
        {/if}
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
      </section>
    {/each}
  {/each}
{/if}

<style>
  .analyte { scroll-margin-top: 4rem; }
  .top { justify-content: space-between; }
  .legend { display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap; font-size: 0.8rem; }
  .dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; margin-left: 0.5rem; }
  .dot.hollow { border: 2px solid var(--accent); background: var(--surface); }
  .band { display: inline-block; width: 18px; height: 10px; background: color-mix(in srgb, var(--brand-600) 18%, transparent); margin-left: 0.5rem; }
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
