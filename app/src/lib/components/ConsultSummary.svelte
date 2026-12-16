<script lang="ts">
  // Health summary view (health summary spec §4.4): the agent's saved
  // `health-summary.md` ("full" tab) and the app's automatic summary.
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { api, errorText, type Document, type PersonData, type Prompt } from "$lib/api";
  import { fmtDate, localISO, t } from "$lib/i18n";
  import { NAV_ICON } from "$lib/icons";
  import {
    actionLine, buildSummary, isoDate, labLine, newestRecordDate, problemLine, recommendationsLine, summaryMarkdown,
  } from "$lib/summary";
  import CopyPrompt from "./CopyPrompt.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Markdown from "./Markdown.svelte";

  let { data, name, prompt, onopen, onback, onseen }: {
    data: PersonData;
    name: string;
    /** The `health_summary` catalog prompt, when loaded. */
    prompt: Prompt | undefined;
    onopen: (path: string) => void;
    onback: () => void;
    onseen: (p: Prompt) => void;
  } = $props();

  /** Chosen once per opening, after the first read of the saved summary. */
  let tab = $state<"full" | "auto" | null>(null);
  let full = $state<Document | null>(null);
  let fullLoaded = $state(false);

  $effect(() => {
    const path = `people/${data.id}/health-summary.md`;
    api.readDocument(path).catch(() => null).then((d) => {
      full = d;
      fullLoaded = true;
      tab ??= d ? "full" : "auto";
    });
  });

  const fullDate = $derived(isoDate(full?.date));
  const stale = $derived(fullDate != null && newestRecordDate(data) > fullDate);

  let meds: Document | null = $state(null);
  let allergies: Document | null = $state(null);
  let loaded = $state(false);
  let copied = $state(false);
  let error = $state("");

  $effect(() => {
    const base = `people/${data.id}`;
    loaded = false;
    Promise.all([
      api.readDocument(`${base}/04-medications.md`).catch(() => null),
      api.readDocument(`${base}/05-allergies-vaccines.md`).catch(() => null),
    ]).then(([m, a]) => {
      meds = m;
      allergies = a;
      loaded = true;
    });
  });

  const s = $derived(buildSummary(data, name, localISO(), meds, allergies));
  const ready = $derived(tab === "full" ? fullLoaded && full != null : tab === "auto" && loaded);
  async function copy() {
    try {
      await writeText(tab === "full" ? (full?.body ?? "") : summaryMarkdown(s));
      copied = true;
      error = "";
      setTimeout(() => (copied = false), 2000);
    } catch (e) {
      error = errorText(e);
    }
  }

  const asDoc = (doc: Document, body: string): Document => ({ ...doc, body });
</script>

<div class="no-print bar">
  <button onclick={onback}>{t("common.back")}</button>
  <div class="tabs" role="tablist" aria-label={t("summary.tabs")}>
    <button role="tab" aria-selected={tab === "full"} class:active={tab === "full"} onclick={() => (tab = "full")}>
      {t("summary.tab_full")}
    </button>
    <button role="tab" aria-selected={tab === "auto"} class:active={tab === "auto"} onclick={() => (tab = "auto")}>
      {t("summary.tab_auto")}
    </button>
  </div>
  <span class="row">
    <button class="primary" onclick={() => window.print()} disabled={!ready}>{t("summary.print")}</button>
    <button onclick={copy} disabled={!ready}>{copied ? t("start.copied") : t("summary.copy")}</button>
  </span>
