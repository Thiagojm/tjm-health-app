<script lang="ts">
  let { patch }: { patch: string } = $props();
  const lines = $derived(patch.split("\n").filter((l) => !l.startsWith("---") && !l.startsWith("+++")));
</script>

{#if lines.every((l) => l.trim() === "")}
  <p class="muted">Sem diferenças.</p>
{:else}
  <pre class="diff">{#each lines as l}<span
        class:add={l.startsWith("+")}
        class:del={l.startsWith("-")}
        class:hunk={l.startsWith("@@")}>{l}
</span>{/each}</pre>
{/if}

<style>
  .diff { background: #fbfbfa; border: 1px solid var(--line); border-radius: 6px; padding: 0.5rem; max-height: 22rem; overflow: auto; margin: 0.4rem 0; white-space: pre-wrap; word-break: break-word; }
  .add { background: #e6f4ea; display: block; }
  .del { background: #fbe9e9; display: block; }
  .hunk { color: var(--muted); display: block; }
  span { display: block; }
</style>
