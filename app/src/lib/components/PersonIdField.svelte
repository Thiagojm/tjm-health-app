<script lang="ts">
  import { t } from "$lib/i18n";
  import { validPersonId } from "./PersonForm.svelte";
  import Tip from "./Tip.svelte";

  let {
    id = $bindable(),
    edited = $bindable(),
    disabled = false,
  }: { id: string; edited: boolean; disabled?: boolean } = $props();
  const input = $props.id();
</script>

<div class="field">
  <div class="field-head">
    <label for={input}>{t("person.id")}</label>
    <Tip text="tip.person_id" />
  </div>
  <input id={input} type="text" bind:value={id} oninput={() => (edited = true)} {disabled} />
</div>
{#if id && !validPersonId(id)}<div class="error">{t("common.id_invalid")}</div>{/if}
