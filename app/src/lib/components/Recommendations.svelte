<script lang="ts" module>
  import type { RecKind } from "$lib/recommendations";

  export type RecView = "all" | RecKind;
</script>

<script lang="ts">
  import { api, errorText, type ActionView, type Document, type PersonData, type Prompt } from "$lib/api";
  import { linkParts } from "$lib/markdown";
  import { fmtDate, label, localISO, t } from "$lib/i18n";
  import { groupActions, section, situation, SUMMARY, type RecItem, type SubjectGroup } from "$lib/recNotes";
  import { recBlock, urgentActions, viewActions } from "$lib/recommendations";
  import { NAV_ICON, UI_ICON } from "$lib/icons";
  import AgentRequest from "./AgentRequest.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Markdown from "./Markdown.svelte";

  let {
    data,
    view = $bindable(),
    request,
    onopen,
  }: {
    data: PersonData;
    /** Kept by the Shell, so it survives opening a document. */
    view: RecView;
    /** The `recommendations` request, when loaded. */
    request: Prompt | undefined;
    onopen: (path: string) => void;
  } = $props();

  const VIEWS: RecView[] = ["all", "prevention", "specific"];
  const urgent = $derived(urgentActions(data));
  let linkError = $state("");

  function openLink(url: string) {
    linkError = "";
    api.openExternal(url).catch((x) => (linkError = errorText(x)));
  }
  const blocks = $derived(
    (["prevention", "specific"] as RecKind[]).map((k) => recBlock(data, k, localISO())),
  );
  const visible = $derived(blocks.filter((b) => view === "all" || view === b.kind));
  const sections = $derived(groupActions(viewActions(data, view), localISO()));

  // The newest analyses, by path. One that cannot be read leaves its card without a summary.
  let docs: Record<string, Document> = $state({});
  $effect(() => {
    const paths = blocks.flatMap((b) => b.latest?.path ?? []);
    let late = false;
    Promise.all(paths.map((p) => api.readDocument(p).catch(() => null))).then((read) => {
      if (!late) docs = Object.fromEntries(read.flatMap((d, i) => (d ? [[paths[i], d]] : [])));
    });
    return () => (late = true);
  });

  /** A part of an analysis, with the path its relative links need. */
  function part(path: string | null | undefined, read: (body: string) => string | null): Document | null {
    const doc = path ? docs[path] : undefined;
    const body = doc && read(doc.body);
    return body ? { ...doc, body } : null;
  }

  /** The newer analysis that describes the subject; `specific` on the same date. */
  function situationOf(subject: string): Document | null {
    const newest = visible.toReversed().sort((a, b) => (b.latest?.date ?? "").localeCompare(a.latest?.date ?? ""));
    for (const b of newest) {
      const found = part(b.latest?.path, (body) => situation(body, subject));
      if (found) return found;
    }
    return null;
  }
</script>

