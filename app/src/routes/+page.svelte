<script lang="ts">
  import { onMount } from "svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { api, errorText, type AppStateView, type FolderInfo, type RecordInfo } from "$lib/api";
  import { initialLocale, locale, setLocale, t } from "$lib/i18n";
  import Notices from "$lib/components/Notices.svelte";
  import Home from "$lib/components/Home.svelte";
  import CreateWizard from "$lib/components/CreateWizard.svelte";
  import AdoptWizard from "$lib/components/AdoptWizard.svelte";
  import Shell from "$lib/components/Shell.svelte";
  import Alerts from "$lib/components/Alerts.svelte";
  import { update } from "$lib/update.svelte";
  import { setTheme } from "$lib/theme.svelte";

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
  let restoring = $state(false);

  async function home() {
    app = await api.appState();
    setLocale(initialLocale(app.ui_language));
    setTheme(app.ui_theme);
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
    const path = await openDialog({ directory: true, title: t("page.pick_title") });
    if (typeof path !== "string") return;
    try {
      const f = await api.inspectFolder(path);
      if (f.kind === "record") await openRecord(f.path);
      else if (f.kind === "adoptable") screen = { name: "adopt", folder: f };
      else if (f.kind === "empty" || f.kind === "missing")
        error = t("page.folder_empty");
      else error = t("page.not_record");
    } catch (e) {
      error = errorText(e);
    }
  }

  async function restore() {
    error = "";
    restoring = true;
    try {
      const path = await api.restoreBackup(t("home.restore_zip"), t("home.restore_folder"));
      if (path) await openRecord(path);
    } catch (e) {
      error = errorText(e);
    } finally {
      restoring = false;
    }
  }

  // Visual redesign spec R18: only the list changes; the folder stays.
  async function forget(path: string) {
    error = "";
    try {
      await api.forgetRecent(path);
      app = await api.appState();
    } catch (e) {
      error = errorText(e);
    }
  }

  async function close() {
    await api.closeRecord();
    await home();
  }

  async function openDemo() {
    error = "";
    try {
      screen = { name: "record", info: await api.openDemo(locale.current) };
    } catch (e) {
      error = errorText(e);
    }
  }

  // "Criar meu registro" in the demo: close it, then the create wizard.
  async function createFromDemo() {
    await close();
    screen = { name: "create" };
  }
</script>

<div class="app" class:record={screen.name === "record"}>
  {#if screen.name === "record"}
    {#key screen.info.root}
      <Shell initial={screen.info} version={app?.app_version ?? ""} onclose={close} oncreate={createFromDemo} />
    {/key}
  {:else}
    <!-- The record screen mounts its own, below its header. -->
    <Alerts />
    <main class="page">
      {#if screen.name === "notices"}
        <div class="panel">
          <h1>{t("notices.title")}</h1>
          <Notices onaccept={accept} />
        </div>
      {:else if screen.name === "home" && app}
        <Home state={app} {restoring} onrestore={restore} oncreate={() => (screen = { name: "create" })} onpick={pick} onopen={openRecord} ondemo={openDemo} onforget={forget} />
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
  <footer>{t("disclaimer")} {t("footer.ai")}</footer>
</div>

<style>
  .app { min-height: 100vh; padding-bottom: 2.5rem; }
  /* Spec §4.3: on the record screen it spans the content column, so the sidebar stays clear. */
  .record footer { left: var(--sidebar-w); }
  footer { position: fixed; bottom: 0; left: 0; right: 0; padding: 0.45rem 1.25rem; font-size: 0.8rem; color: var(--muted); background: var(--panel); border-top: 1px solid var(--line); text-align: center; }
</style>
