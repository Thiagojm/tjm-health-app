<script lang="ts">
  import type { TimelineItem } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";
  import { KIND_ICON, NAV_ICON } from "$lib/icons";
  import EmptyState from "./EmptyState.svelte";

  let { items, onopen, onstart }: { items: TimelineItem[]; onopen: (path: string) => void; onstart?: () => void } = $props();
</script>

{#if items.length === 0}
  <EmptyState icon={NAV_ICON.timeline} title={t("empty.timeline.title")} action={onstart && { label: t("empty.go_start"), run: onstart }}>
    {t("common.nothing_yet")}
  </EmptyState>
{:else}
  <ul class="plain timeline">
    {#each items as item}
      {@const KindIcon = KIND_ICON[item.kind] ?? KIND_ICON.other}
      <li>
        <div class="date">{fmtDate(item.date)}</div>
        <span class="dot kind-{item.kind}" aria-hidden="true"><KindIcon size={15} /></span>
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
  .timeline { position: relative; }
  .timeline::before { content: ""; position: absolute; left: calc(7rem + 0.75rem + 0.95rem - 1px); top: 0.5rem; bottom: 0.5rem; width: 2px; background: var(--line); }
  .timeline li { position: relative; display: grid; grid-template-columns: 7rem 1.9rem 1fr; gap: 0.75rem; align-items: start; padding: 0.55rem 0; }
  .date { padding-top: 0.3rem; }
  .dot { display: grid; place-items: center; width: 1.9rem; height: 1.9rem; border-radius: 50%; background: var(--surface); border: 2px solid var(--brand-100); color: var(--brand-600); z-index: 1; }
  .dot.kind-analysis, .dot.kind-question { color: var(--ai); border-color: var(--ai-soft); }
  .timeline li > div:last-child { padding-top: 0.3rem; }
  .date { color: var(--muted); font-variant-numeric: tabular-nums; }
  .small { font-size: 0.85rem; }
  .badge { margin-right: 0.35rem; }
  .badge.kind-analysis, .badge.kind-question { background: var(--ai-soft); color: var(--ai); }
</style>
