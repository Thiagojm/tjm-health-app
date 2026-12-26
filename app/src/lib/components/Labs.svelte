<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Panel } from "$lib/api";
  import { FLAG_COLOR } from "$lib/charts";
  import { fmtDate, fmtDecimals, label, named, t } from "$lib/i18n";
  import { NAV_ICON, UI_ICON } from "$lib/icons";
  import { filterPanels, headline, isAbnormal, previous, sparkline, type LabsState } from "$lib/labs";
  import EmptyState from "./EmptyState.svelte";
  import LabDetail from "./LabDetail.svelte";

  let {
    panels,
    view = $bindable(),
    onopen,
    onstart,
  }: {
    panels: Panel[];
    /** Kept by the Shell while the person is selected. */
    view: LabsState;
    onopen: (path: string, analyte?: string) => void;
    onstart?: () => void;
  } = $props();

  /** Height of the sticky chips, which may wrap: scroll targets stay below them. */
  let chipsHeight = $state(0);
  const SPARK = { width: 88, height: 20 };
  const Chevron = UI_ICON.expand;
  const shown = $derived(filterPanels(panels, view.text, view.abnormalOnly));
  const all = $derived(panels.flatMap((p) => p.analytes));
  const abnormal = $derived(all.filter(isAbnormal).length);
  const anyOpen = $derived(all.some((a) => view.open.includes(a.id)));

  // Back from a report: show the analyte it was opened from, if still listed.
  onMount(async () => {
    const id = view.returnTo;
    if (!id) return;
    view.returnTo = null;
    await tick();
    document.getElementById(`analyte-${id}`)?.scrollIntoView({ block: "start" });
  });

  function toggle(id: string) {
    view.open = view.open.includes(id) ? view.open.filter((o) => o !== id) : [...view.open, id];
  }
  function clear() {
    view.text = "";
    view.abnormalOnly = false;
  }
</script>

