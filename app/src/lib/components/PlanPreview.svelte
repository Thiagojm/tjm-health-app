<script lang="ts">
  import type { Choice, ItemView, PlanView } from "$lib/api";
  import { label, t } from "$lib/i18n";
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
          ["keep-mine", t("plan.keep_mine", { path: i.path })],
          ["take-new", t("plan.take_new")],
        ];
      case "merge":
        return [
          ["apply", t("plan.merge_recommended")],
          ["keep-mine", t("plan.keep_mine", { path: i.path })],
          ["take-new", t("plan.take_new")],
        ];
      case "restore":
        return [
          ["apply", t("plan.restore")],
          ["keep-deleted", t("plan.keep_deleted")],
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
  {t("plan.nothing_written")}
  <code>.health/backups/</code>.
</p>

<ul class="plain items">
  {#each visible as i (i.path)}
    <li>
      <div class="row">
        <span class="badge {i.action}">{label("action", i.action)}</span>
        <button class="link" onclick={() => (open[i.path] = !open[i.path])}>{i.path}</button>
      </div>
      {#if options(i).length}
        <div class="choices">
          {#each options(i) as [value, text]}
            <label class="row"><input type="radio" bind:group={choices[i.path]} {value} /> {text}</label>
          {/each}
        </div>
      {/if}
      {#if open[i.path]}<Diff patch={patchFor(i)} />{/if}
    </li>
  {/each}
</ul>
{#if hidden > 0}
  <label class="row muted"><input type="checkbox" bind:checked={showUnchanged} /> {t("plan.show_unchanged", { count: hidden })}</label>
{/if}

{#if plan.create_if_absent.length}
  <h3>{t("plan.created_data")}</h3>
  <ul class="muted">
    {#each plan.create_if_absent as p}<li><code>{p}</code></li>{/each}
  </ul>
{/if}

<div class="actions">
  <button onclick={oncancel} disabled={busy}>{t("common.cancel")}</button>
  <button class="primary" onclick={() => onapply(choices)} disabled={busy}>
    {busy ? t("plan.applying") : t("plan.apply")}
  </button>
</div>

<style>
  .items li { padding: 0.5rem 0; border-bottom: 1px solid var(--line); }
  .choices { margin: 0.35rem 0 0 1.2rem; font-size: 0.9rem; }
</style>
