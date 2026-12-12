<script lang="ts">
  import { api, errorText, type Choice, type FolderInfo, type Identity, type PlanView, type Profile, type Report } from "$lib/api";
  import { PROFILE_LABEL, SYNC_WARNING } from "$lib/text";
  import IdentityFields from "./IdentityFields.svelte";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";

  let {
    folder,
    gitAvailable,
    oncancel,
    onopen,
  }: {
    folder: FolderInfo & { kind: "adoptable" };
    gitAvailable: boolean;
    oncancel: () => void;
    onopen: (path: string) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let names: Record<string, string> = $state(Object.fromEntries(folder.people.map((id) => [id, ""])));
  let profile: Profile = $state("lay");
  // svelte-ignore state_referenced_locally
  let git = $state(gitAvailable && folder.git_repo);
  let identityMissing = $state(false);
  let identity: Identity = $state({ name: "", email: "" });
  let plan: PlanView | null = $state(null);
  let report: Report | null = $state(null);
  let busy = $state(false);
  let error = $state("");

  async function preview() {
    busy = true;
    error = "";
    try {
      if (git) identityMissing = await api.gitIdentityMissing(folder.path);
      plan = await api.planAdopt({ path: folder.path, people: names, profile, git });
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function apply(choices: Record<string, Choice>) {
    busy = true;
    error = "";
    try {
      report = await api.applyPlan(choices, git && identityMissing ? identity : null);
      plan = null;
    } catch (e) {
      error = errorText(e);
      plan = null;
    } finally {
      busy = false;
    }
  }

  async function cancel() {
    await api.cancelPlan();
    plan = null;
  }
</script>

<div class="panel">
  <h1>Adotar um registro existente</h1>
  <p><code>{folder.path}</code></p>
  {#if folder.sync_warning}<div class="warn">{SYNC_WARNING}</div>{/if}

  {#if report}
    <h2>Registro adotado</h2>
    <ReportView {report} />
    <div class="actions"><button class="primary" onclick={() => onopen(folder.path)}>Abrir o registro</button></div>
  {:else if plan}
    <h2>Prévia das alterações</h2>
    {#if git && identityMissing}<IdentityFields bind:identity />{/if}
    <PlanPreview {plan} {busy} onapply={apply} oncancel={cancel} />
  {:else}
    <p>
      Esta pasta tem um registro no formato do protótipo. A adoção acrescenta as regras e os arquivos do
      app; os seus dados em <code>people/</code> não são alterados. Você verá a lista de arquivos antes de
      qualquer escrita.
    </p>
    <h2>Pessoas encontradas</h2>
    {#each folder.people as id}
      <label class="field"><span>Nome de <code>people/{id}</code></span><input type="text" placeholder={id} bind:value={names[id]} /></label>
    {/each}
    <h2>Perfil</h2>
    {#each Object.entries(PROFILE_LABEL) as [value, label]}
      <label class="row"><input type="radio" bind:group={profile} {value} /> {label}</label>
    {/each}
    <h2>git</h2>
    <label class="row">
      <input type="checkbox" bind:checked={git} disabled={!gitAvailable} />
      Versionar com git {folder.git_repo ? "(a pasta já é um repositório)" : ""}
    </label>
    <div class="actions">
      <button onclick={oncancel}>Cancelar</button>
      <button class="primary" onclick={preview} disabled={busy || folder.people.length === 0}>
        {busy ? "Calculando…" : "Ver prévia"}
      </button>
    </div>
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>
