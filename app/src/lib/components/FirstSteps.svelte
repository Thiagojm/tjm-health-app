<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { api, errorText, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";

  let { person }: { person: string } = $props();
  let prompts: Prompt[] = $state([]);
  let copied = $state("");
  let error = $state("");

  $effect(() => {
    api.prompts(person).then((p) => (prompts = p)).catch((e) => (error = errorText(e)));
  });

  async function copy(p: Prompt) {
    try {
      await writeText(p.text);
      copied = p.key;
      setTimeout(() => (copied = ""), 2000);
    } catch (e) {
      error = errorText(e);
    }
  }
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
<p class="muted">{t("start.prompts_order")}</p>
<ol class="prompts">
  {#each prompts as p}
    <li>
      <div class="row">
        <strong>{p.label}</strong>
        <button onclick={() => copy(p)}>{copied === p.key ? t("start.copied") : t("start.copy")}</button>
      </div>
      <p class="muted">{p.text}</p>
    </li>
  {/each}
</ol>
<p class="muted">
  {t("start.inbox_note")}
</p>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .prompts li { margin: 0.75rem 0; }
</style>
