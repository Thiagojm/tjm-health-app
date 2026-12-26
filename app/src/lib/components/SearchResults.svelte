<script lang="ts">
  // Search results (roadmap phase 4 spec §4.1): newest first, at most 200.
  import type { Hit, SearchResult } from "$lib/api";
  import { fmtDate, t } from "$lib/i18n";
  import { UI_ICON } from "$lib/icons";
  import EmptyState from "./EmptyState.svelte";

  let {
    query,
    result,
    searching,
    onpick,
    onclose,
  }: {
    query: string;
    result: SearchResult | null;
    searching: boolean;
    onpick: (h: Hit) => void;
    onclose: () => void;
  } = $props();

  /** Path inside the person folder (`people/<id>/` dropped). */
  const short = (path: string) => path.split("/").slice(2).join("/");
</script>

<div class="row head">
  <h2>{t("search.title", { query })}</h2>
  <button onclick={onclose}>{t("common.close")}</button>
</div>

{#if !result}
  <p class="muted">{t("search.searching")}</p>
{:else}
  <p class="muted">
    {result.hits.length === 1 ? t("search.count.one") : t("search.count.many", { count: result.hits.length })}
    {#if searching}· {t("search.searching")}{/if}
  </p>
  {#if result.hits.length === 0}<EmptyState icon={UI_ICON.noResults} title={t("search.empty")}>{t("search.empty_text")}</EmptyState>{/if}
  <ul class="hits">
    {#each result.hits as h (h.path + ":" + h.line)}
      <li>
        <button class="hit" disabled={h.kind === "other"} onclick={() => onpick(h)}>
          <span class="meta">
            <span>{h.date ? fmtDate(h.date) : t("search.no_date")}</span>
            <code>{short(h.path)}</code>
          </span>
          <span class="snippet">{h.before}{#if h.matched}<mark>{h.matched}</mark>{/if}{h.after}</span>
          {#if !h.matched}<span class="muted small">{t("search.by_analyte")}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>
  {#if result.truncated}<p class="muted">{t("search.truncated")}</p>{/if}
  {#if result.unreadable}<p class="muted">{t("search.unreadable", { count: result.unreadable })}</p>{/if}
{/if}

<style>
  .head { justify-content: space-between; align-items: center; }
  .hits { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.4rem; }
  .hit { display: grid; justify-content: stretch; gap: 0.2rem; width: 100%; text-align: left; padding: 0.5rem 0.75rem; background: var(--panel); border: 1px solid var(--line); border-radius: 6px; cursor: pointer; }
  .hit:disabled { cursor: default; opacity: 1; }
  .meta { display: flex; gap: 0.75rem; color: var(--muted); font-size: 0.85rem; }
  .snippet { overflow-wrap: anywhere; }
  mark { background: var(--highlight); color: inherit; padding: 0 1px; border-radius: 2px; }
  .small { font-size: 0.8rem; }
</style>
