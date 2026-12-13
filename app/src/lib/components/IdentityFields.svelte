<script lang="ts">
  import type { Identity } from "$lib/api";
  import { t } from "$lib/i18n";
  import Tip from "./Tip.svelte";
  let { identity = $bindable() }: { identity: Identity } = $props();
</script>

<div class="field-head note">
  <span class="muted">{t("identity.note")}</span>
  <Tip text="tip.git_identity" />
</div>
<label class="field"><span>{t("identity.name")}</span><input type="text" bind:value={identity.name} /></label>
<label class="field"><span>{t("identity.email")}</span><input type="email" bind:value={identity.email} /></label>

<style>
  .note { margin: 0.4rem 0; }
</style>
