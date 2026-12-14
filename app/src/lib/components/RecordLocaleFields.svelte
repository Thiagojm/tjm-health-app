<script lang="ts" module>
  // Record language and country (roadmap Phase 4C, R16): the method files are
  // written in the language and the number format follows it.
  export const RECORD_LANGUAGES = ["pt-BR", "en"] as const;
  export const COUNTRIES = ["BR", "US", "GB", "PT", "other"] as const;
  /** Default country of a record language. */
  export function defaultCountry(language: string): string {
    return language === "pt-BR" ? "BR" : "US";
  }
</script>

<script lang="ts">
  import { label, t } from "$lib/i18n";

  let {
    language = $bindable(),
    country = $bindable(),
    disabled = false,
  }: { language: string; country: string; disabled?: boolean } = $props();
  /** The user picked a country: a language change no longer moves it. */
  let countryTouched = $state(false);
</script>

<div class="locale">
  <label class="row">
    {t("record_locale.language")}
    <select
      bind:value={language}
      {disabled}
      onchange={() => {
        if (!countryTouched) country = defaultCountry(language);
      }}
    >
      {#each RECORD_LANGUAGES as l}<option value={l}>{t(`language.${l}`)}</option>{/each}
    </select>
  </label>
  <label class="row">
    {t("record_locale.country")}
    <select bind:value={country} {disabled} onchange={() => (countryTouched = true)}>
      {#each COUNTRIES as c}<option value={c}>{label("country", c)}</option>{/each}
    </select>
  </label>
  <p class="muted">{t("record_locale.note")}</p>
</div>

<style>
  .locale { display: grid; gap: 0.4rem; margin-top: 0.5rem; }
  .locale .row { gap: 0.5rem; }
</style>
