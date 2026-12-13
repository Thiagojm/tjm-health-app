<script lang="ts" module>
  /** Same rule as `hr_core::method::is_person_id`. */
  export function validPersonId(id: string): boolean {
    return /^[a-z0-9-]+$/.test(id);
  }
</script>

<script lang="ts">
  // The person form of the create flow and of "+ Pessoa" (roadmap phase 2
  // spec §4.1): a name, and the id under "Opções avançadas", suggested from
  // the name until the user edits it.
  import { api } from "$lib/api";
  import { t } from "$lib/i18n";
  import PersonIdField from "./PersonIdField.svelte";
  import Tip from "./Tip.svelte";

  let {
    name = $bindable(),
    id = $bindable(),
    idEdited = $bindable(false),
    withId = true,
    disabled = false,
  }: {
    name: string;
    id: string;
    idEdited?: boolean;
    /** Show the id here; the create flow shows it on its summary step instead. */
    withId?: boolean;
    disabled?: boolean;
  } = $props();
  const input = $props.id();
  // Opens by itself when the id is invalid; never closes under the user.
  let advanced = $state(false);
  $effect(() => {
    if (id && !validPersonId(id)) advanced = true;
  });

  async function onName() {
    if (idEdited) return;
    const typed = name;
    const suggested = await api.suggestId(typed);
    // Ignore a late answer for an older value of the field.
    if (name === typed && !idEdited) id = suggested;
  }
</script>

<div class="field">
  <div class="field-head">
    <label for={input}>{t("common.name")}</label>
    <Tip text="tip.person_name" />
  </div>
  <input id={input} type="text" bind:value={name} oninput={onName} {disabled} />
</div>
{#if withId}
  <details class="advanced" bind:open={advanced}>
    <summary>{t("common.advanced")}</summary>
    <PersonIdField bind:id bind:edited={idEdited} {disabled} />
  </details>
{/if}
