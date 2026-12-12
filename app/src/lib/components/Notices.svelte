<script lang="ts">
  import { NOTICES } from "$lib/text";

  /** Without `onaccept` the notices are shown for reading only ("Sobre"). */
  let { onaccept }: { onaccept?: () => void } = $props();
  let accepted = $state(false);
</script>

<ol class="notices">
  {#each NOTICES as n}
    <li>{n}</li>
  {/each}
</ol>
{#if onaccept}
  <label class="row accept">
    <input type="checkbox" bind:checked={accepted} />
    Li e entendi os avisos acima.
  </label>
  <div class="actions">
    <button class="primary" disabled={!accepted} onclick={onaccept}>Continuar</button>
  </div>
{/if}

<style>
  .notices li { margin: 0.5rem 0; }
  .accept { margin-top: 1rem; }
</style>
