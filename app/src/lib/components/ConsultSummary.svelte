<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { api, errorText, type Document, type PersonData } from "$lib/api";
  import { fmtDate, localISO, t } from "$lib/i18n";
  import { actionLine, buildSummary, labLine, problemLine, recommendationsLine, summaryMarkdown } from "$lib/summary";
  import Markdown from "./Markdown.svelte";

  let { data, name, onopen, onback }: {
    data: PersonData;
    name: string;
    onopen: (path: string) => void;
    onback: () => void;
  } = $props();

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
  async function copy() {
    try {
      await writeText(summaryMarkdown(s));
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
  <span class="row">
    <button class="primary" onclick={() => window.print()} disabled={!loaded}>{t("summary.print")}</button>
    <button onclick={copy} disabled={!loaded}>{copied ? t("start.copied") : t("summary.copy")}</button>
  </span>
</div>
{#if error}<div class="error no-print">{error}</div>{/if}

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

  @media print {
    :global(header), :global(nav), :global(footer), :global(.alerts), :global(.dropzone), :global(.sidebar), :global(.topbar), .no-print { display: none !important; }
    /* Dark tokens never print (spec R14). */
    :global(:root), :global(:root[data-theme="dark"]) { color-scheme: light; background: #fff !important; }
    :global(.shell) { display: block !important; }
    :global(html), :global(body), :global(main.page) { background: #fff !important; color: #000 !important; margin: 0; padding: 0; max-width: none; }
    .summary { border: none; padding: 0; color: #000; }
    .summary :global(*) { color: #000 !important; background: transparent !important; }
    th, td, .summary :global(th), .summary :global(td) { border-color: #000 !important; }
  }
</style>
