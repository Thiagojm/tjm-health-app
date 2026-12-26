<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type CopyResult, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import { UI_ICON } from "$lib/icons";
  import AgentRequest from "./AgentRequest.svelte";

  let {
    readOnly,
    files,
    results,
    oncopy,
    prompt,
  }: {
    readOnly: boolean;
    /** Names of the waiting files. */
    files: string[];
    results: CopyResult[];
    oncopy: (paths: string[]) => void;
    /** The `import_inbox` prompt, when loaded. */
    prompt: Prompt | undefined;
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

<p>
  {t("inbox.intro.a")} <strong>{t("inbox.intro.copies")}</strong> {t("inbox.intro.b")}
  <code>inbox/</code>{t("inbox.intro.c")}
</p>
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
<section class="panel waiting">
  <h2>{t("inbox.waiting")}</h2>
  {#if files.length}
    <ul class="plain files">
      {#each files as name (name)}<li>{name}</li>{/each}
    </ul>
    {#if prompt}<AgentRequest {prompt} primary />{/if}
  {:else}
    <p class="muted">{t("inbox.none")}</p>
  {/if}
</section>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .waiting { margin: 1rem 0; }
  .waiting h2 { margin: 0 0 0.4rem; font-size: 1.1rem; }
  .waiting p { margin: 0; }
  .files { margin-bottom: 0.8rem; }
  .files li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); overflow-wrap: anywhere; }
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
