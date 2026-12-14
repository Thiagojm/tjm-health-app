<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { api, errorText, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import { demo } from "$lib/demo.svelte";

  let {
    prompt,
    text,
    primary = false,
    onseen,
  }: {
    prompt: Prompt;
    /** Button text; defaults to "Copiar pedido". */
    text?: string;
    primary?: boolean;
    onseen: (p: Prompt) => void;
  } = $props();
  let copied = $state(false);
  let error = $state("");

  async function copy() {
    try {
      await writeText(prompt.text);
      copied = true;
      setTimeout(() => (copied = false), 2000);
      error = "";
    } catch (e) {
      error = errorText(e);
      return;
    }
    // Badges belong to the user's own records: the demo leaves them alone.
    if (!demo.active && prompt.seen !== prompt.hash) {
      // The badge is a convenience: a failed save only keeps it showing.
      await api.markPromptSeen(prompt.key, prompt.hash).catch(() => {});
      onseen(prompt);
    }
  }
</script>

<button class:primary onclick={copy}>{copied ? t("start.copied") : (text ?? t("start.copy"))}</button>
{#if error}<span class="error">{error}</span>{/if}
