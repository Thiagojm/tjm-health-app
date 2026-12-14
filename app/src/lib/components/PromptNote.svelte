<script lang="ts">
  // Spec R15: the agent requests stay in the record's language; say so when
  // the UI language differs.
  import { locale, t, tCode } from "$lib/i18n";

  let { language }: { language: string | undefined } = $props();
</script>

{#if language && language !== locale.current}
  <p class="muted small">{t("language.prompts_note", { language: tCode(`language.${language}`, undefined, language) })}</p>
{/if}
