<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "$lib/api";
  import { update } from "$lib/update.svelte";
  import Notices from "./Notices.svelte";
  let { version }: { version: string } = $props();

  let enabled = $state(true);
  let checking = $state(false);
  let message = $state("");

  onMount(async () => {
    enabled = (await api.appState()).update_check;
  });

  async function toggle() {
    message = "";
    try {
      await api.setUpdateCheck(enabled);
    } catch (e) {
      message = errorText(e);
    }
  }

  async function checkNow() {
    checking = true;
    message = await update.manual();
    checking = false;
  }
</script>

<h2>Sobre</h2>
<p>Registro de Saúde, versão {version}. Código aberto (licença MIT).</p>
<h3>Atualizações</h3>
<label class="row">
  <input type="checkbox" bind:checked={enabled} onchange={toggle} />
  Verificar atualizações no GitHub ao abrir o app (no máximo uma vez por dia)
</label>
<p class="muted">A verificação baixa só a lista de versões publicadas; nenhum dado de saúde é enviado. Desligada, o app não faz nenhuma conexão de rede.</p>
<p><button onclick={checkNow} disabled={checking}>{checking ? "Verificando…" : "Verificar agora"}</button> {#if message}<span>{message}</span>{/if}</p>
<h3>Avisos</h3>
<Notices />
<p><button class="link" onclick={() => api.openLogDir()}>Abrir a pasta de logs</button> <span class="muted">(só eventos do app, sem dados de saúde)</span></p>