{#if panels.length === 0}
  <EmptyState icon={NAV_ICON.labs} title={t("empty.labs.title")} action={onstart && { label: t("empty.go_start"), run: onstart }}>
    {t("labs.empty.a")} <code>exams/labs/lab-results.csv</code> {t("labs.empty.b")}
  </EmptyState>
{:else}
  <div class="row">
    <input type="text" placeholder={t("labs.filter")} aria-label={t("labs.filter")} bind:value={view.text} />
    <button
      class="toggle" aria-pressed={view.abnormalOnly} title={t("labs.abnormal_tip")}
      disabled={!abnormal && !view.abnormalOnly} onclick={() => (view.abnormalOnly = !view.abnormalOnly)}
    >{t("labs.abnormal_only", { count: abnormal })}</button>
    {#if anyOpen}<button class="ghost" onclick={() => (view.open = [])}>{t("labs.collapse")}</button>{/if}
  </div>
  <nav class="panels" bind:offsetHeight={chipsHeight}>
    {#each shown as p}<a class="chip" href="#panel-{p.panel}">{label("panel", p.panel)}</a>{/each}
  </nav>
  {#each shown as p (p.panel)}
    <h2 id="panel-{p.panel}" style:--chips-h="{chipsHeight}px">{label("panel", p.panel)}</h2>
    <section class="panel list" style:--chips-h="{chipsHeight}px">
      <div class="cols heads" aria-hidden="true">
        <span></span><span>{t("labs.col.exam")}</span><span>{t("labs.col.latest")}</span><span>{t("labs.col.previous")}</span>
        <span class="spark">{t("labs.col.trend")}</span><span>{t("labs.col.date")}</span>
      </div>
      {#each p.analytes as a (a.id)}
        {@const last = headline(a.rows)}
        {@const prev = previous(a.rows)}
        {@const open = view.open.includes(a.id)}
        <div class="analyte" id="analyte-{a.id}">
          <button class="cols item" aria-expanded={open} aria-controls={open ? `lab-detail-${a.id}` : undefined} onclick={() => toggle(a.id)}>
            <span class="chevron" class:open><Chevron size={16} aria-hidden="true" /></span>
            <span class="name">{named(a.label, a.label_en)}</span>
            <span class="latest">
              {#if last}
                <span class="num">{fmtDecimals(last.value)}</span> <span class="muted">{last.unit}</span>
                {#if last.flag}<span class="pill" style="--c:{FLAG_COLOR[last.flag] ?? 'var(--muted)'}">{label("flag", last.flag)}</span>{/if}
              {/if}
            </span>
            <span class="prev num"><span class="prev-label">{t("labs.col.previous")}: </span>{prev ? fmtDecimals(prev.value) : "—"}{prev && prev.unit !== last?.unit ? ` ${prev.unit}` : ""}</span>
            <svg class="spark" width={SPARK.width} height={SPARK.height} aria-hidden="true">
              <polyline points={sparkline(a.points, SPARK.width, SPARK.height)} />
            </svg>
            <span class="date num">{last ? fmtDate(last.date) : ""}</span>
          </button>
          {#if open}<div class="detail" id="lab-detail-{a.id}"><LabDetail {a} onopen={(path) => onopen(path, a.id)} /></div>{/if}
        </div>
      {/each}
    </section>
  {:else}
    <EmptyState icon={UI_ICON.noResults} title={t("labs.no_match")} action={{ label: t("labs.clear"), run: clear }} />
  {/each}
{/if}

<style>
  .toggle[aria-pressed="true"] { background: var(--brand-100); border-color: var(--brand-600); color: var(--brand-700); font-weight: 600; }
  .panels {
    position: sticky; top: var(--topbar-h); z-index: 5; display: flex; gap: 0.4rem; flex-wrap: wrap;
    margin: 0.75rem 0 1rem; padding: 0.55rem 0; background: var(--bg); font-size: 0.85rem;
  }
  .chip { padding: 0.25rem 0.75rem; border-radius: 999px; border: 1px solid var(--line); background: var(--surface); color: var(--text); text-decoration: none; }
  .chip:hover { border-color: var(--brand-600); color: var(--brand-700); background: var(--brand-50); }
  h2, .analyte { scroll-margin-top: calc(var(--topbar-h) + var(--chips-h)); }
  .list { padding: 0.35rem 0.75rem; }
  .analyte + .analyte { border-top: 1px solid var(--line); }
  .cols {
    display: grid; grid-template-columns: 1rem minmax(0, 1.5fr) minmax(0, 1.5fr) minmax(0, 1fr) 88px 6rem;
    gap: 0.15rem 0.9rem; align-items: center; text-align: left;
  }
  .heads { padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--line); color: var(--muted); font-size: 0.78rem; font-weight: 600; }
  .item { width: 100%; padding: 0.55rem 0.5rem; border: none; background: none; font-weight: 400; }
  .chevron { display: inline-flex; color: var(--muted); transition: transform 0.12s; }
  .chevron.open { transform: rotate(90deg); }
  .name { font-weight: 600; overflow-wrap: anywhere; }
  .latest { overflow-wrap: anywhere; }
  .latest .num { font-weight: 600; }
  .prev, .date { color: var(--muted); }
  .prev-label { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  svg.spark { overflow: visible; }
  polyline { fill: none; stroke: var(--muted); stroke-width: 1.5; stroke-linejoin: round; }
  .pill { margin-left: 0.35rem; font-size: 0.72rem; padding: 0.1rem 0.5rem; border-radius: 999px; color: var(--c); background: color-mix(in srgb, var(--c) 14%, transparent); }
  .detail { padding: 0.25rem 0.5rem 1rem; }
  @media (max-width: 900px) {
    .cols { grid-template-columns: 1rem minmax(0, 1.5fr) minmax(0, 1.5fr) minmax(0, 1fr) 6rem; }
    .spark { display: none; }
  }
  @media (max-width: 600px) {
    .heads { display: none; }
    .cols { grid-template-columns: 1rem minmax(0, 1fr) minmax(0, 1fr); }
    .prev { grid-column: 2; }
    .prev-label { position: static; width: auto; height: auto; clip: auto; white-space: normal; margin-right: 0.3em; }
  }
</style>
