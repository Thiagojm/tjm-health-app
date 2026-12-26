<script lang="ts">
  // The next-step card of Início (simpler navigation spec §4.4).
  import type { Prompt } from "$lib/api";
  import { fmtDate, t, type Key } from "$lib/i18n";
  import { SETUP, type NextStep } from "$lib/nextStep";
  import AgentRequest from "./AgentRequest.svelte";

  let { step, request, onopen, ontab }: {
    step: NextStep;
    /** The catalog entry of `step.request`, when loaded. */
    request: Prompt | undefined;
    onopen: (path: string) => void;
    ontab: (tab: string) => void;
  } = $props();

  const kicker = $derived(
    step.state === "setup"
      ? t("next.setup.kicker", { done: step.done, total: SETUP.length })
      : t(`next.${step.state}.kicker` as Key),
  );
  const title = $derived.by(() => {
    switch (step.state) {
      case "urgent":
      case "overdue": return step.action.action;
      case "setup": return t(`next.setup.${step.step}.title` as Key);
      case "inbox": return step.count === 1 ? t("next.inbox.one") : t("next.inbox.many", { count: step.count });
      case "analysis": return step.first ? t("next.analysis.first") : t("next.analysis.new");
      case "clear": return t("next.clear.title");
    }
  });
  const text = $derived.by(() => {
    switch (step.state) {
      case "setup": return t(`next.setup.${step.step}.text` as Key);
      case "overdue": return t("next.overdue.text", { date: fmtDate(step.action.due) });
      default: return t(`next.${step.state}.text` as Key);
    }
  });
</script>

<section class="panel next" class:urgent={step.state === "urgent"} aria-labelledby="next-title">
  <p class="kicker">{kicker}</p>
  <h2 id="next-title">{title}</h2>
  <p>{text}</p>
  {#if request}<div class="say"><AgentRequest prompt={request} primary={step.state !== "urgent"} /></div>{/if}
  <div class="row">
    {#if step.state === "urgent"}
      {@const source = step.action.source}
      {#if source}
        <button class="primary" onclick={() => onopen(source)}>{t("next.urgent.source")}</button>
      {/if}
      {#if !source || step.more}
        <button onclick={() => ontab("recommendations")}>
          {step.more === 0 ? t("next.see_recommendations") : step.more === 1 ? t("next.urgent.more.one") : t("next.urgent.more.many", { count: step.more })}
        </button>
      {/if}
    {:else if step.state === "setup"}
      <button onclick={() => ontab("start")}>{t("next.setup.see", { total: SETUP.length })}</button>
    {:else if step.state === "inbox"}
      <button onclick={() => ontab("inbox")}>{t("next.inbox.see")}</button>
    {:else if step.state === "overdue"}
      <button onclick={() => ontab("recommendations")}>{t("next.see_recommendations")}</button>
    {:else if step.state === "analysis"}
      <button onclick={() => ontab("exams")}>{t("next.analysis.see")}</button>
    {/if}
  </div>
</section>

<style>
  .next { padding: 1.3rem 1.4rem; background: var(--brand-50); border-color: var(--brand-600); }
  .next.urgent { background: var(--danger-soft); border-color: var(--danger); }
  p { margin: 0; }
  .kicker { font-size: 0.88rem; font-weight: 600; color: var(--brand-600); }
  .urgent .kicker { color: var(--danger); }
  h2 { margin: 0.15rem 0 0.3rem; font-size: 1.3rem; }
  .say { margin-top: 1rem; padding: 0.6rem 0.8rem; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); }
  .row:not(:empty) { margin-top: 1rem; }
</style>
