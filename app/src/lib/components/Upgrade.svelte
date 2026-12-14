<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText, type Choice, type PlanView, type Report, type UpgradeStatus } from "$lib/api";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";
  import { t } from "$lib/i18n";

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

<h2>{t("upgrade.title")}</h2>
{#if report}
  <p>{t("upgrade.done", { to: status.to })}</p>
  <ReportView {report} />
  <div class="actions"><button class="primary" onclick={oncancel}>{t("upgrade.back_dashboard")}</button></div>
{:else if plan}
  <p>
    {#if status.schema_outdated && status.from === status.to}
      {t("upgrade.schema")}
    {:else}
      {t("upgrade.uses.a")} <strong>{status.from}</strong>{t("upgrade.uses.b")} <strong>{status.to}</strong>{t("upgrade.uses.c")}
    {/if}
    {t("upgrade.auto", { count: auto })}{#if review}{t("upgrade.review", { count: review })}{/if}{t("upgrade.cancel_note")}
  </p>
  <PlanPreview {plan} {busy} onapply={apply} oncancel={cancel} />
{:else if !error}
  <p class="muted">{t("upgrade.computing")}</p>
{/if}
{#if error}
  <div class="error">{error}</div>
  <div class="actions"><button onclick={cancel}>{t("common.back")}</button></div>
{/if}
