<script lang="ts">
  // A short request to say to the agent, with a copy button (simpler
  // navigation spec §4.3). The text is in the record's language.
  import { onDestroy } from "svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { errorText, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";

  let {
    prompt,
    hint = false,
    say = true,
    primary = false,
  }: {
    prompt: Prompt;
    /** Also shows what the agent does with the request. */
    hint?: boolean;
    /** Shows "Diga ao seu agente:"; off inside a list of requests. */
    say?: boolean;
    primary?: boolean;
  } = $props();
  let copied = $state(false);
  let error = $state("");
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy() {
    try {
      await writeText(prompt.text);
      copied = true;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = false), 2000);
      error = "";
    } catch (e) {
      error = errorText(e);
    }
  }
  onDestroy(() => clearTimeout(timer));
</script>

<div class="request">
  <div class="line">
    <span class="words">{#if say}<span class="muted">{t("request.say")}</span>{" "}{/if}<strong>{t("request.quoted", { text: prompt.text })}</strong></span>
    <button class:primary aria-label={copied ? undefined : t("request.copy_label", { text: prompt.text })} onclick={copy}>
      {copied ? t("start.copied") : t("request.copy")}
    </button>
  </div>
  {#if hint}<p class="muted hint">{prompt.hint}</p>{/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>

<style>
  .request { flex: 1; min-width: min(16rem, 100%); }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 0.5rem 0.9rem; flex-wrap: wrap; }
  .words { flex: 1; min-width: 12rem; }
  .hint { margin: 0.2rem 0 0; font-size: 0.9rem; }
</style>
