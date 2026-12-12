<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { api, errorText, type Prompt } from "$lib/api";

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

<h2>Como usar</h2>
<p>
  O app não tem IA embutida. Quem lê os laudos e atualiza os arquivos é um agente de IA com acesso a esta
  pasta; as regras dele estão no <code>AGENTS.md</code>, que o app gerou.
</p>
<ol>
  <li>
    <strong>Claude Desktop (recomendado):</strong> abra o Claude Desktop, vá na aba <em>Code</em> e escolha
    esta pasta. <button class="link" onclick={() => api.openFolder()}>Abrir pasta</button> mostra onde ela está.
  </li>
  <li>
    <strong>Outros agentes</strong> (Codex, Cursor, Gemini CLI…): abra esta pasta no agente; ele lê o
    <code>AGENTS.md</code>.
  </li>
</ol>

<h2>Pedidos prontos</h2>
<p class="muted">Copie e cole no agente, nesta ordem: primeiro a entrevista, depois os exames, por fim a análise.</p>
<ol class="prompts">
  {#each prompts as p}
    <li>
      <div class="row">
        <strong>{p.label}</strong>
        <button onclick={() => copy(p)}>{copied === p.key ? "Copiado!" : "Copiar pedido"}</button>
      </div>
      <p class="muted">{p.text}</p>
    </li>
  {/each}
</ol>
<p class="muted">
  Para importar exames, coloque os PDFs na aba Inbox antes de usar o segundo pedido.
</p>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .prompts li { margin: 0.75rem 0; }
</style>
