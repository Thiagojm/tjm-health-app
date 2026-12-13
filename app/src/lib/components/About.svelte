<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "$lib/api";
  import { update } from "$lib/update.svelte";
  import { t } from "$lib/i18n";
  import Notices from "./Notices.svelte";
  let { version }: { version: string } = $props();

  let enabled = $state(true);
  let checking = $state(false);
  let message = $state("");

  onMount(async () => {
    enabled = (await api.appState()).update_check;
  });

  async function toggle() {
    message = "";
    try {
      await api.setUpdateCheck(enabled);
    } catch (e) {
      message = errorText(e);
    }
  }

  async function checkNow() {
    checking = true;
    message = await update.manual();
    checking = false;
  }
</script>

<h2>{t("about.title")}</h2>
<p>{t("about.version", { version })}</p>
<h3>{t("about.updates")}</h3>
<label class="row">
  <input type="checkbox" bind:checked={enabled} onchange={toggle} />
  {t("about.check_toggle")}
</label>
<p class="muted">{t("about.check_note")}</p>
<p><button onclick={checkNow} disabled={checking}>{checking ? t("about.checking") : t("about.check_now")}</button> {#if message}<span>{message}</span>{/if}</p>
<h3>{t("about.notices")}</h3>
<Notices />
<p><button class="link" onclick={() => api.openLogDir()}>{t("about.open_logs")}</button> <span class="muted">{t("about.logs_note")}</span></p>
