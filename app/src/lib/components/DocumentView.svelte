<script lang="ts">
  import type { Document } from "$lib/api";
  import { fmtDate, label, t } from "$lib/i18n";
  import Markdown from "./Markdown.svelte";

  let {
    doc,
    canBack,
    onback,
    onclose,
    onopen,
  }: {
    doc: Document;
    canBack: boolean;
    onback: () => void;
    onclose: () => void;
    onopen: (path: string) => void;
  } = $props();
</script>

<div class="viewer">
  <div class="row bar">
    {#if canBack}<button onclick={onback}>{t("doc.back")}</button>{/if}
    <code class="muted">{doc.path}</code>
    <span class="spacer"></span>
    <button onclick={onclose}>{t("common.close")}</button>
  </div>
  <article class="panel">
    {#if doc.kind === "analysis"}<div class="warn">{t("ai_banner")}</div>{/if}
    {#if doc.title}<h1>{doc.title}</h1>{/if}
    {#if doc.date || doc.kind}
      <p class="muted">{doc.date ? fmtDate(doc.date) : ""}{doc.date && doc.kind ? " · " : ""}{doc.kind ? label("kind", doc.kind) : ""}</p>
    {/if}
    {#if doc.attachments.length}
      <p>
        {#each doc.attachments as a}
          <button onclick={() => onopen(a)}>{t("doc.open_attachment", { name: a.split("/").pop() ?? "" })}</button>
        {/each}
      </p>
    {/if}
    <Markdown {doc} {onopen} />
  </article>
</div>

<style>
  .bar { margin-bottom: 0.75rem; }
  .spacer { flex: 1; }
  p button { margin-right: 0.5rem; }
</style>
