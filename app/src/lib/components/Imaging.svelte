<script lang="ts">
  // "Imagem" tab (roadmap phase 2 spec §4.5): imaging reports, newest first.
  import type { ImagingItem } from "$lib/api";
  import { fmtDate, t } from "$lib/i18n";

  let {
    items,
    onopen,
    oncompare,
  }: {
    items: ImagingItem[];
    onopen: (path: string) => void;
    oncompare: (newer: string, older: string) => void;
  } = $props();

  const exams = $derived([...new Set(items.map((i) => i.exam))].sort());
  let exam = $state("");
  const shown = $derived(exam ? items.filter((i) => i.exam === exam) : items);
  const dateOf = (path: string) => items.find((i) => i.path === path)?.date ?? "";
</script>

{#if items.length === 0}
  <p class="muted">{t("imaging.empty")}</p>
{:else}
  {#if exams.length >= 2}
    <label class="row filter">
      {t("imaging.filter")}
      <select bind:value={exam}>
        <option value="">{t("imaging.all")}</option>
        {#each exams as e (e)}<option value={e}>{e}</option>{/each}
      </select>
    </label>
  {/if}
  <ul class="plain imaging">
    {#each shown as item (item.path)}
      <li>
        <div class="date">{fmtDate(item.date)}</div>
        <div class="body">
          <strong>{item.title}</strong> <span class="muted small">{item.exam}</span>
          {#if item.conclusion}
            <p class="conclusion">{item.conclusion}</p>
          {:else}
            <p class="muted small">{t("imaging.no_conclusion")}</p>
          {/if}
          <div class="row actions">
            <button onclick={() => onopen(item.path)}>{t("imaging.open")}</button>
            {#if item.previous}
              {@const prev = item.previous}
              <button onclick={() => oncompare(item.path, prev)}>{t("imaging.compare", { date: fmtDate(dateOf(prev)) })}</button>
            {/if}
            {#each item.attachments as att (att)}
              <button class="link small" onclick={() => onopen(att)}>📎 {att.split("/").pop()}</button>
            {/each}
          </div>
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .filter { margin-bottom: 0.75rem; gap: 0.5rem; }
  .imaging li { display: grid; grid-template-columns: 7rem 1fr; gap: 0.75rem; padding: 0.75rem 0; border-bottom: 1px solid var(--line); }
  .date { color: var(--muted); font-variant-numeric: tabular-nums; }
  .small { font-size: 0.85rem; }
  .conclusion { margin: 0.35rem 0; }
  .actions { gap: 0.5rem; flex-wrap: wrap; }
</style>
