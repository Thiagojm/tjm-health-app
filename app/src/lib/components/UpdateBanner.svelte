<script lang="ts">
  import { api } from "$lib/api";
  import { update } from "$lib/update.svelte";
  import { t } from "$lib/i18n";
</script>

{#if update.available && !update.dismissed}
  {@const u = update.available}
  <div class="update">
    {#if update.installing}
      <span>{t("update.installing", { version: u.version })}</span>
    {:else}
      <span>{t("update.available", { version: u.version })}</span>
      <span class="actions">
        {#if u.can_install}
          <button class="primary" onclick={() => update.install()}>{t("update.install_now")}</button>
        {:else}
          <button class="primary" onclick={() => api.openExternal(u.releases_url)}>{t("update.download")}</button>
        {/if}
        <button onclick={() => (update.dismissed = true)}>{t("update.not_now")}</button>
      </span>
    {/if}
    {#if update.error}<span class="err">{update.error}</span>{/if}
  </div>
{/if}

<style>
  .update { margin: 0; border-radius: 0; padding: 0.6rem 1.25rem; display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; background: #eef5f2; border-bottom: 1px solid var(--line); }
  .update .actions { display: flex; gap: 0.5rem; margin: 0; }
  .err { color: #a33; flex-basis: 100%; }
</style>
