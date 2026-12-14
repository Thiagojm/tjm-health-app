<script lang="ts">
  import type { AppStateView } from "$lib/api";
  import { t } from "$lib/i18n";
  import LanguageSelect from "./LanguageSelect.svelte";
  let {
    state,
    oncreate,
    onpick,
    onopen,
    ondemo,
  }: {
    state: AppStateView;
    oncreate: () => void;
    ondemo: () => void;
    onpick: () => void;
    onopen: (path: string) => void;
  } = $props();
</script>

<div class="panel">
  <h1>{t("app.name")}</h1>
  <p>{t("home.tagline")}</p>
  <div class="row start">
    <button class="primary" onclick={oncreate}>{t("home.create")}</button>
    <button onclick={onpick}>{t("home.open")}</button>
    <button onclick={ondemo}>{t("home.demo")}</button>
  </div>
  <p class="muted small">{t("home.demo_text")}</p>
  <LanguageSelect />
  {#if state.recent.length}
    <h2>{t("home.recent")}</h2>
    <ul class="plain">
      {#each state.recent as r}
        <li>
          <button class="link" disabled={!r.exists} onclick={() => onopen(r.path)}>{r.path}</button>
          {#if !r.exists}<span class="muted"> {t("home.not_found")}</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .start { margin-top: 1rem; }
  li { margin: 0.3rem 0; }
</style>
