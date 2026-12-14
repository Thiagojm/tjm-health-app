<script lang="ts">
  import { t } from "$lib/i18n";
  let { patch }: { patch: string } = $props();
  let sideBySide = $state(true);

  const lines = $derived(patch.split("\n").filter((l) => !l.startsWith("---") && !l.startsWith("+++")));

  type Cell = { text: string; kind: "same" | "del" | "add" | "none" };
  type Row = { hunk: string } | { left: Cell; right: Cell };

  /** Unified patch → side-by-side rows; runs of removed and added lines are paired. */
  const rows = $derived.by(() => {
    const out: Row[] = [];
    let dels: string[] = [];
    let adds: string[] = [];
    const flush = () => {
      for (let i = 0; i < Math.max(dels.length, adds.length); i++) {
        out.push({
          left: i < dels.length ? { text: dels[i], kind: "del" } : { text: "", kind: "none" },
          right: i < adds.length ? { text: adds[i], kind: "add" } : { text: "", kind: "none" },
        });
      }
      dels = [];
      adds = [];
    };
    for (const l of lines) {
      if (l.startsWith("@@")) {
        flush();
        out.push({ hunk: l });
      } else if (l.startsWith("-")) {
        dels.push(l.slice(1));
      } else if (l.startsWith("+")) {
        adds.push(l.slice(1));
      } else if (l.startsWith(" ")) {
        flush();
        out.push({ left: { text: l.slice(1), kind: "same" }, right: { text: l.slice(1), kind: "same" } });
      }
    }
    flush();
    return out;
  });
</script>

{#if lines.every((l) => l.trim() === "")}
  <p class="muted">{t("diff.none")}</p>
{:else}
  <label class="row muted toggle"><input type="checkbox" bind:checked={sideBySide} /> {t("diff.side_by_side")}</label>
  {#if sideBySide}
    <div class="diff side">
      {#each rows as r}
        {#if "hunk" in r}
          <div class="hunk wide">{r.hunk}</div>
        {:else}
          <div class="cell {r.left.kind}">{r.left.text}</div>
          <div class="cell {r.right.kind}">{r.right.text}</div>
        {/if}
      {/each}
    </div>
  {:else}
    <pre class="diff">{#each lines as l}<span
          class:add={l.startsWith("+")}
          class:del={l.startsWith("-")}
          class:hunk={l.startsWith("@@")}>{l}
</span>{/each}</pre>
  {/if}
{/if}

<style>
  .toggle { font-size: 0.85rem; margin-top: 0.3rem; }
  .diff { background: var(--surface-2); border: 1px solid var(--line); border-radius: 6px; padding: 0.5rem; max-height: 22rem; overflow: auto; margin: 0.4rem 0; white-space: pre-wrap; word-break: break-word; font-family: ui-monospace, Consolas, monospace; font-size: 0.85rem; }
  .side { display: grid; grid-template-columns: 1fr 1fr; column-gap: 0.5rem; }
  .cell { padding: 0 0.25rem; min-height: 1.2em; }
  .wide { grid-column: 1 / -1; }
  .add { background: var(--ok-soft); display: block; }
  .del { background: var(--danger-soft); display: block; }
  .none { background: var(--bg); }
  .hunk { color: var(--muted); display: block; }
  span { display: block; }
</style>
