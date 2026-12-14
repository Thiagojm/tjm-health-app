<script lang="ts">
  // UI language picker (roadmap Phase 4B): switches at once and saves the choice.
  import { api, errorText } from "$lib/api";
  import { locale, setLocale, t, type Locale } from "$lib/i18n";

  const LOCALES: Locale[] = ["pt-BR", "en"];
  let error = $state("");

  async function pick(e: Event) {
    const l = (e.currentTarget as HTMLSelectElement).value as Locale;
    setLocale(l);
    error = "";
    try {
      await api.setUiLanguage(l);
    } catch (err) {
      error = errorText(err);
    }
  }
</script>

<label class="row language">
  {t("language.label")}
  <select value={locale.current} onchange={pick}>
    {#each LOCALES as l}<option value={l}>{t(`language.${l}`)}</option>{/each}
  </select>
</label>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .language { gap: 0.5rem; }
</style>
