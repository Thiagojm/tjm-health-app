<script lang="ts">
  import type { Choice, ItemView, PlanView } from "$lib/api";
  import { ACTION_LABEL } from "$lib/text";
  import Diff from "./Diff.svelte";

  let {
    plan,
    busy = false,
    onapply,
    oncancel,
  }: {
    plan: PlanView;
    busy?: boolean;
    onapply: (choices: Record<string, Choice>) => void;
    oncancel: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let choices: Record<string, Choice> = $state(
    Object.fromEntries(plan.items.map((i) => [i.path, i.choice])),
  );
  let open: Record<string, boolean> = $state({});
  let showUnchanged = $state(false);

  /** Items that need nothing from the user and write nothing. */
  const quiet = (i: ItemView) => i.action === "unchanged" || i.action === "keep-user" || i.action === "deleted";
  const visible = $derived(
    plan.items.filter((i) => showUnchanged || !quiet(i)),
  );
  const hidden = $derived(plan.items.length - plan.items.filter((i) => i.action !== "unchanged" && i.action !== "keep-user").length);

  function options(i: ItemView): [Choice, string][] {
    switch (i.action) {
      case "conflict":
        return [
          ["keep-mine", `Manter o meu (a versão nova fica em ${i.path}.new)`],
          ["take-new", "Usar a versão nova (o meu vai para a cópia de segurança)"],
        ];
      case "merge":
        return [
          ["apply", "Mesclar (recomendado)"],
          ["keep-mine", `Manter o meu (a versão nova fica em ${i.path}.new)`],
          ["take-new", "Usar a versão nova (o meu vai para a cópia de segurança)"],
        ];
      case "restore":
        return [
          ["apply", "Restaurar"],
          ["keep-deleted", "Deixar apagado"],
        ];
      default:
        return [];
    }
  }

  function patchFor(i: ItemView): string {
    const c = choices[i.path];
    if (c === "take-new") return i.diff_new;
    if (c === "keep-mine" || c === "keep-deleted") return "";
    return i.diff_apply;
  }
</script>

<p class="muted">
  Nada foi escrito ainda. Revise cada arquivo; arquivos substituídos vão antes para
  <code>.health/backups/</code>.
</p>

<ul class="plain items">
  {#each visible as i (i.path)}
    <li>
      <div class="row">
        <span class="badge {i.action}">{ACTION_LABEL[i.action]}</span>
        <button class="link" onclick={() => (open[i.path] = !open[i.path])}>{i.path}</button>
      </div>
      {#if options(i).length}
        <div class="choices">
          {#each options(i) as [value, label]}
            <label class="row"><input type="radio" bind:group={choices[i.path]} {value} /> {label}</label>
          {/each}
        </div>
      {/if}
      {#if open[i.path]}<Diff patch={patchFor(i)} />{/if}
    </li>
  {/each}
</ul>
{#if hidden > 0}
  <label class="row muted"><input type="checkbox" bind:checked={showUnchanged} /> Mostrar {hidden} arquivo(s) sem alteração</label>
{/if}

{#if plan.create_if_absent.length}
  <h3>Arquivos de dados criados (só os que faltam)</h3>
  <ul class="muted">
    {#each plan.create_if_absent as p}<li><code>{p}</code></li>{/each}
  </ul>
{/if}

<div class="actions">
  <button onclick={oncancel} disabled={busy}>Cancelar</button>
  <button class="primary" onclick={() => onapply(choices)} disabled={busy}>
    {busy ? "Aplicando…" : "Aplicar"}
  </button>
</div>

<style>
  .items li { padding: 0.5rem 0; border-bottom: 1px solid var(--line); }
  .choices { margin: 0.35rem 0 0 1.2rem; font-size: 0.9rem; }
</style>
