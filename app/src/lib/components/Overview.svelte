<script lang="ts">
  import type { Document, PersonData, Prompt } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";
  import { isAfter } from "$lib/prompts";
  import { topActions } from "$lib/recommendations";
  import { ALERT_ICON, KIND_ICON, NAV_ICON, UI_ICON } from "$lib/icons";
  import CopyPrompt from "./CopyPrompt.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Markdown from "./Markdown.svelte";
  import StatTile from "./StatTile.svelte";

  let {
    data,
    latest,
    readOnly,
    onopen,
    ontab,
    analysis,
    question,
    onseen,
  }: {
    data: PersonData;
    latest: Document | null;
    readOnly: boolean;
    onopen: (path: string) => void;
    ontab: (tab: string) => void;
    /** The `analysis` prompt, when loaded. */
    analysis: Prompt | undefined;
    /** The `question` prompt, when loaded. */
    question: Prompt | undefined;
    onseen: (p: Prompt) => void;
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

  // Visual redesign spec §4.4: summary tiles.
  const urgent = $derived(data.actions.filter((a) => a.priority === "urgent").length);
  const overdue = $derived(data.actions.filter((a) => a.overdue).length);
  const active = $derived(data.problems.filter((p) => p.status === "active").length);
  const monitoring = $derived(data.problems.filter((p) => p.status === "monitoring").length);
  const lastLab = $derived(
    data.timeline.filter((i) => i.kind === "lab").reduce<(typeof data.timeline)[number] | null>(
      (a, b) => (a && !isAfter(b.date, a.date) ? a : b), null,
    ),
  );
  /** Actions shown on the Overview (spec R1); the rest are on Recommendations. */
  const TOP = 5;
  /** Questions shown on the Overview (spec R12). */
  const TOP_QUESTIONS = 3;
  const scrollTo = (id: string) => document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  const UrgentIcon = ALERT_ICON.urgent;
  const LateIcon = ALERT_ICON.warn;
  const BulbIcon = UI_ICON.newLabs;
</script>

<div class="tiles">
  <StatTile
    icon={UI_ICON.actions} value={String(data.actions.length)} label={t("tile.actions")}
    status={urgent ? t("tile.urgent", { count: urgent }) : overdue ? t("tile.overdue", { count: overdue }) : ""}
    tone={urgent ? "danger" : "warn"} onclick={() => scrollTo("ov-actions")}
  />
  <StatTile
    icon={UI_ICON.problems} value={String(active)} label={t("tile.problems")}
    status={monitoring ? t("tile.monitoring", { count: monitoring }) : ""} onclick={() => scrollTo("ov-problems")}
  />
  <StatTile
    icon={NAV_ICON.labs} value={lastLab ? fmtDate(lastLab.date) : "—"} label={t("tile.lab")}
    status={lastLab?.title ?? ""} onclick={() => ontab("labs")}
  />
  <StatTile
    icon={NAV_ICON.inbox} value={String(data.inbox_count)} label={t("tile.inbox")}
    status={data.inbox_count ? t("tile.inbox_ready") : ""} onclick={() => ontab("inbox")}
  />
</div>

<div class="frame">
<div class="layout">
  <div class="main">
    <section class="panel" id="ov-actions">
      <h2>{t("overview.next_actions")}</h2>
      {#if data.actions.length === 0}
        <EmptyState compact icon={UI_ICON.actions} title={t("overview.no_actions")} />
      {:else}
        <ul class="plain list">
          {#each topActions(data.actions, TOP) as a (a.id)}
            <li>
              <div class="row">
                <span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>
                <strong>{a.action}</strong>
              </div>
              <div class="muted small">
                {label("category", a.category)} · <span class:urgent={a.priority === "urgent"}>{#if a.priority === "urgent"}<UrgentIcon size={14} aria-hidden="true" class="inline-icon" />{/if}{t("overview.priority", { priority: label("priority", a.priority) })}</span>
                {#if a.due} · <span class:late={a.overdue}>{#if a.overdue}<LateIcon size={14} aria-hidden="true" class="inline-icon" />{/if}{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>{/if}
                {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("common.source")}</button>{/if}
              </div>
            </li>
          {/each}
        </ul>
        {#if data.actions.length > TOP}
          <button class="link" onclick={() => ontab("recommendations")}>{t("overview.see_all_actions", { count: data.actions.length })}</button>
        {/if}
      {/if}
    </section>
    {#if newLabs && analysis}
      <section class="row new-labs">
        <BulbIcon size={20} aria-hidden="true" />
        <span class="grow">{t("overview.new_labs")}</span>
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
        <EmptyState compact icon={KIND_ICON.analysis} title={t("overview.no_analysis")} />
      {/if}
    </section>
  </div>

  <div class="side">
    <section class="panel" id="ov-problems">
      <h2>{t("overview.problems")}</h2>
      {#if data.problems.length === 0}
        <EmptyState compact icon={UI_ICON.problems} title={t("overview.no_problems")} />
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
    <section class="panel" id="ov-questions">
      <div class="row head">
        <h2>{t("overview.questions")}</h2>
        {#if question}<CopyPrompt prompt={question} text={t("questions.copy")} {onseen} />{/if}
      </div>
      {#if data.questions.length === 0}
        <EmptyState compact icon={NAV_ICON.questions} title={t("questions.empty")} />
      {:else}
        <ul class="plain list">
          {#each data.questions.slice(0, TOP_QUESTIONS) as q (q.path)}
            <li>
              <span class="muted small">{fmtDate(q.date)}</span><br />
              <button class="link" onclick={() => q.path && onopen(q.path)}>{q.title}</button>
            </li>
          {/each}
        </ul>
        {#if data.questions.length > TOP_QUESTIONS}
          <button class="link" onclick={() => ontab("questions")}>{t("overview.see_all_questions", { count: data.questions.length })}</button>
        {/if}
      {/if}
    </section>
    <section class="panel">
      <h2>{t("overview.recent")}</h2>
      {#if data.timeline.length === 0}
        <EmptyState compact icon={NAV_ICON.timeline} title={t("common.nothing_yet")} />
      {:else}
        <ul class="plain list">
          {#each data.timeline.slice(0, 5) as item}
            {@const KindIcon = KIND_ICON[item.kind] ?? KIND_ICON.other}
            <li class="event">
              <span class="kind" aria-hidden="true"><KindIcon size={16} /></span>
              <span>
                <span class="muted small">{fmtDate(item.date)} · {label("kind", item.kind)}</span><br />
                {#if item.path}<button class="link" onclick={() => item.path && onopen(item.path)}>{item.title}</button>{:else}{item.title}{/if}
              </span>
            </li>
          {/each}
        </ul>
        <button class="link" onclick={() => ontab("timeline")}>{t("overview.see_all")}</button>
      {/if}
    </section>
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
  </div>
</div>
</div>

<style>
  /* Main + side layout (overview spec R4); one column when the content area is narrow. */
  .frame { container-type: inline-size; }
  .layout { display: grid; grid-template-columns: minmax(0, 2fr) minmax(16rem, 1fr); gap: 1rem; align-items: start; }
  .main, .side { display: flex; flex-direction: column; gap: 1rem; min-width: 0; }
  @container (max-width: 52rem) {
    .layout { grid-template-columns: minmax(0, 1fr); }
  }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 0.85rem; margin-bottom: 1.1rem; }
  section.panel { scroll-margin-top: calc(var(--topbar-h) + 1rem); }
  .new-labs {
    padding: 0.85rem 1rem; border-radius: var(--radius-md);
    background: var(--brand-50); border: 1px solid var(--brand-100); color: var(--brand-700);
  }
  .grow { flex: 1; min-width: 12rem; color: var(--text); }
  .event { display: flex; gap: 0.7rem; align-items: flex-start; }
  .kind { flex: none; display: grid; place-items: center; width: 1.9rem; height: 1.9rem; border-radius: 50%; background: var(--brand-50); color: var(--brand-600); margin-top: 0.15rem; }
  :global(.inline-icon) { vertical-align: -2px; margin-right: 0.2rem; }
  .side section.panel { padding: 1rem 1.1rem; }
  .side h2 { font-size: 1.05rem; }
  .head { justify-content: space-between; margin-bottom: 0.5rem; }
  .head h2 { margin-bottom: 0; }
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
