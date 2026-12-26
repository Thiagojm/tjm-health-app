<script lang="ts">
  // "Início" (simpler navigation spec §4.4): one next step, a few open
  // actions and the newest items of the record.
  import type { PersonData, Prompt } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";
  import { homeActions, type NextStep } from "$lib/nextStep";
  import { ALERT_ICON, KIND_ICON, UI_ICON } from "$lib/icons";
  import AgentRequest from "./AgentRequest.svelte";
  import EmptyState from "./EmptyState.svelte";
  import NextStepCard from "./NextStep.svelte";

  let {
    data,
    step,
    prompt,
    onopen,
    ontab,
    onhistory,
  }: {
    data: PersonData;
    step: NextStep;
    /** Request of the catalog by key, when loaded. */
    prompt: (key: string) => Prompt | undefined;
    onopen: (path: string) => void;
    ontab: (tab: string) => void;
    /** Opens the full timeline in place. */
    onhistory: () => void;
  } = $props();
  let showViolations = $state(false);

  const actions = $derived(homeActions(data, step));
  /** Nothing to list yet: one sentence replaces both lists. */
  const empty = $derived(!data.actions.length && !data.timeline.length);
  const fix = $derived(prompt("fix_validation"));
  const LateIcon = ALERT_ICON.warn;
</script>

<div class="home">
  <NextStepCard {step} request={step.request ? prompt(step.request) : undefined} {onopen} {ontab} />

  {#if data.violations.length}
    <section class="error">
      {t("overview.violations", { count: data.violations.length })}
      <button class="link" aria-expanded={showViolations} onclick={() => (showViolations = !showViolations)}>
        {showViolations ? t("overview.hide") : t("overview.show_list")}
      </button>
      {#if showViolations}<pre class="violations">{data.violations.join("\n")}</pre>{/if}
      {#if fix}<div class="fix"><AgentRequest prompt={fix} /></div>{/if}
    </section>
  {/if}

  {#if empty}
    <section class="panel">
      <h2>{t("overview.empty.title")}</h2>
      <p class="muted">{t("overview.empty.text")}</p>
    </section>
  {:else}
    <section class="panel">
      <div class="head">
        <h2>{t("overview.actions")}</h2>
        {#if data.actions.length}
          <button class="link" onclick={() => ontab("recommendations")}>{t("overview.see_all_actions", { count: data.actions.length })}</button>
        {/if}
      </div>
      {#if actions.length}
        <ul class="plain list">
          {#each actions as a (a.id)}
            <li>
              <div>{a.action}</div>
              <div class="muted small">
                {#if a.priority === "urgent"}<span class="late">{label("priority", a.priority)}</span>{#if a.due}{" · "}{/if}{/if}
                {#if a.due}<span class:late={a.overdue}>{#if a.overdue}<LateIcon size={14} aria-hidden="true" class="inline-icon" />{/if}{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>{:else if a.priority !== "urgent"}{t("overview.no_due")}{/if}
              </div>
            </li>
          {/each}
        </ul>
      {:else if data.actions.length}
        <p class="muted">{t("overview.no_other_actions")}</p>
      {:else}
        <EmptyState compact icon={UI_ICON.actions} title={t("overview.no_actions")} />
      {/if}
    </section>

    <section class="panel">
      <div class="head">
        <h2>{t("overview.news")}</h2>
        {#if data.timeline.length}<button class="link" onclick={onhistory}>{t("overview.see_history")}</button>{/if}
      </div>
      {#if data.timeline.length === 0}
        <p class="muted">{t("common.nothing_yet")}</p>
      {:else}
        <ul class="plain list">
          {#each data.timeline.slice(0, 3) as item}
            {@const path = item.path}
            {@const KindIcon = KIND_ICON[item.kind] ?? KIND_ICON.other}
            <li class="event">
              <span class="kind" aria-hidden="true"><KindIcon size={16} /></span>
              <span>
                <span class="muted small">{fmtDate(item.date)} · {label("kind", item.kind)}</span><br />
                {#if path}<button class="link" onclick={() => onopen(path)}>{item.title}</button>{:else}{item.title}{/if}
              </span>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
</div>

<style>
  .home { display: grid; gap: 1.1rem; }
  .home > :global(section) { margin: 0; }
  .head { display: flex; flex-wrap: wrap; gap: 0.3rem 1rem; align-items: baseline; justify-content: space-between; }
  h2 { margin: 0; font-size: 1.1rem; }
  p { margin: 0.4rem 0 0; }
  .list { margin-top: 0.4rem; }
  .list li { padding: 0.6rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; padding-bottom: 0; }
  .small { font-size: 0.85rem; }
  .late { color: var(--danger); font-weight: 600; }
  :global(.inline-icon) { vertical-align: -2px; margin-right: 0.2rem; }
  .event { display: flex; gap: 0.7rem; align-items: flex-start; }
  .kind { flex: none; display: grid; place-items: center; width: 1.9rem; height: 1.9rem; border-radius: 50%; background: var(--brand-50); color: var(--brand-600); margin-top: 0.15rem; }
  .violations { white-space: pre-wrap; font-size: 0.8rem; max-height: 16rem; overflow: auto; }
  .fix { margin-top: 0.6rem; color: var(--text); }
</style>
