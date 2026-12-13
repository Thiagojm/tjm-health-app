<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import {
    api, errorText, type Change, type CopyResult, type Document, type PersonData, type RecordInfo,
  } from "$lib/api";
  import FirstSteps from "./FirstSteps.svelte";
  import Inbox from "./Inbox.svelte";
  import Settings from "./Settings.svelte";
  import About from "./About.svelte";
  import Overview from "./Overview.svelte";
  import Labs from "./Labs.svelte";
  import Measurements from "./Measurements.svelte";
  import Timeline from "./Timeline.svelte";
  import DocumentView from "./DocumentView.svelte";
  import Upgrade from "./Upgrade.svelte";
  import { t } from "$lib/i18n";

  let { initial, version, onclose }: { initial: RecordInfo; version: string; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let info: RecordInfo = $state(initial);
  // svelte-ignore state_referenced_locally
  let person = $state(initial.people[0]?.id ?? "");
  let tab = $state("overview");
  let data: PersonData | null = $state(null);
  let latest: Document | null = $state(null);
  let docs: Document[] = $state([]);
  let results: CopyResult[] = $state([]);
  let dragging = $state(false);
  let error = $state("");
  let loadError = $state("");
  let first = true;
  const unlisten: (() => void)[] = [];

  async function refresh() {
    try {
      info = await api.recordInfo();
      if (!info.people.some((p) => p.id === person)) person = info.people[0]?.id ?? "";
    } catch (e) {
      error = errorText(e);
    }
  }

  async function loadData() {
    if (!person) {
      data = null;
      return;
    }
    try {
      const d = await api.loadPerson(person);
      const path = d.analyses[0]?.path;
      latest = path ? await api.readDocument(path).catch(() => null) : null;
      data = d;
      loadError = "";
      if (first) {
        first = false;
        if (!d.timeline.length && !d.labs.length && !d.actions.length) tab = "start";
      }
    } catch (e) {
      loadError = errorText(e);
    }
  }

  $effect(() => {
    void person;
    docs = [];
    loadData();
  });

  async function onChange(c: Change) {
    if (c.all) await refresh();
    if (c.all || c.people.includes(person)) await loadData();
    const top = docs.at(-1);
    if (top) {
      try {
        docs[docs.length - 1] = await api.readDocument(top.path);
      } catch {
        // The file was removed or is mid-write; keep the last good copy.
      }
    }
  }

  async function open(path: string) {
    error = "";
    try {
      if (path.toLowerCase().endsWith(".md")) docs = [...docs, await api.readDocument(path)];
      else await api.openAttachment(path);
    } catch (e) {
      error = errorText(e);
    }
  }

  async function copy(paths: string[]) {
    if (info.read_only) return;
    try {
      results = await api.copyToInbox(paths);
      docs = [];
      tab = "inbox";
      await refresh();
    } catch (e) {
      error = errorText(e);
    }
  }

  onMount(async () => {
    unlisten.push(await api.onRecordChanged(onChange));
    unlisten.push(
      await getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === "over" || e.payload.type === "enter") dragging = !info.read_only;
        else if (e.payload.type === "leave") dragging = false;
        else if (e.payload.type === "drop") {
          dragging = false;
          copy(e.payload.paths);
        }
      }),
    );
  });
  onDestroy(() => unlisten.forEach((u) => u()));

  const tabs = $derived([
    ["overview", t("tab.overview")],
    ["labs", t("tab.labs")],
    ["measurements", t("tab.measurements")],
    ["timeline", t("tab.timeline")],
    ["inbox", t("tab.inbox", { count: info.inbox_count })],
    ["start", t("tab.start")],
    ["settings", t("tab.settings")],
    ["about", t("tab.about")],
  ]);

  function go(key: string) {
    tab = key;
    docs = [];
  }
</script>