</div>
{#if error}<div class="error no-print">{error}</div>{/if}

{#if tab === null}
  <p class="muted">{t("common.loading")}</p>
{:else if tab === "full"}
  {#if full}
    <div class="no-print row update">
      <span class="grow muted">{fullDate ? t("summary.updated", { date: fmtDate(fullDate) }) : ""}</span>
      {#if prompt}<CopyPrompt {prompt} text={t("summary.update")} {onseen} />{/if}
    </div>
    {#if stale}<div class="warn no-print notice">{t("summary.stale")}</div>{/if}
    <article class="summary full"><Markdown doc={full} {onopen} /></article>
  {:else}
    <EmptyState icon={NAV_ICON.overview} title={t("summary.empty")}>{t("summary.empty_hint")}</EmptyState>
    {#if prompt}<div class="row empty-action"><CopyPrompt {prompt} text={t("summary.update")} primary {onseen} /></div>{/if}
  {/if}
{:else}
<article class="summary">
  <h1>{t("summary.title")} — {s.name}</h1>
  <p class="muted">{t("summary.generated", { date: fmtDate(s.today) })}</p>

  <h2>{t("summary.medications")}</h2>
  {#if meds && s.medications}<Markdown doc={asDoc(meds, s.medications)} {onopen} />{:else}<p>—</p>{/if}

  <h2>{t("summary.allergies")}</h2>
  {#if allergies && s.allergies}<Markdown doc={asDoc(allergies, s.allergies)} {onopen} />{:else}<p>—</p>{/if}

  <h2>{t("summary.problems")}</h2>
  {#if s.problems.length}
    <ul>{#each s.problems as p (p.id)}<li><strong>{p.title}</strong> ({problemLine(p)})</li>{/each}</ul>
  {:else}<p>—</p>{/if}

  <h2>{t("summary.labs")}</h2>
  {#if s.labs.length}
    <table>
      <thead><tr><th>{t("summary.col_exam")}</th><th>{t("summary.col_result")}</th><th>{t("summary.col_date")}</th></tr></thead>
      <tbody>
        {#each s.labs as l}<tr><td>{l.label}</td><td>{labLine(l)}</td><td>{fmtDate(l.date)}</td></tr>{/each}
      </tbody>
    </table>
  {:else}<p>—</p>{/if}

  <h2>{t("summary.measures")}</h2>
  {#if s.measures.length}
    <ul>{#each s.measures as m}<li>{m.metric}: <strong>{`${m.value} ${m.unit}`.trim()}</strong> — {fmtDate(m.date)}</li>{/each}</ul>
  {:else}<p>—</p>{/if}

  <h2>{t("summary.actions")}</h2>
  {#if s.actions.length}
    <ul>
      {#each s.actions as a (a.id)}
        <li class:urgent={a.priority === "urgent"}><strong>{a.action}</strong> ({actionLine(a)})</li>
      {/each}
    </ul>
  {:else}<p>—</p>{/if}
  {#if s.recommendations.length}<p>{recommendationsLine(s)}</p>{/if}

  <hr />
  <p class="small">{t("summary.disclaimer")}</p>
</article>
{/if}

<style>
  .bar { display: flex; justify-content: space-between; align-items: center; gap: 1rem; margin-bottom: 1rem; flex-wrap: wrap; }
  .summary { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 1.25rem 1.5rem; }
  .summary h1 { margin-bottom: 0.2rem; }
  .summary h2 { border-bottom: 1px solid var(--line); padding-bottom: 0.2rem; }
  .summary h2, .summary ul, .summary table { break-inside: avoid; }
  .summary h2 { break-after: avoid; }
  table { border-collapse: collapse; }
  th, td { border: 1px solid var(--line); padding: 0.25rem 0.5rem; text-align: left; }
  .urgent { color: var(--danger); }
  .small { font-size: 0.85rem; }
  .tabs { display: inline-flex; border: 1px solid var(--line-strong); border-radius: var(--radius-md); overflow: hidden; }
  .tabs button { border: none; border-radius: 0; background: var(--surface); }
  .tabs button + button { border-left: 1px solid var(--line-strong); }
  .tabs button.active { background: var(--brand-50); color: var(--brand-700); font-weight: 600; }
  .grow { flex: 1; min-width: 12rem; }
  .update { align-items: center; gap: 1rem; margin-bottom: 0.75rem; }
  .notice { padding: 0.6rem 0.9rem; border-radius: var(--radius-md); margin-bottom: 0.75rem; }
  .empty-action { justify-content: center; margin-top: 1rem; }

  @media print {
    :global(header), :global(nav), :global(footer), :global(.alerts), :global(.dropzone), :global(.sidebar), :global(.topbar), .no-print { display: none !important; }
    /* Dark tokens never print (spec R14). */
    :global(:root), :global(:root[data-theme="dark"]) { color-scheme: light; background: #fff !important; }
    :global(.shell) { display: block !important; }
    :global(html), :global(body), :global(main.page) { background: #fff !important; color: #000 !important; margin: 0; padding: 0; max-width: none; }
    .summary { border: none; padding: 0; color: #000; }
    .summary :global(*) { color: #000 !important; background: transparent !important; }
    th, td, .summary :global(th), .summary :global(td) { border-color: #000 !important; }
    /* The visit part of the saved summary starts on page 2 (spec R10). */
    .full :global(h2:nth-of-type(2)) { break-before: page; }
  }
</style>
