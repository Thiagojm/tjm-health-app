<script lang="ts">
  import type { Document, PersonData, Prompt } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";
  import { isAfter } from "$lib/prompts";
  import CopyPrompt from "./CopyPrompt.svelte";
  import Markdown from "./Markdown.svelte";

  let {
    data,
    latest,
    readOnly,
    onopen,
    ontab,
    analysis,
    onseen,
    onsummary,
  }: {
    data: PersonData;
    latest: Document | null;
    readOnly: boolean;
    onopen: (path: string) => void;
    ontab: (tab: string) => void;
    /** The `analysis` prompt, when loaded. */
    analysis: Prompt | undefined;
    onseen: (p: Prompt) => void;
    /** Opens the visit summary. */
    onsummary: () => void;
  } = $props();
  let showViolations = $state(false);

  // Spec §4.4: labs newer than the newest analysis (or labs and no analysis).
  const newLabs = $derived.by(() => {
    const newest = (dates: string[]) => dates.reduce((a, b) => (isAfter(b, a) ? b : a));
    const labs = data.timeline.filter((i) => i.kind === "lab").map((i) => i.date);
    if (!labs.length) return false;
    if (!data.analyses.length) return true;
    return isAfter(newest(labs), newest(data.analyses.map((a) => a.date)));
  });
</script>

<div class="summary-bar"><button onclick={onsummary}>{t("summary.open")}</button></div>

<div class="grid">
  <section class="panel">
    <h2>{t("overview.actions")}</h2>
    {#if data.actions.length === 0}
      <p class="muted">{t("overview.no_actions")}</p>
    {:else}
      <ul class="plain list">
        {#each data.actions as a (a.id)}
          <li>
            <div class="row">
              <span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>
              <strong>{a.action}</strong>
            </div>
            <div class="muted small">
              {label("category", a.category)} · <span class:urgent={a.priority === "urgent"}>{t("overview.priority", { priority: label("priority", a.priority) })}</span>
              {#if a.due} · <span class:late={a.overdue}>{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>{/if}
              {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("common.source")}</button>{/if}
            </div>
            {#if a.notes}<div class="muted small">{a.notes}</div>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="panel">
    <h2>{t("overview.problems")}</h2>
    {#if data.problems.length === 0}
      <p class="muted">{t("overview.no_problems")}</p>
    {:else}
      <ul class="plain list">
        {#each data.problems as p (p.id)}
          <li>
            <div class="row">
              <span class="badge {p.status}">{label("status", p.status)}</span>
              <strong>{p.title}</strong>
            </div>
            <div class="muted small">
              {p.kind === "finding" ? t("overview.finding") : t("overview.problem")} {#if p.since}· {t("overview.since", { date: fmtDate(p.since) })}{/if}
              {#if p.source} · <button class="link" onclick={() => p.source && onopen(p.source)}>{t("common.source")}</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

{#if newLabs && analysis}
  <section class="panel row new-labs">
    <span>{t("overview.new_labs")}</span>
    <CopyPrompt prompt={analysis} text={t("overview.analysis_copy")} primary {onseen} />
  </section>
{/if}

<section class="panel">
  <h2>{t("overview.latest")}</h2>
  {#if latest && data.analyses.length}
    <div class="warn">{t("ai_banner")}</div>
    <p class="muted">{fmtDate(data.analyses[0].date)} · {data.analyses[0].title}</p>
    <div class="analysis"><Markdown doc={latest} {onopen} /></div>
    {#if data.analyses.length > 1}
      <h3>{t("overview.previous")}</h3>
      <ul>
        {#each data.analyses.slice(1) as a}
          <li><button class="link" onclick={() => a.path && onopen(a.path)}>{fmtDate(a.date)} — {a.title}</button></li>
        {/each}
      </ul>
    {/if}
  {:else}
    <p class="muted">{t("overview.no_analysis")}</p>
  {/if}
</section>

<div class="grid">
  <section class="panel">
    <h2>{t("overview.validation")}</h2>
    {#if readOnly}
      <p class="muted">{t("overview.read_only")}</p>
    {:else if data.violations.length === 0}
      <div class="ok">{t("overview.valid")}</div>
    {:else}
      <div class="error">
        {t("overview.violations", { count: data.violations.length })}
        <button class="link" onclick={() => (showViolations = !showViolations)}>{showViolations ? t("overview.hide") : t("overview.show_list")}</button>
      </div>
      {#if showViolations}<pre class="violations">{data.violations.join("\n")}</pre>{/if}
    {/if}
    <p>
      <button class="link" onclick={() => ontab("inbox")}>{t("common.files_in_inbox", { count: data.inbox_count })}</button>
    </p>
  </section>

  <section class="panel">
    <h2>{t("overview.recent")}</h2>
    {#if data.timeline.length === 0}
      <p class="muted">{t("common.nothing_yet")}</p>
    {:else}
      <ul class="plain list">
        {#each data.timeline.slice(0, 5) as item}
          <li>
            <span class="muted small">{fmtDate(item.date)} · {label("kind", item.kind)}</span><br />
            {#if item.path}<button class="link" onclick={() => item.path && onopen(item.path)}>{item.title}</button>{:else}{item.title}{/if}
          </li>
        {/each}
      </ul>
      <button class="link" onclick={() => ontab("timeline")}>{t("overview.see_all")}</button>
    {/if}
  </section>
</div>

<style>
  .summary-bar { display: flex; justify-content: flex-end; margin-bottom: 0.75rem; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1rem; margin-bottom: 1rem; }
  section.panel { margin-bottom: 1rem; }
  .new-labs { justify-content: space-between; background: var(--brand-50); }
  .grid section.panel { margin-bottom: 0; }
  h2 { margin-top: 0; }
  .list li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
  .late, .urgent { color: var(--danger); font-weight: 600; }
  .badge.origin-ai { background: var(--ai-soft); color: var(--ai); }
  .badge.origin-clinician { background: var(--info-soft); color: var(--info); }
  .badge.active { background: var(--danger-soft); color: var(--danger); }
  .badge.monitoring { background: var(--warn-soft); color: var(--warn); }
  .analysis { max-height: 28rem; overflow: auto; border-top: 1px solid var(--line); padding-top: 0.5rem; }
  .violations { white-space: pre-wrap; font-size: 0.8rem; max-height: 16rem; overflow: auto; }
</style>
