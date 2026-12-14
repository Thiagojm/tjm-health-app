<script lang="ts">
  // Empty list or view (visual redesign spec R10): icon, title, guidance and
  // the next step when there is one.
  import type { Snippet } from "svelte";
  import type { Icon } from "$lib/icons";

  let { icon: IconC, title, children, action, compact = false }: {
    icon: Icon;
    title: string;
    children?: Snippet;
    action?: { label: string; run: () => void };
    /** Smaller, for a list inside a card. */
    compact?: boolean;
  } = $props();
</script>

<div class="empty" class:compact>
  <span class="ico" aria-hidden="true"><IconC size={compact ? 20 : 26} /></span>
  <p class="title">{title}</p>
  {#if children}<p class="text">{@render children()}</p>{/if}
  {#if action}<button class="primary" onclick={action.run}>{action.label}</button>{/if}
</div>

<style>
  .empty {
    display: flex; flex-direction: column; align-items: center; text-align: center; gap: 0.35rem;
    padding: 2.25rem 1.5rem; border: 1px dashed var(--line-strong); border-radius: var(--radius-md); background: var(--surface);
  }
  .empty.compact { padding: 1rem; border: none; background: transparent; }
  .ico { display: grid; place-items: center; width: 3.2rem; height: 3.2rem; border-radius: 50%; background: var(--brand-50); color: var(--brand-600); margin-bottom: 0.35rem; }
  .compact .ico { width: 2.4rem; height: 2.4rem; }
  .title { margin: 0; font-weight: 620; }
  .text { margin: 0; color: var(--muted); max-width: 34rem; font-size: 0.92rem; }
  button { margin-top: 0.6rem; }
</style>
