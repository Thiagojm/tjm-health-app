<script lang="ts">
  import { alerts } from "$lib/alerts.svelte";
  import { t } from "$lib/i18n";
</script>

{#if alerts.visible.length}
  <div class="alerts" role="region" aria-label={t("alerts.region")}>
    {#each alerts.visible as a (a.id)}
      <div class="alert {a.level}">
        <span class="text">
          {#if a.title}<strong>{a.title}</strong>{" "}{/if}{a.text}
          {#if a.detail}<span class="muted detail">{a.detail}</span>{/if}
        </span>
        {#if a.action || a.dismissible}
          <span class="actions">
            {#if a.action}<button class="primary" onclick={a.action.run}>{a.action.label}</button>{/if}
            {#if a.dismissible}<button onclick={() => alerts.dismiss(a.id)}>{a.dismissLabel ?? t("alerts.dismiss")}</button>{/if}
          </span>
        {/if}
        {#if a.error}<span class="err">{a.error}</span>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .alert { margin: 0; border-radius: 0; padding: 0.6rem 1.25rem; display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--line); }
  .alert.info { background: var(--brand-50); color: var(--brand-700); }
  .alert.urgent { background: var(--danger-soft); color: var(--danger); border-left: 4px solid var(--danger); }
  .detail { display: block; }
  .actions { display: flex; gap: 0.5rem; }
  .err { color: var(--danger); flex-basis: 100%; }
</style>
