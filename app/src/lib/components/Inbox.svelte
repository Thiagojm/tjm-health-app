<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type CopyResult, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import { UI_ICON } from "$lib/icons";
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
  const UploadIcon = UI_ICON.upload;
</script>

<h2>{t("inbox.title")}</h2>
<p>
  {t("inbox.intro.a")} <strong>{t("inbox.intro.copies")}</strong> {t("inbox.intro.b")}
  <code>inbox/</code>{t("inbox.intro.c")}
</p>
<p class="muted">{t("inbox.count.a", { count })} <code>inbox/</code> {t("inbox.count.b")}</p>
<div class="drop" class:disabled={readOnly}>
  <span class="ico" aria-hidden="true"><UploadIcon size={26} /></span>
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
  .drop {
    display: flex; flex-direction: column; align-items: center; gap: 0.4rem;
    border: 2px dashed var(--brand-100); border-radius: var(--radius-lg); background: var(--surface);
    padding: 2rem; text-align: center; color: var(--muted); margin: 1rem 0;
  }
  .drop:not(.disabled):hover { border-color: var(--brand-600); background: var(--brand-50); }
  .ico { display: grid; place-items: center; width: 3.2rem; height: 3.2rem; border-radius: 50%; background: var(--brand-50); color: var(--brand-600); }
  .drop.disabled .ico { background: var(--surface-2); color: var(--muted); }
  .drop div { margin-top: 0.75rem; }
  .drop.disabled { background: var(--surface-2); }
  .results li { padding: 0.15rem 0; font-size: 0.9rem; }
  .results li.err { color: var(--danger); }
</style>
