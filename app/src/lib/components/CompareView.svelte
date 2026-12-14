<script lang="ts">
  // Two imaging reports side by side, newer left (roadmap phase 2 spec §4.5).
  import { api, errorText, type Document } from "$lib/api";
  import { fmtDate, t } from "$lib/i18n";
  import Markdown from "./Markdown.svelte";

  let {
    newer,
    older,
    onopen,
    onback,
  }: {
    newer: string;
    older: string;
    onopen: (path: string) => void;
    onback: () => void;
  } = $props();

  let docs: Document[] = $state([]);
  let error = $state("");
  $effect(() => {
    const paths = [newer, older];
    error = "";
    Promise.all(paths.map((p) => api.readDocument(p)))
      .then((d) => (docs = d))
      .catch((e) => (error = errorText(e)));
  });
</script>

<div class="row bar">
  <button onclick={onback}>{t("doc.back")}</button>
  <strong>{t("imaging.compare_title")}</strong>
</div>
{#if error}
  <div class="error">{error}</div>
{:else if docs.length === 2}
  <div class="compare">
    {#each docs as doc (doc.path)}
      <article class="panel">
        {#if doc.title}<h2>{doc.title}</h2>{/if}
        <p class="muted">{doc.date ? fmtDate(doc.date) : ""} · <code>{doc.path.split("/").pop()}</code></p>
        {#if doc.attachments.length}
          <p>
            {#each doc.attachments as a (a)}
              <button onclick={() => onopen(a)}>{t("doc.open_attachment", { name: a.split("/").pop() ?? "" })}</button>
            {/each}
          </p>
        {/if}
        <Markdown {doc} {onopen} />
      </article>
    {/each}
  </div>
{:else}
  <p class="muted">{t("common.loading")}</p>
{/if}

<style>
  .bar { margin-bottom: 0.75rem; gap: 0.75rem; }
  .compare { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; align-items: start; }
  .compare article { min-width: 0; }
  @media (max-width: 900px) {
    .compare { grid-template-columns: 1fr; }
  }
  p button { margin-right: 0.5rem; }
</style>
