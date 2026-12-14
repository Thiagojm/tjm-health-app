<script lang="ts">
  import type { Panel } from "$lib/api";
  import { labOption, FLAG_COLOR } from "$lib/charts";
  import { fmtDate, fmtDecimals, label, named, t } from "$lib/i18n";
  import { NAV_ICON } from "$lib/icons";
  import Chart from "./Chart.svelte";
  import EmptyState from "./EmptyState.svelte";

  let { panels, onopen, onstart }: { panels: Panel[]; onopen: (path: string) => void; onstart?: () => void } = $props();
  /** Newest row of an analyte (rows are oldest first). */
  const latest = (rows: Panel["analytes"][number]["rows"]) => rows[rows.length - 1];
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
  <EmptyState icon={NAV_ICON.labs} title={t("empty.labs.title")} action={onstart && { label: t("empty.go_start"), run: onstart }}>
    {t("labs.empty.a")} <code>exams/labs/lab-results.csv</code> {t("labs.empty.b")}
  </EmptyState>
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
    {#each shown as p}<a class="chip" href="#panel-{p.panel}">{label("panel", p.panel)}</a>{/each}
  </nav>
  {#each shown as p (p.panel)}
    <h2 id="panel-{p.panel}">{label("panel", p.panel)}</h2>
    {#each p.analytes as a (a.id)}
      {@const last = latest(a.rows)}
      <section class="panel analyte" id="analyte-{a.id}">
        <div class="ahead">
          <h3>{named(a.label, a.label_en)} {#if a.unit}<span class="muted">({a.unit})</span>{/if}</h3>
          {#if last}
            <span class="last">
              <span class="num">{fmtDecimals(last.value)}</span> <span class="muted">{last.unit}</span>
              {#if last.flag}<span class="pill" style="--c:{FLAG_COLOR[last.flag] ?? 'var(--muted)'}">{label("flag", last.flag)}</span>{/if}
            </span>
          {/if}
        </div>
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

  .top { justify-content: space-between; }
  .legend { display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap; font-size: 0.8rem; }
  .dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; margin-left: 0.5rem; }
  .dot.hollow { border: 2px solid var(--accent); background: var(--surface); }
  .band { display: inline-block; width: 18px; height: 10px; background: color-mix(in srgb, var(--brand-600) 18%, transparent); margin-left: 0.5rem; }
  .panels {
    position: sticky; top: var(--topbar-h); z-index: 5; display: flex; gap: 0.4rem; flex-wrap: wrap;
    margin: 0.75rem 0 1rem; padding: 0.55rem 0; background: var(--bg); font-size: 0.85rem;
  }
  .chip { padding: 0.25rem 0.75rem; border-radius: 999px; border: 1px solid var(--line); background: var(--surface); color: var(--text); text-decoration: none; }
  .chip:hover { border-color: var(--brand-600); color: var(--brand-700); background: var(--brand-50); }
  h2 { scroll-margin-top: calc(var(--topbar-h) + 3.5rem); }
  .analyte { scroll-margin-top: calc(var(--topbar-h) + 3.5rem); }
  .ahead { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; flex-wrap: wrap; margin-bottom: 0.25rem; }
  .last { font-size: 1.05rem; font-weight: 600; white-space: nowrap; }
  .last .muted { font-size: 0.85rem; font-weight: 400; }
  .pill { margin-left: 0.35rem; font-size: 0.72rem; padding: 0.1rem 0.5rem; border-radius: 999px; color: var(--c); background: color-mix(in srgb, var(--c) 14%, transparent); }
  .analyte { margin-bottom: 1rem; }
  h3 { margin-top: 0; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; margin-top: 0.5rem; }
  th, td { text-align: left; padding: 0.25rem 0.4rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 600; font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.03em; background: var(--surface-2); }
  tbody tr:hover td { background: var(--surface-2); }
  tr.note td { border-bottom: 1px solid var(--line); padding-top: 0; font-size: 0.8rem; }
  .flag { font-size: 0.75rem; margin-left: 0.25rem; font-weight: 600; }
  tr.off td.value { font-style: italic; }
</style>
