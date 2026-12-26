<script lang="ts" module>
  import type { RecKind } from "$lib/recommendations";

  export type RecView = "all" | RecKind;
</script>

<script lang="ts">
  import { api, errorText, type ActionView, type PersonData, type Prompt } from "$lib/api";
  import { linkParts } from "$lib/markdown";
  import { fmtDate, label, localISO, t } from "$lib/i18n";
  import { otherActions, recBlock, urgentActions } from "$lib/recommendations";
  import { NAV_ICON, UI_ICON } from "$lib/icons";
  import AgentRequest from "./AgentRequest.svelte";
  import EmptyState from "./EmptyState.svelte";

  let {
    data,
    view = $bindable(),
    request,
    onopen,
  }: {
    data: PersonData;
    /** Kept by the Shell, so it survives opening a document. */
    view: RecView;
    /** The `recommendations` request, when loaded. */
    request: Prompt | undefined;
    onopen: (path: string) => void;
  } = $props();

  const VIEWS: RecView[] = ["all", "prevention", "specific"];
  const urgent = $derived(urgentActions(data));
  const others = $derived(otherActions(data));
  let linkError = $state("");

  function openLink(url: string) {
    linkError = "";
    api.openExternal(url).catch((x) => (linkError = errorText(x)));
  }
  const blocks = $derived(
    (["prevention", "specific"] as RecKind[]).map((k) => recBlock(data, k, localISO())),
  );
</script>

{#snippet item(a: ActionView)}
  <li>
    <strong>{a.action}</strong>
    <div class="muted small">
      <span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>
      <span class:urgent={a.priority === "urgent"}>{label("priority", a.priority)}</span>
      · {label("category", a.category)}
      {#if a.due} · <span class:late={a.overdue}>{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>{/if}
      {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("common.source")}</button>{/if}
    </div>
    {#if a.notes}<div class="small notes">{#each linkParts(a.notes) as part}{#if part.url}<a href={part.url} title={part.url} onclick={(e) => { e.preventDefault(); openLink(part.url!); }}>{part.text}</a>{:else}{part.text}{/if}{/each}</div>{/if}
  </li>
{/snippet}

<div class="seg" role="group" aria-label={t("recommendations.views")}>
  {#each VIEWS as v (v)}
    <button aria-pressed={view === v} onclick={() => (view = v)}>{t(`recommendations.${v}`)}</button>
  {/each}
</div>

<div class="warn">{t("recommendations.disclaimer")}</div>
{#if linkError}<div class="error">{linkError}</div>{/if}

{#if urgent.length}
  <section class="panel urgent-block">
    <h2>{t("recommendations.urgent")}</h2>
    <p><strong>{t("recommendations.urgent_guidance")}</strong></p>
    <ul class="plain list">
      {#each urgent as a (a.id)}{@render item(a)}{/each}
    </ul>
  </section>
{/if}

{#each blocks.filter((b) => view === "all" || view === b.kind) as b (b.kind)}
  <section class="panel">
    <h2>{t(`recommendations.${b.kind}`)}</h2>
    {#if b.latest}
      <p class="muted">
        {t("recommendations.analysis_of", { date: fmtDate(b.latest.date) })} ·
        <button class="link" onclick={() => b.latest?.path && onopen(b.latest.path)}>{t("recommendations.open_analysis")}</button>
        {#if b.stale}<span class="badge stale" title={t("recommendations.stale_hint")}>{t("recommendations.stale")}</span>{/if}
      </p>
      {#if b.stale}<p class="muted small">{t("recommendations.stale_hint")}</p>{/if}
      {#if b.items.length}
        <ul class="plain list">
          {#each b.items as a (a.id)}{@render item(a)}{/each}
        </ul>
      {:else}
        <p class="muted">{t("recommendations.none_open")}</p>
      {/if}
    {:else}
      <EmptyState compact icon={NAV_ICON.recommendations} title={t("empty.recommendations.title")}>{t("recommendations.none_kind")}</EmptyState>
    {/if}
  </section>
{/each}

{#if view === "all" && others.length}
  <section class="panel">
    <h2>{t("recommendations.others")}</h2>
    <ul class="plain list">
      {#each others as a (a.id)}{@render item(a)}{/each}
    </ul>
  </section>
{/if}

{#if view === "all"}
  <section class="panel">
    <h2>{t("recommendations.problems")}</h2>
    {#if data.problems.length === 0}
      <EmptyState compact icon={UI_ICON.problems} title={t("recommendations.no_problems")} />
    {:else}
      <ul class="plain list">
        {#each data.problems as p (p.id)}
          <li>
            <strong>{p.title}</strong>
            <div class="muted small">
              <span class="badge {p.status}">{label("status", p.status)}</span>
              {p.kind === "finding" ? t("recommendations.finding") : t("recommendations.problem")}
              {#if p.since} · {t("recommendations.since", { date: fmtDate(p.since) })}{/if}
              {#if p.source} · <button class="link" onclick={() => p.source && onopen(p.source)}>{t("common.source")}</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

{#if request}
  <section class="panel"><AgentRequest prompt={request} hint primary={blocks.some((b) => !b.latest || b.stale)} /></section>
{/if}
<p class="muted small">{t("recommendations.privacy_note")}</p>

<style>
  section.panel { margin: 1rem 0; }
  h2 { margin: 0 0 0.5rem; }
  .urgent-block { border-color: var(--danger); background: var(--danger-soft); }
  .urgent-block h2 { color: var(--danger); }
  .list li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
  .notes { margin-top: 0.2rem; overflow-wrap: anywhere; }
  .notes a { color: var(--accent); }
  .late, .urgent { color: var(--danger); font-weight: 600; }
  .badge.origin-ai { background: var(--ai-soft); color: var(--ai); }
  .badge.origin-clinician { background: var(--info-soft); color: var(--info); }
  .badge.active { background: var(--danger-soft); color: var(--danger); }
  .badge.monitoring { background: var(--warn-soft); color: var(--warn); }
  .badge.stale { background: var(--warn-soft); color: var(--warn); margin-left: 0.4rem; }
</style>
