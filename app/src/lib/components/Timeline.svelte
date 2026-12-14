<script lang="ts">
  import type { TimelineItem } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";

  let { items, onopen }: { items: TimelineItem[]; onopen: (path: string) => void } = $props();
</script>

{#if items.length === 0}
  <p class="muted">{t("common.nothing_yet")}</p>
{:else}
  <ul class="plain timeline">
    {#each items as item}
      <li>
        <div class="date">{fmtDate(item.date)}</div>
        <div>
          <span class="badge kind-{item.kind}">{label("kind", item.kind)}</span>
          {#if item.path}
            <button class="link" onclick={() => item.path && onopen(item.path)}>{item.title}</button>
          {:else}
            {item.title}
          {/if}
          {#if item.from_timeline}<span class="muted small">{t("timeline.from_file")}</span>{/if}
          {#each item.attachments as att}
            <div><button class="link small" onclick={() => onopen(att)}>📎 {att.split("/").pop()}</button></div>
          {/each}
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .timeline li { display: grid; grid-template-columns: 7rem 1fr; gap: 0.75rem; padding: 0.55rem 0; border-bottom: 1px solid var(--line); }
  .date { color: var(--muted); font-variant-numeric: tabular-nums; }
  .small { font-size: 0.85rem; }
  .badge { margin-right: 0.35rem; }
  .badge.kind-analysis { background: var(--ai-soft); color: var(--ai); }
</style>
