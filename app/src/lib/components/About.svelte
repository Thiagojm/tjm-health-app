<script lang="ts">
  import { api } from "$lib/api";
  import Notices from "./Notices.svelte";
  let { version }: { version: string } = $props();
</script>

<h2>Sobre</h2>
<p>Registro de Saúde, versão {version}. Código aberto (licença MIT).</p>
<h3>Avisos</h3>
<Notices />
<p><button class="link" onclick={() => api.openLogDir()}>Abrir a pasta de logs</button> <span class="muted">(só eventos do app, sem dados de saúde)</span></p>
