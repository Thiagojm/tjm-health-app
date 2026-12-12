<script lang="ts">
  import type { TimelineItem } from "$lib/api";
  import { brDate, KIND_LABEL } from "$lib/text";

  let { items, onopen }: { items: TimelineItem[]; onopen: (path: string) => void } = $props();
</script>

{#if items.length === 0}
  <p class="muted">Nada registrado ainda.</p>
{:else}
  <ul class="plain timeline">
    {#each items as t}
      <li>
        <div class="date">{brDate(t.date)}</div>
        <div>
          <span class="badge kind-{t.kind}">{KIND_LABEL[t.kind] ?? t.kind}</span>
          {#if t.path}
            <button class="link" onclick={() => t.path && onopen(t.path)}>{t.title}</button>
          {:else}
            {t.title}
          {/if}
          {#if t.from_timeline}<span class="muted small">(de timeline.md)</span>{/if}
          {#each t.attachments as att}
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
  .badge.kind-analysis { background: #efe6f7; color: #6c3483; }
</style>
