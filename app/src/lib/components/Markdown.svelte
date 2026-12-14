<script lang="ts">
  import { api, errorText, type Document } from "$lib/api";
  import { classifyLink, render } from "$lib/markdown";
  import { t } from "$lib/i18n";

  let { doc, onopen }: { doc: Document; onopen: (path: string) => void } = $props();
  let error = $state("");
  const html = $derived(render(doc.body));

  function click(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest("a");
    if (!a) return;
    const href = a.getAttribute("href") ?? "";
    const target = classifyLink(doc.path, href);
    if (target.kind === "anchor") return;
    e.preventDefault();
    error = "";
    if (target.kind === "external") api.openExternal(target.url).catch((x) => (error = errorText(x)));
    else if (target.kind === "document" || target.kind === "file") onopen(target.path);
    else error = t("markdown.unsupported", { href });
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="md" onclick={click}>{@html html}</div>
{#if error}<div class="error">{error}</div>{/if}

<style>
  .md :global(table) { border-collapse: collapse; margin: 0.5rem 0; }
  .md :global(th), .md :global(td) { border: 1px solid var(--line); padding: 0.25rem 0.5rem; text-align: left; }
  .md :global(pre) { background: var(--surface-2); padding: 0.5rem; border-radius: 6px; overflow: auto; }
  .md :global(blockquote) { border-left: 3px solid var(--line); margin: 0.5rem 0; padding-left: 0.75rem; color: var(--muted); }
  .md :global(h1) { font-size: 1.3rem; }
  .md :global(a) { color: var(--accent); }
</style>
