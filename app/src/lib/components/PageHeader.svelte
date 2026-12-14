<script lang="ts">
  // Title block of a record tab (visual redesign spec §4.3).
  import type { Snippet } from "svelte";
  import type { Icon } from "$lib/icons";

  let { icon: IconC, title, description, actions }: {
    icon: Icon;
    title: string;
    description: string;
    actions?: Snippet;
  } = $props();
</script>

<div class="page-header">
  <span class="mark" aria-hidden="true"><IconC size={22} /></span>
  <div class="text">
    <h1>{title}</h1>
    <p class="muted">{description}</p>
  </div>
  {#if actions}<div class="tools">{@render actions()}</div>{/if}
</div>

<style>
  .page-header { display: flex; align-items: center; gap: 0.85rem; margin-bottom: 1.25rem; flex-wrap: wrap; }
  .mark { display: grid; place-items: center; width: 2.6rem; height: 2.6rem; border-radius: var(--radius-md); background: var(--brand-50); color: var(--brand-600); flex: none; }
  .text { flex: 1; min-width: 12rem; }
  h1 { margin: 0; font-size: 1.4rem; }
  p { margin: 0.1rem 0 0; }
  .tools { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
