<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { join } from "@tauri-apps/api/path";
  import { api, errorText, type FolderInfo, type Identity, type Profile, type Report } from "$lib/api";
  import { PROFILE_LABEL, SYNC_WARNING } from "$lib/text";
  import IdentityFields from "./IdentityFields.svelte";
  import ReportView from "./ReportView.svelte";

  let {
    gitAvailable,
    oncancel,
    onopen,
    onadopt,
  }: {
    gitAvailable: boolean;
    oncancel: () => void;
    onopen: (path: string) => void;
    onadopt: (info: FolderInfo) => void;
  } = $props();

  let step = $state(1);
  let parent = $state("");
  let folderName = $state("Registro de Saúde");
  let folder: FolderInfo | null = $state(null);
  let name = $state("");
  let id = $state("");
  let idEdited = $state(false);
  let profile: Profile = $state("lay");
  // svelte-ignore state_referenced_locally
  let git = $state(gitAvailable);
  let identityMissing = $state(false);
  let identity: Identity = $state({ name: "", email: "" });
  let error = $state("");
  let busy = $state(false);
  let report: Report | null = $state(null);

  const idValid = $derived(/^[a-z0-9-]+$/.test(id));

  async function pickParent() {
    const p = await openDialog({ directory: true, title: "Onde criar a pasta do registro?" });
    if (typeof p === "string") parent = p;
    await check();
  }

  async function check() {
    error = "";
    folder = null;
    if (!parent || !folderName.trim()) return;
    try {
      folder = await api.inspectFolder(await join(parent, folderName.trim()));
    } catch (e) {
      error = errorText(e);
    }
  }

  async function onName() {
    if (!idEdited) id = await api.suggestId(name);
  }

  async function toGit() {
    step = 4;
    if (git && folder) identityMissing = await api.gitIdentityMissing(parent);
  }

  async function install() {
    if (!folder) return;
    busy = true;
    error = "";
    try {
      report = await api.installRecord({
        path: folder.path,
        personId: id,
        personName: name.trim(),
        profile,
        git,
        identity: git && identityMissing ? identity : null,
      });
      step = 6;
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="panel">
  <h1>Criar um registro novo</h1>
  <p class="muted">Passo {Math.min(step, 5)} de 5</p>

  {#if step === 1}
    <h2>Onde guardar</h2>
    <p>O registro é uma pasta comum com arquivos Markdown e CSV. Escolha onde criá-la.</p>
    <div class="row">
      <button onclick={pickParent}>Escolher local…</button>
      <code>{parent || "nenhum local escolhido"}</code>
    </div>
    <label class="field"><span>Nome da pasta</span><input type="text" bind:value={folderName} onchange={check} /></label>
    {#if folder}
      <p class="muted">Será criada em <code>{folder.path}</code></p>
      {#if folder.sync_warning}<div class="warn">{SYNC_WARNING}</div>{/if}
      {#if folder.kind === "adoptable"}
        <div class="warn">
          Esta pasta já tem um registro no formato antigo (sem <code>.health/</code>).
          <button class="link" onclick={() => folder && onadopt(folder)}>Adotar esta pasta</button>
        </div>
      {:else if folder.kind === "record"}
        <div class="warn">
          Esta pasta já é um registro. <button class="link" onclick={() => folder && onopen(folder.path)}>Abrir</button>
        </div>
      {:else if folder.kind === "other"}
        <div class="error">Esta pasta já existe e não está vazia. Escolha outro nome ou local.</div>
      {/if}
    {/if}
    <div class="actions">
      <button onclick={oncancel}>Cancelar</button>
      <button class="primary" disabled={!folder || (folder.kind !== "missing" && folder.kind !== "empty")} onclick={() => (step = 2)}>Próximo</button>
    </div>
  {:else if step === 2}
    <h2>Primeira pessoa</h2>
    <p>Você pode adicionar outras pessoas depois.</p>
    <label class="field"><span>Nome</span><input type="text" bind:value={name} oninput={onName} /></label>
    <label class="field">
      <span>Id (nome da pasta em people/: minúsculas, números e hífen)</span>
      <input type="text" bind:value={id} oninput={() => (idEdited = true)} />
    </label>
    {#if id && !idValid}<div class="error">Use só letras minúsculas sem acento, números e hífen.</div>{/if}
    <div class="actions">
      <button onclick={() => (step = 1)}>Voltar</button>
      <button class="primary" disabled={!name.trim() || !idValid} onclick={() => (step = 3)}>Próximo</button>
    </div>
  {:else if step === 3}
    <h2>Idioma e perfil</h2>
    <label class="field"><span>Idioma</span><select disabled><option>Português (Brasil)</option></select></label>
    <label class="field"><span>País</span><select disabled><option>Brasil</option></select></label>
    <h3>Quem vai usar</h3>
    {#each Object.entries(PROFILE_LABEL) as [value, label]}
      <label class="row"><input type="radio" bind:group={profile} {value} /> {label}</label>
    {/each}
    <p class="muted">
      No perfil leigo o agente usa linguagem simples, explica os termos e nunca sugere mudar remédios.
    </p>
    <div class="actions">
      <button onclick={() => (step = 2)}>Voltar</button>
      <button class="primary" onclick={toGit}>Próximo</button>
    </div>
  {:else if step === 4}
    <h2>Histórico de versões</h2>
    <label class="row">
      <input type="checkbox" bind:checked={git} disabled={!gitAvailable} onchange={toGit} />
      Versionar com git (cada alteração aprovada vira um commit local)
    </label>
    {#if !gitAvailable}
      <p class="muted">O git não foi encontrado neste computador. Instale-o se quiser histórico de versões.</p>
    {/if}
    {#if git && identityMissing}<IdentityFields bind:identity />{/if}
    <div class="actions">
      <button onclick={() => (step = 3)}>Voltar</button>
      <button class="primary" disabled={git && identityMissing && (!identity.name.trim() || !identity.email.trim())} onclick={() => (step = 5)}>Próximo</button>
    </div>
  {:else if step === 5}
    <h2>Resumo</h2>
    <ul>
      <li>Pasta: <code>{folder?.path}</code></li>
      <li>Pessoa: {name} (<code>{id}</code>)</li>
      <li>Idioma: português (Brasil); país: Brasil</li>
      <li>Perfil: {PROFILE_LABEL[profile]}</li>
      <li>git: {git ? "sim" : "não"}</li>
    </ul>
    <div class="actions">
      <button onclick={() => (step = 4)} disabled={busy}>Voltar</button>
      <button class="primary" onclick={install} disabled={busy}>{busy ? "Instalando…" : "Criar registro"}</button>
    </div>
  {:else if step === 6 && report}
    <h2>Registro criado</h2>
    <ReportView {report} />
    <div class="actions">
      <button class="primary" onclick={() => folder && onopen(folder.path)}>Abrir o registro</button>
    </div>
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>
