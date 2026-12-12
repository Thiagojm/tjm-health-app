<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { api, errorText, type CopyResult, type RecordInfo } from "$lib/api";
  import FirstSteps from "./FirstSteps.svelte";
  import Inbox from "./Inbox.svelte";
  import Settings from "./Settings.svelte";
  import About from "./About.svelte";

  let { initial, version, onclose }: { initial: RecordInfo; version: string; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let info: RecordInfo = $state(initial);
  // svelte-ignore state_referenced_locally
  let person = $state(initial.people[0]?.id ?? "");
  let tab = $state("start");
  let results: CopyResult[] = $state([]);
  let dragging = $state(false);
  let error = $state("");
  let unlisten: (() => void) | undefined;

  async function refresh() {
    try {
      info = await api.recordInfo();
      if (!info.people.some((p) => p.id === person)) person = info.people[0]?.id ?? "";
    } catch (e) {
      error = errorText(e);
    }
  }

  async function copy(paths: string[]) {
    if (info.read_only) return;
    try {
      results = await api.copyToInbox(paths);
      tab = "inbox";
      await refresh();
    } catch (e) {
      error = errorText(e);
    }
  }

  onMount(async () => {
    unlisten = await getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "over" || e.payload.type === "enter") dragging = !info.read_only;
      else if (e.payload.type === "leave") dragging = false;
      else if (e.payload.type === "drop") {
        dragging = false;
        copy(e.payload.paths);
      }
    });
  });
  onDestroy(() => unlisten?.());

  const tabs = $derived([
    ["start", "Primeiros passos"],
    ["inbox", `Inbox (${info.inbox_count})`],
    ["validation", `Validação (${info.violations.length})`],
    ["settings", "Configurações"],
    ["about", "Sobre"],
  ]);
</script>

<header>
  <div class="row">
    <strong>Registro de Saúde</strong>
    <code class="path" title={info.root}>{info.root}</code>
  </div>
  <div class="row">
    {#if info.people.length > 1}
      <select bind:value={person} aria-label="Pessoa">
        {#each info.people as p}<option value={p.id}>{p.name}</option>{/each}
      </select>
    {:else if info.people.length === 1}
      <span>{info.people[0].name}</span>
    {/if}
    <button onclick={() => api.openFolder()}>Abrir pasta</button>
    <button onclick={onclose}>Trocar registro</button>
  </div>
</header>

{#if info.read_only}
  <div class="warn banner">
    <strong>Somente leitura.</strong> Esta pasta foi gravada por uma versão mais nova do app; atualize o app.
    Instalação, atualização e cópia para a inbox estão desativadas.
    {#if info.read_only_reason}<div class="muted">{info.read_only_reason}</div>{/if}
  </div>
{/if}

<nav>
  {#each tabs as [key, label]}
    <button class:active={tab === key} onclick={() => (tab = key)}>{label}</button>
  {/each}
</nav>

<main class="page">
  {#if tab === "start"}
    {#if person}<FirstSteps {person} />{:else}<p>Nenhuma pessoa em <code>people/</code>.</p>{/if}
  {:else if tab === "inbox"}
    <Inbox readOnly={info.read_only} count={info.inbox_count} {results} oncopy={copy} />
  {:else if tab === "validation"}
    <h2>Validação</h2>
    {#if info.read_only}
      <p>A validação não roda em modo somente leitura.</p>
    {:else if info.violations.length}
      <p>O validador encontrou {info.violations.length} problema(s). Peça ao agente para corrigi-los.</p>
      <pre>{info.violations.join("\n")}</pre>
    {:else}
      <div class="ok">Nenhum problema encontrado.</div>
    {/if}
    <button onclick={refresh}>Validar de novo</button>
  {:else if tab === "settings"}
    <Settings {info} onchanged={refresh} />
  {:else}
    <About {version} />
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</main>

{#if dragging}<div class="dropzone">Solte para copiar para a inbox</div>{/if}

<style>
  header { display: flex; justify-content: space-between; align-items: center; gap: 1rem; padding: 0.6rem 1.25rem; background: var(--panel); border-bottom: 1px solid var(--line); flex-wrap: wrap; }
  .path { color: var(--muted); max-width: 32rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  nav { display: flex; gap: 0.25rem; padding: 0.5rem 1.25rem 0; border-bottom: 1px solid var(--line); background: var(--panel); }
  nav button { border: none; border-bottom: 2px solid transparent; border-radius: 0; background: none; }
  nav button.active { border-bottom-color: var(--accent); color: var(--accent); }
  .banner { margin: 0; border-radius: 0; padding: 0.6rem 1.25rem; }
  pre { background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 0.75rem; white-space: pre-wrap; }
  .dropzone { position: fixed; inset: 0; background: rgba(47, 111, 94, 0.15); border: 4px dashed var(--accent); display: grid; place-items: center; font-size: 1.4rem; color: var(--accent); pointer-events: none; }
</style>
