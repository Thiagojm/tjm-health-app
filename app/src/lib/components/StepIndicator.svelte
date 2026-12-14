<script lang="ts">
  // Wizard progress (visual redesign spec R12): numbered circles joined by a
  // line; done steps show a check. The text stays for screen readers.
  import { t } from "$lib/i18n";
  import { UI_ICON } from "$lib/icons";

  let { step, total }: { step: number; total: number } = $props();
  const Done = UI_ICON.done;
</script>

<div class="steps" role="img" aria-label={t("create.step", { n: step, total })}>
  {#each { length: total }, i}
    {@const n = i + 1}
    {#if i > 0}<span class="bar" class:done={n <= step} aria-hidden="true"></span>{/if}
    <span class="dot" class:done={n < step} class:current={n === step} aria-hidden="true">
      {#if n < step}<Done size={15} strokeWidth={3} />{:else}{n}{/if}
    </span>
  {/each}
</div>

<style>
  .steps { display: flex; align-items: center; margin: 0.25rem 0 1.25rem; max-width: 26rem; }
  .dot {
    flex: none; display: grid; place-items: center; width: 1.9rem; height: 1.9rem; border-radius: 50%;
    border: 2px solid var(--line-strong); background: var(--surface); color: var(--muted); font-size: 0.85rem; font-weight: 600;
  }
  .dot.current { border-color: var(--brand-600); color: var(--brand-700); box-shadow: 0 0 0 4px var(--brand-50); }
  .dot.done { border-color: var(--brand-600); background: var(--brand-600); color: var(--on-brand); }
  .bar { flex: 1; height: 2px; background: var(--line-strong); }
  .bar.done { background: var(--brand-600); }
</style>
