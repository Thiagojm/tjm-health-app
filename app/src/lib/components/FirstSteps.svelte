<script lang="ts">
  import { api, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import AgentRequest from "./AgentRequest.svelte";

  let {
    prompts,
    error,
    outdated,
    onupgrade,
  }: {
    prompts: Prompt[];
    error: string;
    /** The folder's method is older than the app's. */
    outdated: boolean;
    onupgrade: () => void;
  } = $props();
</script>

<h2>{t("start.how")}</h2>
<p>
  {t("start.how_text.a")} <code>AGENTS.md</code>{t("start.how_text.b")}
</p>
<ol>
  <li>
    <strong>{t("start.claude.title")}</strong> {t("start.claude.a")} <em>Code</em> {t("start.claude.b")}
    <button class="link" onclick={() => api.openFolder()}>{t("common.open_folder")}</button> {t("start.claude.c")}
  </li>
  <li>
    <strong>{t("start.others.title")}</strong> {t("start.others.a")}
    <code>AGENTS.md</code>{t("start.others.b")}
  </li>
</ol>

<h2>{t("start.prompts")}</h2>
<p class="muted">{t("start.prompts_intro")}</p>
{#if outdated}
  <div class="warn outdated">
    <span>{t("start.outdated")}</span>
    <button class="primary" onclick={onupgrade}>{t("shell.review_upgrade")}</button>
  </div>
{/if}
<ul class="plain panel prompts">
  {#each prompts as p (p.key)}
    <li><AgentRequest prompt={p} say={false} hint /></li>
  {/each}
</ul>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .prompts { padding: 0.3rem 1.1rem; }
  .prompts li { padding: 0.65rem 0; border-bottom: 1px solid var(--line); }
  .prompts li:last-child { border-bottom: none; }
  .outdated { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; }
</style>
