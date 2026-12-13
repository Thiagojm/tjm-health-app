<script lang="ts">
  import { onMount } from "svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type AppStateView, type FolderInfo, type RecordInfo } from "$lib/api";
  import { DISCLAIMER } from "$lib/text";
  import Notices from "$lib/components/Notices.svelte";
  import Home from "$lib/components/Home.svelte";
  import CreateWizard from "$lib/components/CreateWizard.svelte";
  import AdoptWizard from "$lib/components/AdoptWizard.svelte";
  import Shell from "$lib/components/Shell.svelte";
  import UpdateBanner from "$lib/components/UpdateBanner.svelte";
  import { update } from "$lib/update.svelte";

  type Screen =
    | { name: "loading" }
    | { name: "notices" }
    | { name: "home" }
    | { name: "create" }
    | { name: "adopt"; folder: FolderInfo & { kind: "adoptable" } }
    | { name: "record"; info: RecordInfo };

  let screen: Screen = $state({ name: "loading" });
  let app: AppStateView | null = $state(null);
  let error = $state("");

  async function home() {
    app = await api.appState();
    screen = app.notices_accepted ? { name: "home" } : { name: "notices" };
    // The notices disclose the check, so it waits for them.
    if (app.notices_accepted) update.startup();
  }

  onMount(() => {
    home().catch((e) => (error = errorText(e)));
  });

  async function accept() {
    await api.acceptNotices();
    await home();
  }

  async function openRecord(path: string) {
    error = "";
    try {
      screen = { name: "record", info: await api.openRecord(path) };
    } catch (e) {
      error = errorText(e);
      await home();
    }
  }

  async function pick() {
    error = "";
    const path = await openDialog({ directory: true, title: "Abrir a pasta do registro" });
    if (typeof path !== "string") return;
    try {
      const f = await api.inspectFolder(path);
      if (f.kind === "record") await openRecord(f.path);
      else if (f.kind === "adoptable") screen = { name: "adopt", folder: f };
      else if (f.kind === "empty" || f.kind === "missing")
        error = "Esta pasta está vazia. Use “Criar um registro novo”.";
      else error = "Esta pasta não parece um registro de saúde (não tem .health/ nem people/).";
    } catch (e) {
      error = errorText(e);
    }
  }

  async function close() {
    await api.closeRecord();
    await home();
  }
</script>

<div class="app">
  <UpdateBanner />
  {#if screen.name === "record"}
    {#key screen.info.root}
      <Shell initial={screen.info} version={app?.app_version ?? ""} onclose={close} />
    {/key}
  {:else}
    <main class="page">
      {#if screen.name === "notices"}
        <div class="panel">
          <h1>Antes de começar</h1>
          <Notices onaccept={accept} />
        </div>
      {:else if screen.name === "home" && app}
        <Home state={app} oncreate={() => (screen = { name: "create" })} onpick={pick} onopen={openRecord} />
      {:else if screen.name === "create" && app}
        <CreateWizard
          gitAvailable={app.git_available}
          oncancel={home}
          onopen={openRecord}
          onadopt={(f) => f.kind === "adoptable" && (screen = { name: "adopt", folder: f })}
        />
      {:else if screen.name === "adopt" && app}
        <AdoptWizard folder={screen.folder} gitAvailable={app.git_available} oncancel={home} onopen={openRecord} />
      {/if}
      {#if error}<div class="error">{error}</div>{/if}
    </main>
  {/if}
  <footer>{DISCLAIMER} Análises feitas por IA podem conter erros.</footer>
</div>

<style>
  .app { min-height: 100vh; padding-bottom: 2.5rem; }
  footer { position: fixed; bottom: 0; left: 0; right: 0; padding: 0.45rem 1.25rem; font-size: 0.8rem; color: var(--muted); background: var(--panel); border-top: 1px solid var(--line); text-align: center; }
</style>
