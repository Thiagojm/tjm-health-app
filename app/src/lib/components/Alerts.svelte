<script lang="ts">
  import { alerts } from "$lib/alerts.svelte";
  import { t } from "$lib/i18n";
  import { ALERT_ICON } from "$lib/icons";
</script>

{#if alerts.visible.length}
  <div class="alerts" role="region" aria-label={t("alerts.region")}>
    {#each alerts.visible as a (a.id)}
      {@const Icon = ALERT_ICON[a.level]}
      <div class="alert {a.level}">
        <Icon size={18} aria-hidden="true" class="icon" />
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
  /* Visual redesign spec R11: icon and color bar per level, inside the content column. */
  .alerts { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.9rem 1.5rem 0; max-width: 1180px; margin: 0 auto; }
  .alert {
    margin: 0; padding: 0.65rem 0.9rem; display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center;
    border-radius: var(--radius-md); border: 1px solid transparent; border-left: 4px solid currentColor;
  }
  .alert :global(.icon) { flex: none; }
  .alert.info { background: var(--brand-50); color: var(--brand-700); border-color: var(--brand-100); border-left-color: var(--brand-600); }
  .alert.warn { background: var(--warn-soft); color: var(--warn); }
  .alert.urgent { background: var(--danger-soft); color: var(--danger); }
  .text { flex: 1; min-width: 12rem; color: var(--text); }
  .detail { display: block; }
  .actions { display: flex; gap: 0.5rem; margin: 0; }
  .err { color: var(--danger); flex-basis: 100%; }
</style>
