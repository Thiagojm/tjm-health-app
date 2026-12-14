<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type CopyResult, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import CopyPrompt from "./CopyPrompt.svelte";

  let {
    readOnly,
    count,
    results,
    oncopy,
    prompt,
    onseen,
  }: {
    readOnly: boolean;
    count: number;
    results: CopyResult[];
    oncopy: (paths: string[]) => void;
    /** The `import_inbox` prompt, when loaded. */
    prompt: Prompt | undefined;
    onseen: (p: Prompt) => void;
  } = $props();
  let error = $state("");

  async function pick() {
    try {
      const p = await openDialog({ multiple: true, title: t("inbox.pick_title") });
      if (Array.isArray(p) && p.length) oncopy(p);
      else if (typeof p === "string") oncopy([p]);
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<h2>{t("inbox.title")}</h2>
<p>
  {t("inbox.intro.a")} <strong>{t("inbox.intro.copies")}</strong> {t("inbox.intro.b")}
  <code>inbox/</code>{t("inbox.intro.c")}
</p>
<p class="muted">{t("inbox.count.a", { count })} <code>inbox/</code> {t("inbox.count.b")}</p>
<div class="drop" class:disabled={readOnly}>
  {#if readOnly}
    {t("inbox.read_only")}
  {:else}
    {t("inbox.drop")}
    <div><button onclick={pick}>{t("inbox.add")}</button></div>
  {/if}
</div>
{#if results.length}
  <ul class="plain results">
    {#each results as r}
      <li class:err={r.error}>
        {#if r.error}✗ {r.source}: {errorText(r.error)}{:else}✓ inbox/{r.name}{/if}
      </li>
    {/each}
  </ul>
{/if}
{#if count > 0 && prompt}
  <div class="row import">
    <span>{t("inbox.import")}</span>
    <CopyPrompt {prompt} text={t("inbox.import_copy")} primary {onseen} />
  </div>
{/if}
{#if error}<div class="error">{error}</div>{/if}

<style>
  .import { margin: 1rem 0; }
  .drop { border: 2px dashed var(--line); border-radius: 10px; padding: 2rem; text-align: center; color: var(--muted); margin: 1rem 0; }
  .drop div { margin-top: 0.75rem; }
  .drop.disabled { background: var(--surface-2); }
  .results li { padding: 0.15rem 0; font-size: 0.9rem; }
  .results li.err { color: var(--danger); }
</style>
