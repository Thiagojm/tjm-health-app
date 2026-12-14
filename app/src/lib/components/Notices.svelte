<script lang="ts">
  import { t } from "$lib/i18n";
  import LanguageSelect from "./LanguageSelect.svelte";

  const NOTICES = ["notices.0", "notices.1", "notices.2", "notices.3", "notices.4"] as const;

  /** Without `onaccept` the notices are shown for reading only ("Sobre"). */
  let { onaccept }: { onaccept?: () => void } = $props();
  let accepted = $state(false);
</script>

<ol class="notices">
  {#each NOTICES as n}
    <li>{t(n)}</li>
  {/each}
</ol>
{#if onaccept}
  <LanguageSelect />
  <label class="row accept">
    <input type="checkbox" bind:checked={accepted} />
    {t("notices.accept")}
  </label>
  <div class="actions">
    <button class="primary" disabled={!accepted} onclick={onaccept}>{t("notices.continue")}</button>
  </div>
{/if}

<style>
  .notices li { margin: 0.5rem 0; }
  .accept { margin-top: 1rem; }
</style>