{#snippet linked(text: string)}
  {#each linkParts(text) as p}{#if p.url}<a href={p.url} title={p.url} onclick={(e) => { e.preventDefault(); openLink(p.url!); }}>{p.text}</a>{:else}{p.text}{/if}{/each}
{/snippet}

{#snippet due(a: ActionView)}
  <span class:late={a.overdue}>{t("overview.due", { date: fmtDate(a.due) })}{a.overdue ? t("overview.late") : ""}</span>
{/snippet}

{#snippet urgentItem(a: ActionView)}
  <li>
    <strong>{a.action}</strong>
    <div class="muted small">
      <span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>
      <span class="urgent">{label("priority", a.priority)}</span>
      · {label("category", a.category)}
      {#if a.due} · {@render due(a)}{/if}
      {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("common.source")}</button>{/if}
    </div>
    {#if a.notes}<div class="small notes">{@render linked(a.notes)}</div>{/if}
  </li>
{/snippet}

{#snippet item({ action: a, notes }: RecItem)}
  <li>
    <div class="head">
      <strong>{a.action}</strong>
      {#if a.due}<span class="muted small">{@render due(a)}</span>{/if}
    </div>
    {#if a.priority === "high" || a.origin !== "ai"}
      <div class="small flags">
        {#if a.priority === "high"}<span class="badge high">{t("recommendations.priority", { level: label("priority", a.priority) })}</span>{/if}
        {#if a.origin !== "ai"}<span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>{/if}
      </div>
    {/if}
    {#if notes?.why}<p><strong>{t("recommendations.why")}</strong> {@render linked(notes.why)}</p>{/if}
    {#if notes?.how}<p><strong>{t("recommendations.how")}</strong> {@render linked(notes.how)}</p>{/if}
    {#if !notes && a.notes && a.origin !== "ai"}<p class="notes">{@render linked(a.notes)}</p>{/if}
    <details class="small">
      <summary>{t("recommendations.details")}</summary>
      {#if notes?.data}<p><strong>{t("recommendations.data")}</strong> {@render linked(notes.data)}</p>{/if}
      {#if notes?.source}<p class="notes"><strong>{t("recommendations.source")}</strong> {@render linked(notes.source)}</p>{/if}
      {#if !notes && a.notes && a.origin === "ai"}<p class="notes">{@render linked(a.notes)}</p>{/if}
      <p class="muted small">
        <span class="badge origin-{a.origin}">{label("origin", a.origin)}</span>
        {t("recommendations.priority", { level: label("priority", a.priority) })} · {label("category", a.category)}
        {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>{t("recommendations.open_source")}</button>{/if}
      </p>
    </details>
  </li>
{/snippet}

{#snippet subjects(groups: SubjectGroup[])}
  {#each groups as g (g.subject)}
    {@const about = g.first && g.subject ? situationOf(g.subject) : null}
    <div class="subject">
      <h4>{g.subject ?? t("recommendations.other_subjects")}</h4>
      {#if about}<div class="muted"><Markdown doc={about} {onopen} /></div>{/if}
      <ul class="plain list">
        {#each g.items as i (i.action.id)}{@render item(i)}{/each}
      </ul>
    </div>
  {/each}
{/snippet}

<div class="seg" role="group" aria-label={t("recommendations.views")}>
  {#each VIEWS as v (v)}
    <button aria-pressed={view === v} onclick={() => (view = v)}>{t(`recommendations.${v}`)}</button>
  {/each}
</div>

<div class="warn">{t("recommendations.disclaimer")}</div>
{#if linkError}<div class="error">{linkError}</div>{/if}

{#if urgent.length}
  <section class="panel urgent-block">
    <h2>{t("recommendations.urgent")}</h2>
    <p><strong>{t("recommendations.urgent_guidance")}</strong></p>
    <ul class="plain list">
      {#each urgent as a (a.id)}{@render urgentItem(a)}{/each}
    </ul>
  </section>
{/if}

<div class="cards" class:two={visible.length > 1}>
  {#each visible as b (b.kind)}
    {@const summary = part(b.latest?.path, (body) => section(body, SUMMARY))}
    <section class="panel">
      <h2>{t(`recommendations.${b.kind}`)}</h2>
      {#if b.latest}
        <p class="muted">
          {t("recommendations.analysis_of", { date: fmtDate(b.latest.date) })}
          {#if b.stale}<span class="badge stale">{t("recommendations.stale")}</span>{/if}
        </p>
        {#if b.stale}<p class="muted small">{t("recommendations.stale_hint")}</p>{/if}
        {#if summary}<Markdown doc={summary} {onopen} />{/if}
        {#if !viewActions(data, b.kind).length}<p class="muted">{t("recommendations.none_open")}</p>{/if}
        <button
          class="primary read" aria-label={t("recommendations.read_analysis_of", { kind: t(`recommendations.${b.kind}`) })}
          onclick={() => b.latest?.path && onopen(b.latest.path)}
        >{t("recommendations.read_analysis")}</button>
      {:else}
        <EmptyState compact icon={NAV_ICON.recommendations} title={t("empty.recommendations.title")}>{t("recommendations.none_kind")}</EmptyState>
      {/if}
    </section>
  {/each}
</div>

{#if sections.length}
  <section class="panel">
    <h2>{t("recommendations.todo")}</h2>
    {#each sections as s (s.bucket)}
      {#if s.bucket === "later"}
        <details class="period">
          <summary><h3>{t("recommendations.later", { count: s.count })}</h3></summary>
          {@render subjects(s.groups)}
        </details>
      {:else}
        <div class="period">
          <h3>{t(`recommendations.${s.bucket}`)}</h3>
          {@render subjects(s.groups)}
        </div>
      {/if}
    {/each}
  </section>
{/if}

{#if view === "all"}
  <section class="panel">
    <h2>{t("recommendations.problems")}</h2>
    {#if data.problems.length === 0}
      <EmptyState compact icon={UI_ICON.problems} title={t("recommendations.no_problems")} />
    {:else}
      <ul class="plain list">
        {#each data.problems as p (p.id)}
          <li>
            <strong>{p.title}</strong>
            <div class="muted small">
              <span class="badge {p.status}">{label("status", p.status)}</span>
              {p.kind === "finding" ? t("recommendations.finding") : t("recommendations.problem")}
              {#if p.since} · {t("recommendations.since", { date: fmtDate(p.since) })}{/if}
              {#if p.source} · <button class="link" onclick={() => p.source && onopen(p.source)}>{t("common.source")}</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

{#if request}
  <section class="panel"><AgentRequest prompt={request} hint primary={blocks.some((b) => !b.latest)} /></section>
{/if}
<p class="muted small">{t("recommendations.privacy_note")}</p>

<style>
  section.panel { margin: 1rem 0; }
  h2 { margin: 0 0 0.5rem; }
  .cards { display: grid; gap: 1rem; margin: 1rem 0; }
  .cards section.panel { margin: 0; min-width: 0; display: flex; flex-direction: column; gap: 0.5rem; }
  .cards :global(:is(ol, ul)) { margin: 0.4rem 0; padding-left: 1.4rem; }
  .read { margin-top: auto; align-self: flex-start; }
  @media (min-width: 900px) { .cards.two { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  .period + .period { margin-top: 1.25rem; padding-top: 1.25rem; border-top: 1px solid var(--line-strong); }
  .period h3 { margin: 0; color: var(--accent); }
  .period > summary { cursor: pointer; }
  .period > summary h3 { display: inline; }
  .subject { margin-top: 1rem; }
  h4 { margin: 0; font-size: 1rem; font-weight: 620; }
  .head { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0 1rem; }
  .flags { display: flex; gap: 0.4rem; margin-top: 0.2rem; }
  details.small { margin-top: 0.3rem; }
  details.small > summary { cursor: pointer; color: var(--muted); }
  .badge.high { background: var(--warn-soft); color: var(--warn); }
  .urgent-block { border-color: var(--danger); background: var(--danger-soft); }
  .urgent-block h2 { color: var(--danger); }
  .list li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
  .notes { margin-top: 0.2rem; }
  .list { overflow-wrap: anywhere; }
  .list a { color: var(--accent); }
  .late, .urgent { color: var(--danger); font-weight: 600; }
  .badge.origin-ai { background: var(--ai-soft); color: var(--ai); }
  .badge.origin-clinician { background: var(--info-soft); color: var(--info); }
  .badge.active { background: var(--danger-soft); color: var(--danger); }
  .badge.monitoring { background: var(--warn-soft); color: var(--warn); }
  .badge.stale { background: var(--warn-soft); color: var(--warn); margin-left: 0.4rem; }
</style>
