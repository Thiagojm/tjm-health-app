<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText, type Choice, type PlanView, type Report, type UpgradeStatus } from "$lib/api";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";

  let { status, ondone, oncancel }: { status: UpgradeStatus; ondone: () => void; oncancel: () => void } = $props();

  let plan = $state<PlanView | null>(null);
  let report = $state<Report | null>(null);
  let busy = $state(false);
  let error = $state("");

  onMount(async () => {
    try {
      plan = await api.planUpgrade();
    } catch (e) {
      error = errorText(e);
    }
  });

  const review = $derived(plan ? plan.items.filter((i) => i.needs_review).length : 0);
  const auto = $derived(plan ? plan.items.filter((i) => i.writes && !i.needs_review).length : 0);

  async function apply(choices: Record<string, Choice>) {
    busy = true;
    error = "";
    try {
      report = await api.applyPlan(choices, null);
      plan = null;
      ondone();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function cancel() {
    await api.cancelPlan().catch(() => {});
    oncancel();
  }
</script>

<h2>Atualizar o método</h2>
{#if report}
  <p>Atualização para o método {status.to} concluída.</p>
  <ReportView {report} />
  <div class="actions"><button class="primary" onclick={oncancel}>Voltar ao painel</button></div>
{:else if plan}
  <p>
    Este registro usa o método <strong>{status.from}</strong>; este app traz o método <strong>{status.to}</strong>.
    {auto} arquivo(s) que você não editou serão atualizados automaticamente{#if review}, e {review} precisa(m) da sua decisão{/if}.
    Cancelar não altera nada; o painel continua funcionando com o método atual.
  </p>
  <PlanPreview {plan} {busy} onapply={apply} oncancel={cancel} />
{:else if !error}
  <p class="muted">Calculando as alterações…</p>
{/if}
{#if error}
  <div class="error">{error}</div>
  <div class="actions"><button onclick={cancel}>Voltar</button></div>
{/if}