<header>
  <div class="row">
    <strong>{t("app.name")}</strong>
    <code class="path" title={info.root}>{info.root}</code>
  </div>
  <div class="row">
    {#if info.people.length > 1}
      <select bind:value={person} aria-label={t("shell.person")}>
        {#each info.people as p}<option value={p.id}>{p.name}</option>{/each}
      </select>
    {:else if info.people.length === 1}
      <span>{info.people[0].name}</span>
    {/if}
    <button onclick={() => api.openFolder()}>{t("common.open_folder")}</button>
    <button onclick={onclose}>{t("shell.switch")}</button>
  </div>
</header>

{#if info.read_only}
  <div class="warn banner">
    <strong>{t("shell.read_only")}</strong> {t("shell.read_only_text")}
    {#if info.read_only_reason}<div class="muted">{info.read_only_reason}</div>{/if}
  </div>
{:else if info.upgrade?.needed && tab !== "upgrade"}
  <div class="info banner row">
    <span>
      {#if info.upgrade.from === info.upgrade.to}
        {t("shell.settings_changed")}
      {:else}
        {t("shell.method_new", { from: info.upgrade.from, to: info.upgrade.to })}
      {/if}
    </span>
    <button class="primary" onclick={() => go("upgrade")}>{t("shell.review_upgrade")}</button>
  </div>
{:else if info.upgrade?.newer}
  <div class="warn banner">
    {t("shell.newer", { from: info.upgrade.from })}
  </div>
{/if}

<nav>
  {#each tabs as [key, label]}
    <button class:active={tab === key && !docs.length} onclick={() => go(key)}>{label}</button>
  {/each}
</nav>

<main class="page" class:wide={tab === "labs" || tab === "measurements" || tab === "overview"}>
  {#if docs.length}
    <DocumentView
      doc={docs[docs.length - 1]}
      canBack={docs.length > 1}
      onback={() => (docs = docs.slice(0, -1))}
      onclose={() => (docs = [])}
      onopen={open}
    />
  {:else if tab === "upgrade" && info.upgrade}
    <Upgrade status={info.upgrade} ondone={refresh} oncancel={() => go("overview")} />
  {:else if tab === "start"}
    {#if person}<FirstSteps {person} />{:else}<p>{t("shell.no_people.a")} <code>people/</code>{t("shell.no_people.b")}</p>{/if}
  {:else if tab === "inbox"}
    <Inbox readOnly={info.read_only} count={info.inbox_count} {results} oncopy={copy} />
  {:else if tab === "settings"}
    <Settings {info} onchanged={refresh} />
  {:else if tab === "about"}
    <About {version} />
  {:else if loadError}
    <div class="error">{t("shell.load_error", { error: loadError })}</div>
  {:else if !data}
    <p class="muted">{t("common.loading")}</p>
  {:else if tab === "overview"}
    <Overview {data} {latest} readOnly={info.read_only} onopen={open} ontab={go} />
  {:else if tab === "labs"}
    <Labs panels={data.labs} onopen={open} />
  {:else if tab === "measurements"}
    <Measurements charts={data.measurements} />
  {:else if tab === "timeline"}
    <Timeline items={data.timeline} onopen={open} />
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</main>

{#if dragging}<div class="dropzone">{t("shell.drop")}</div>{/if}

<style>
  header { display: flex; justify-content: space-between; align-items: center; gap: 1rem; padding: 0.6rem 1.25rem; background: var(--panel); border-bottom: 1px solid var(--line); flex-wrap: wrap; }
  .path { color: var(--muted); max-width: 32rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  nav { display: flex; gap: 0.25rem; padding: 0.5rem 1.25rem 0; border-bottom: 1px solid var(--line); background: var(--panel); flex-wrap: wrap; position: sticky; top: 0; z-index: 2; }
  nav button { border: none; border-bottom: 2px solid transparent; border-radius: 0; background: none; }
  nav button.active { border-bottom-color: var(--accent); color: var(--accent); }
  .banner { margin: 0; border-radius: 0; padding: 0.6rem 1.25rem; }
  .info.banner { background: #eef5f2; border-bottom: 1px solid var(--line); justify-content: space-between; }
  main.wide { max-width: 1100px; }
  .dropzone { position: fixed; inset: 0; background: rgba(47, 111, 94, 0.15); border: 4px dashed var(--accent); display: grid; place-items: center; font-size: 1.4rem; color: var(--accent); pointer-events: none; }
</style>
