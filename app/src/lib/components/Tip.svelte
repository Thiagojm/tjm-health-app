<script lang="ts">
  // A "?" that toggles a short explanation (roadmap phase 2 spec §4.1). Click
  // to open, not hover, so it works with touch and the keyboard.
  import { t, type Key } from "$lib/i18n";

  let { text }: { text: Key } = $props();
  let open = $state(false);
  const id = $props.id();
</script>

<span class="tip">
  <button type="button" aria-expanded={open} aria-controls={id} aria-label={t("tip.show")} onclick={() => (open = !open)}>?</button>
  <span class="tip-text muted" {id} hidden={!open}>{t(text)}</span>
</span>

<style>
  .tip { display: contents; }
  button { padding: 0 0.45rem; line-height: 1.4; font-size: 0.8rem; border-radius: 999px; color: var(--accent); }
  .tip-text { flex-basis: 100%; margin: 0.15rem 0 0.25rem; }
  .tip-text[hidden] { display: none; }
</style>
