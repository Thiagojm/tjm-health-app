<script lang="ts">
  // Color theme picker (visual redesign spec R13): switches at once and saves
  // the choice; "system" follows the OS.
  import { api, errorText } from "$lib/api";
  import { t } from "$lib/i18n";
  import { setTheme, theme, THEMES } from "$lib/theme.svelte";

  let error = $state("");

  async function pick(e: Event) {
    const choice = (e.currentTarget as HTMLSelectElement).value;
    setTheme(choice);
    error = "";
    try {
      await api.setUiTheme(choice);
    } catch (err) {
      error = errorText(err);
    }
  }
</script>

<label class="row theme">
  {t("theme.label")}
  <select value={theme.choice} onchange={pick}>
    {#each THEMES as c}<option value={c}>{t(`theme.${c}`)}</option>{/each}
  </select>
</label>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .theme { gap: 0.5rem; }
</style>
