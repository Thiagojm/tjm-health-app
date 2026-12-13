<script lang="ts">
  import { api, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import { badge } from "$lib/prompts";
  import CopyPrompt from "./CopyPrompt.svelte";

  let {
    prompts,
    error,
    outdated,
    onupgrade,
    onseen,
  }: {
    prompts: Prompt[];
    error: string;
    /** The folder's method is older than the app's. */
    outdated: boolean;
    onupgrade: () => void;
    onseen: (p: Prompt) => void;
  } = $props();

  const groups = ["start", "routine", "maintenance"] as const;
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
{#each groups as g}
  {@const list = prompts.filter((p) => p.group === g)}
  {#if list.length}
    <h3>{t(`start.group.${g}`)}</h3>
    {#if g === "start"}<p class="muted">{t("start.group.start_note")}</p>{/if}
    <ul class="plain prompts">
      {#each list as p (p.key)}
        {@const b = badge(p)}
        <li class="panel">
          <div class="row head">
            <strong>{p.label}</strong>
            {#if b}<span class="badge pending">{t(`start.badge.${b}`)}</span>{/if}
            <span class="spacer"></span>
            <CopyPrompt prompt={p} {onseen} />
          </div>
          <p><span class="muted">{t("start.when")}</span> {p.when}</p>
          {#if p.before}<p><span class="muted">{t("start.before")}</span> {p.before}</p>{/if}
          <p><span class="muted">{t("start.expect")}</span> {p.expect}</p>
          <details>
            <summary>{t("start.show_text")}</summary>
            <p class="text">{p.text}</p>
          </details>
        </li>
      {/each}
    </ul>
  {/if}
{/each}
{#if error}<div class="error">{error}</div>{/if}

<style>
  .prompts li { margin: 0.75rem 0; padding: 0.9rem 1.1rem; }
  .prompts p { margin: 0.35rem 0; }
  .head { align-items: center; gap: 0.5rem; }
  .spacer { flex: 1; }
  .badge.pending { background: var(--warn-soft); color: var(--warn); }
  .text { white-space: pre-wrap; }
  .outdated { display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; }
  summary { cursor: pointer; color: var(--muted); }
</style>
