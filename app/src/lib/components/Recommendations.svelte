<script lang="ts">
  import { api, errorText, type ActionView, type PersonData, type Prompt } from "$lib/api";
  import { linkParts } from "$lib/markdown";
  import { fmtDate, label, localISO, t } from "$lib/i18n";
  import { recBlock, urgentActions, type RecKind } from "$lib/recommendations";
  import { NAV_ICON } from "$lib/icons";
  import CopyPrompt from "./CopyPrompt.svelte";
  import EmptyState from "./EmptyState.svelte";

  let {
    data,
    prompt,
    onopen,
    onseen,
  }: {
    data: PersonData;
    /** Looks up a catalog prompt by key, when loaded. */
    prompt: (key: string) => Prompt | undefined;
    onopen: (path: string) => void;
    onseen: (p: Prompt) => void;
  } = $props();

  const urgent = $derived(urgentActions(data));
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
      <span class:urgent={a.priority === "urgent"}>{label("priority", a.priority)}</span>
      · {label("category", a.category)}
      {#if a.due} · <span class:late={a.overdue}>{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>{/if}
      {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("common.source")}</button>{/if}
    </div>
    {#if a.notes}<div class="small notes">{#each linkParts(a.notes) as part}{#if part.url}<a href={part.url} title={part.url} onclick={(e) => { e.preventDefault(); openLink(part.url!); }}>{part.text}</a>{:else}{part.text}{/if}{/each}</div>{/if}
  </li>
{/snippet}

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

{#each blocks as b (b.kind)}
  {@const p = prompt(b.kind === "prevention" ? "recommend_prevention" : "recommend_specific")}
  <section class="panel">
    <div class="head">
      <h2>{t(`recommendations.${b.kind}`)}</h2>
      {#if p}<CopyPrompt prompt={p} text={t(b.latest ? "recommendations.copy_refresh" : "recommendations.copy_new")} primary={!b.latest || b.stale} {onseen} />{/if}
    </div>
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

<p class="muted small">{t("recommendations.privacy_note")}</p>

<style>
  section.panel { margin: 1rem 0; }
  h2 { margin: 0; }
  .head { display: flex; justify-content: space-between; align-items: center; gap: 1rem; flex-wrap: wrap; margin-bottom: 0.5rem; }
  .urgent-block { border-color: var(--danger); background: var(--danger-soft); }
  .urgent-block h2 { color: var(--danger); margin-bottom: 0.5rem; }
  .list li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
  .notes { margin-top: 0.2rem; overflow-wrap: anywhere; }
  .notes a { color: var(--accent); }
  .late, .urgent { color: var(--danger); font-weight: 600; }
  .badge.stale { background: var(--warn-soft); color: var(--warn); margin-left: 0.4rem; }
</style>
