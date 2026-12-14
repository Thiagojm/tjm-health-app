<script lang="ts" module>
  import type { Onboarding, OnboardingState } from "$lib/api";

  /** Done flags of the 4 steps (roadmap phase 2 spec §4.2). */
  export function onboardingSteps(o: Onboarding, s: OnboardingState): boolean[] {
    const blocks = Object.values(o.blocks);
    return [s.agent_done, blocks.length > 0 && blocks.every(Boolean), o.has_exams, o.has_analysis];
  }
</script>

<script lang="ts">
  // The onboarding checklist above the catalog in "Primeiros passos".
  import { api, type Prompt } from "$lib/api";
  import { t } from "$lib/i18n";
  import { badge } from "$lib/prompts";
  import CopyPrompt from "./CopyPrompt.svelte";

  let {
    progress,
    choices,
    prompts,
    onseen,
    onstate,
    ontab,
    readOnly = false,
  }: {
    progress: Onboarding;
    choices: OnboardingState;
    prompts: Prompt[];
    onseen: (p: Prompt) => void;
    onstate: (change: { agentDone?: boolean; dismissed?: boolean }) => void;
    ontab: (key: string) => void;
    /** The demo: no "Dispensar", step 1 cannot be changed. */
    readOnly?: boolean;
  } = $props();

  const steps = $derived(onboardingSteps(progress, choices));
  const done = $derived(steps.filter(Boolean).length);
  const complete = $derived(done === steps.length);
  const blocks = $derived(prompts.filter((p) => p.group === "interview"));
  const prompt = (key: string) => prompts.find((p) => p.key === key);

  // "Prontuário inicial pronto" shows once: when the last step gets done
  // while the checklist is on screen.
  let sawIncomplete = $state(false);
  $effect(() => {
    if (!complete) sawIncomplete = true;
  });
  const collapsed = $derived(complete || choices.dismissed);
  let expanded = $state(false);
</script>

{#snippet mark(ok: boolean)}
  <span class="mark" class:ok aria-label={ok ? t("onboarding.done") : t("onboarding.pending")}>{ok ? "✓" : "○"}</span>
{/snippet}

<section class="panel onboarding" aria-labelledby="onboarding-title">
  {#if complete && sawIncomplete}<div class="ok">{t("onboarding.complete")}</div>{/if}
  <div class="row head">
    <h2 id="onboarding-title">{t("onboarding.title")}</h2>
    <span class="muted">{t("onboarding.progress", { done, total: steps.length })}</span>
    <span class="spacer"></span>
    {#if collapsed}
      <button class="link" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
        {expanded ? t("onboarding.hide") : t("onboarding.show")}
      </button>
    {:else if !readOnly}
      <button onclick={() => onstate({ dismissed: true })}>{t("onboarding.dismiss")}</button>
    {/if}
  </div>

  {#if !collapsed || expanded}
    <ol class="steps">
      <li>
        <h3>{@render mark(steps[0])} {t("onboarding.agent.title")}</h3>
        <p>
          {t("onboarding.agent.text")}
          <button class="link" onclick={() => api.openFolder()}>{t("common.open_folder")}</button>
        </p>
        <label class="row">
          <input type="checkbox" checked={choices.agent_done} disabled={readOnly} onchange={(e) => onstate({ agentDone: e.currentTarget.checked })} />
          {t("onboarding.agent.done")}
        </label>
      </li>
      <li>
        <h3>{@render mark(steps[1])} {t("onboarding.interview.title")}</h3>
        <p class="muted">{t("onboarding.interview.text")}</p>
        <ul class="plain blocks">
          {#each blocks as p (p.key)}
            {@const b = badge(p)}
            <li class="row">
              {@render mark(!!progress.blocks[p.key])}
              <span class="block">
                <strong>{p.label}</strong>
                {#if b}<span class="badge pending">{t(`start.badge.${b}`)}</span>{/if}
                <span class="muted">{p.when}</span>
              </span>
              <CopyPrompt prompt={p} {onseen} />
            </li>
          {/each}
        </ul>
      </li>
      <li>
        <h3>{@render mark(steps[2])} {t("onboarding.exams.title")}</h3>
        <p>
          {t("onboarding.exams.text")}
          <button class="link" onclick={() => ontab("inbox")}>{t("onboarding.exams.inbox")}</button>
        </p>
        {#if prompt("import_inbox")}{@const p = prompt("import_inbox")!}<CopyPrompt prompt={p} {onseen} />{/if}
      </li>
      <li>
        <h3>{@render mark(steps[3])} {t("onboarding.analysis.title")}</h3>
        <p>{t("onboarding.analysis.text")}</p>
        {#if prompt("analysis")}{@const p = prompt("analysis")!}<CopyPrompt prompt={p} {onseen} />{/if}
      </li>
    </ol>
  {/if}
</section>

<style>
  .onboarding { margin-bottom: 1.5rem; }
  .head { align-items: baseline; }
  .head h2 { margin: 0; }
  .spacer { flex: 1; }
  .steps { padding-left: 1.25rem; margin: 0.75rem 0 0; }
  .steps > li { margin: 0.9rem 0; }
  .steps h3 { margin: 0 0 0.25rem; }
  .mark { display: inline-block; width: 1.2em; color: var(--muted); }
  .mark.ok { color: var(--accent); font-weight: bold; }
  .blocks > li { margin: 0.45rem 0; align-items: flex-start; flex-wrap: nowrap; }
  .block { flex: 1; display: flex; flex-wrap: wrap; gap: 0.1rem 0.5rem; align-items: baseline; }
  .block .muted { flex-basis: 100%; }
  .badge.pending { background: var(--warn-soft); color: var(--warn); }
</style>
