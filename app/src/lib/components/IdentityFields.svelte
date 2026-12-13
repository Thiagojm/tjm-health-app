<script lang="ts">
  import type { Identity } from "$lib/api";
  import { t } from "$lib/i18n";
  let { identity = $bindable() }: { identity: Identity } = $props();
</script>

<p class="muted">{t("identity.note")}</p>
<label class="field"><span>{t("identity.name")}</span><input type="text" bind:value={identity.name} /></label>
<label class="field"><span>{t("identity.email")}</span><input type="email" bind:value={identity.email} /></label>
