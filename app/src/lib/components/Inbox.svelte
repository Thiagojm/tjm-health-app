<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type CopyResult } from "$lib/api";

  let {
    readOnly,
    count,
    results,
    oncopy,
  }: {
    readOnly: boolean;
    count: number;
    results: CopyResult[];
    oncopy: (paths: string[]) => void;
  } = $props();
  let error = $state("");

  async function pick() {
    try {
      const p = await openDialog({ multiple: true, title: "Arquivos para a inbox" });
      if (Array.isArray(p) && p.length) oncopy(p);
      else if (typeof p === "string") oncopy([p]);
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<h2>Inbox</h2>
<p>
  Arraste laudos e documentos para esta janela, ou escolha os arquivos. O app <strong>copia</strong> para
  <code>inbox/</code>; o original fica onde está. Depois peça ao agente para importar.
</p>
<p class="muted">{count} arquivo(s) na inbox. A pasta <code>inbox/</code> não entra no git.</p>
<div class="drop" class:disabled={readOnly}>
  {#if readOnly}
    Somente leitura: a cópia para a inbox está desativada.
  {:else}
    Solte os arquivos aqui
    <div><button onclick={pick}>Adicionar à inbox…</button></div>
  {/if}
</div>
{#if results.length}
  <ul class="plain results">
    {#each results as r}
      <li class:err={r.error}>
        {#if r.error}✗ {r.source}: {r.error}{:else}✓ inbox/{r.name}{/if}
      </li>
    {/each}
  </ul>
{/if}
{#if error}<div class="error">{error}</div>{/if}

<style>
  .drop { border: 2px dashed var(--line); border-radius: 10px; padding: 2rem; text-align: center; color: var(--muted); margin: 1rem 0; }
  .drop div { margin-top: 0.75rem; }
  .drop.disabled { background: #f0f0ee; }
  .results li { padding: 0.15rem 0; font-size: 0.9rem; }
  .results li.err { color: var(--danger); }
</style>
