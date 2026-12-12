<script lang="ts">
  import type { AppStateView } from "$lib/api";
  let {
    state,
    oncreate,
    onpick,
    onopen,
  }: {
    state: AppStateView;
    oncreate: () => void;
    onpick: () => void;
    onopen: (path: string) => void;
  } = $props();
</script>

<div class="panel">
  <h1>Registro de Saúde</h1>
  <p>Organize prontuário, exames e análises numa pasta sua, mantida pelo seu agente de IA.</p>
  <div class="row start">
    <button class="primary" onclick={oncreate}>Criar um registro novo</button>
    <button onclick={onpick}>Abrir um registro existente…</button>
  </div>
  {#if state.recent.length}
    <h2>Recentes</h2>
    <ul class="plain">
      {#each state.recent as r}
        <li>
          <button class="link" disabled={!r.exists} onclick={() => onopen(r.path)}>{r.path}</button>
          {#if !r.exists}<span class="muted"> (não encontrado)</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .start { margin-top: 1rem; }
  li { margin: 0.3rem 0; }
</style>
