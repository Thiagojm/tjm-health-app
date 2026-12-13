<script lang="ts">
  // "+ Pessoa" (roadmap phase 2 spec §4.3): the person form, then the same
  // plan flow as Settings (automatic apply or preview).
  import { api } from "$lib/api";
  import { t } from "$lib/i18n";
  import { PlanRunner } from "$lib/plan.svelte";
  import PersonForm, { validPersonId } from "./PersonForm.svelte";
  import PlanPreview from "./PlanPreview.svelte";

  let { onadded, oncancel }: { onadded: (id: string) => void | Promise<void>; oncancel: () => void } = $props();

  let name = $state("");
  let id = $state("");
  const runner = new PlanRunner(() => onadded(id));
</script>

{#if runner.plan}
  <h2>{t("common.preview_title")}</h2>
  <PlanPreview plan={runner.plan} busy={runner.busy} onapply={(c) => runner.apply(c)} oncancel={() => runner.cancel()} />
{:else}
  <div class="panel">
    <h2>{t("person.add_title")}</h2>
    <p>{t("person.add_text")}</p>
    <PersonForm bind:name bind:id disabled={runner.busy} />
    <div class="actions">
      <button onclick={oncancel} disabled={runner.busy}>{t("common.cancel")}</button>
      <button
        class="primary"
        disabled={runner.busy || !name.trim() || !validPersonId(id)}
        onclick={() => runner.run(() => api.planAddPerson(id, name.trim()))}
      >{t("person.add_submit")}</button>
    </div>
  </div>
{/if}
{#if runner.error}<div class="error">{runner.error}</div>{/if}
