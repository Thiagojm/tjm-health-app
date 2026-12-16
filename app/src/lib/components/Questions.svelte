<script lang="ts">
  // Health questions saved by the agent in `questions/` (overview and
  // questions spec R11). The conversation itself happens in the agent.
  import type { Prompt, TimelineItem } from "$lib/api";
  import { fmtDate, t } from "$lib/i18n";
  import { NAV_ICON } from "$lib/icons";
  import CopyPrompt from "./CopyPrompt.svelte";
  import EmptyState from "./EmptyState.svelte";

  let {
    questions,
    prompt,
    onopen,
    onseen,
  }: {
    questions: TimelineItem[];
    /** The `question` catalog prompt, when loaded. */
    prompt: Prompt | undefined;
    onopen: (path: string) => void;
    onseen: (p: Prompt) => void;
  } = $props();
</script>

<div class="warn">{t("questions.banner")}</div>

<section class="panel">
  <div class="row ask">
    <span class="grow muted">{t("questions.hint")}</span>
    {#if prompt}<CopyPrompt {prompt} text={t("questions.copy")} primary {onseen} />{/if}
  </div>
</section>

{#if questions.length === 0}
  <EmptyState icon={NAV_ICON.questions} title={t("questions.empty")}>{t("questions.hint")}</EmptyState>
{:else}
  <section class="panel">
    <ul class="plain list">
      {#each questions as q (q.path)}
        <li>
          <span class="muted small">{fmtDate(q.date)}</span><br />
          <button class="link" onclick={() => q.path && onopen(q.path)}>{q.title}</button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .warn { margin-bottom: 1rem; }
  section.panel { margin-bottom: 1rem; }
  .ask { justify-content: space-between; }
  .grow { flex: 1; min-width: 14rem; }
  .list li { padding: 0.5rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
</style>
