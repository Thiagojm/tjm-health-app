<script lang="ts" module>
  export type ExamView = "labs" | "imaging" | "measurements";
</script>

<script lang="ts">
  // "Exames" (simpler navigation spec §4.5): labs, imaging and measurements
  // under one selector, then the analyses that are not recommendations.
  import type { PersonData, Prompt } from "$lib/api";
  import { fmtDate, t } from "$lib/i18n";
  import { KIND_ICON } from "$lib/icons";
  import type { LabsState } from "$lib/labs";
  import AgentRequest from "./AgentRequest.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Imaging from "./Imaging.svelte";
  import Labs from "./Labs.svelte";
  import Measurements from "./Measurements.svelte";

  let {
    data,
    view = $bindable(),
    labs = $bindable(),
    request,
    onopen,
    oncompare,
    onstart,
  }: {
    data: PersonData;
    /** Kept by the Shell while the record is open. */
    view: ExamView;
    /** Filters and open rows of Labs, kept by the Shell per person. */
    labs: LabsState;
    /** The `analysis` request, when loaded. */
    request: Prompt | undefined;
    onopen: (path: string, analyte?: string) => void;
    oncompare: (newer: string, older: string) => void;
    onstart: () => void;
  } = $props();

  const VIEWS: ExamView[] = ["labs", "imaging", "measurements"];
  const analyses = $derived(data.analyses.filter((a) => !a.analysis_kind));
</script>

<div class="seg" role="group" aria-label={t("exams.views")}>
  {#each VIEWS as v (v)}
    <button aria-pressed={view === v} onclick={() => (view = v)}>{t(`exams.${v}`)}</button>
  {/each}
</div>

{#if view === "labs"}
  <Labs panels={data.labs} bind:view={labs} {onopen} {onstart} />
{:else if view === "imaging"}
  <Imaging items={data.imaging} {onopen} {oncompare} {onstart} />
{:else}
  <Measurements charts={data.measurements} {onstart} />
{/if}

<section class="panel analyses">
  <h2>{t("exams.analyses")}</h2>
  {#if analyses.length}
    <div class="warn">{t("ai_banner")}</div>
    <ul class="plain list">
      {#each analyses as a}
        {@const path = a.path}
        <li>
          <span class="muted small">{fmtDate(a.date)}</span><br />
          {#if path}<button class="link" onclick={() => onopen(path)}>{a.title}</button>{:else}{a.title}{/if}
        </li>
      {/each}
    </ul>
  {:else}
    <EmptyState compact icon={KIND_ICON.analysis} title={t("exams.no_analysis")} />
  {/if}
  {#if request}<AgentRequest prompt={request} />{/if}
</section>

<style>
  .analyses { margin-top: 1.5rem; }
  h2 { margin: 0 0 0.5rem; font-size: 1.1rem; }
  .list { margin-bottom: 0.8rem; }
  .list li { padding: 0.5rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
</style>
