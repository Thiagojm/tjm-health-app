<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import {
    api, errorText, type Change, type CopyResult, type Document, type Hit, type PersonData, type Prompt, type RecordInfo,
    type SearchResult,
  } from "$lib/api";
  import FirstSteps from "./FirstSteps.svelte";
  import Inbox from "./Inbox.svelte";
  import Settings from "./Settings.svelte";
  import About from "./About.svelte";
  import Overview from "./Overview.svelte";
  import Recommendations from "./Recommendations.svelte";
  import Questions from "./Questions.svelte";
  import PromptNote from "./PromptNote.svelte";
  import ConsultSummary from "./ConsultSummary.svelte";
  import Labs from "./Labs.svelte";
  import Measurements from "./Measurements.svelte";
  import Timeline from "./Timeline.svelte";
  import Imaging from "./Imaging.svelte";
  import CompareView from "./CompareView.svelte";
  import DocumentView from "./DocumentView.svelte";
  import SearchResults from "./SearchResults.svelte";
  import Upgrade from "./Upgrade.svelte";
  import AddPerson from "./AddPerson.svelte";
  import Onboarding, { onboardingSteps } from "./Onboarding.svelte";
  import Alerts from "./Alerts.svelte";
  import Sidebar, { type NavItem } from "./Sidebar.svelte";
  import TopBar from "./TopBar.svelte";
  import PageHeader from "./PageHeader.svelte";
  import { NAV_ICON } from "$lib/icons";
  import { alerts, type Alert } from "$lib/alerts.svelte";
  import { backup } from "$lib/backup.svelte";
  import { demo } from "$lib/demo.svelte";
  import { fmtDate, localISO, t } from "$lib/i18n";
  import { badge } from "$lib/prompts";

  let {
    initial,
    version,
    onclose,
    oncreate,
  }: { initial: RecordInfo; version: string; onclose: () => void; oncreate: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let info: RecordInfo = $state(initial);
  // svelte-ignore state_referenced_locally
  demo.active = initial.demo;
  // svelte-ignore state_referenced_locally
  let person = $state(initial.people[0]?.id ?? "");
  let tab = $state("overview");
  let data: PersonData | null = $state(null);
  let latest: Document | null = $state(null);
  let docs: Document[] = $state([]);
  /** Imaging reports shown side by side: [newer, older]. */
  let compare: [string, string] | null = $state(null);
  let results: CopyResult[] = $state([]);
  let dragging = $state(false);
  /** The "+ Pessoa" form is shown in place of the tab. */
  let adding = $state(false);
  /** The visit summary is shown in place of the Overview tab. */
  let summary = $state(false);
  let error = $state("");
  let loadError = $state("");
  /** Person whose first load already decided whether to open the onboarding. */
  let autoOpened = "";
  const unlisten: (() => void)[] = [];

  async function refresh() {
    try {
      info = await api.recordInfo();
      if (!info.people.some((p) => p.id === person)) person = info.people[0]?.id ?? "";
    } catch (e) {
      error = errorText(e);
    }
  }

  /** Number of the last load started; an answer to an older one is dropped. */
  let loadSeq = 0;

  async function loadData() {
    const seq = ++loadSeq;
    if (!person) return;
    try {
      const d = await api.loadPerson(person, localISO());
      const path = d.analyses[0]?.path;
      const doc = path ? await api.readDocument(path).catch(() => null) : null;
      if (seq !== loadSeq) return;
      latest = doc;
      data = d;
      loadError = "";
      // Spec R8: on record open and on person change, open the checklist
      // while it is neither complete nor dismissed.
      if (autoOpened !== d.id && !info.demo) {
        autoOpened = d.id;
        const s = onboardingOf(d.id);
        if (!s.dismissed && !onboardingSteps(d.onboarding, s).every(Boolean)) go("start");
      }
    } catch (e) {
      if (seq === loadSeq) loadError = errorText(e);
    }
  }

  $effect(() => {
    void person;
    // Never show one person's data under another's name while loading.
    data = null;
    latest = null;
    loadError = "";
    docs = [];
    query = "";
    loadData();
  });

  // Record search (roadmap phase 4 spec §4.1): 2+ characters, debounced
  // 300 ms; the results replace the main area until a hit is opened, the
  // box is cleared, Escape is pressed, or a tab is chosen.
  let query = $state("");
  let found: SearchResult | null = $state(null);
  let searching = $state(false);
  let searchOpen = $state(false);
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  const searchQuery = $derived(query.trim());
  const showSearch = $derived(searchOpen && searchQuery.length >= 2);
  $effect(() => {
    const q = searchQuery;
    const p = person;
    clearTimeout(searchTimer);
    if (q.length < 2 || !p) {
      found = null;
      searching = false;
      return;
    }
    searching = true;
    searchTimer = setTimeout(async () => {
      try {
        const r = await api.search(p, q);
        if (q === searchQuery && p === person) found = r;
      } catch (e) {
        error = errorText(e);
      } finally {
        if (q === searchQuery) searching = false;
      }
    }, 300);
  });

  function onSearchKey(e: KeyboardEvent) {
    if (e.key === "Escape") {
      query = "";
      searchOpen = false;
    }
  }

  async function scrollTo(id: string) {
    await tick();
    document.getElementById(id)?.scrollIntoView({ block: "start" });
  }

  // Spec R6: each hit opens where its data is shown.
  async function pick(h: Hit) {
    if (h.kind === "document") {
      searchOpen = false;
      docs = [];
      compare = null;
      await open(h.path);
    } else if (h.kind === "lab") {
      go("labs");
      if (h.analyte) await scrollTo(`analyte-${h.analyte}`);
    } else if (h.kind === "measurement") {
      go("measurements");
      const m = h.metric;
      const chart = data?.measurements.find((c) => c.id === m || c.lines.some((l) => l.metric === m));
      if (chart) await scrollTo(`metric-${chart.id}`);
    } else if (h.kind === "problem" || h.kind === "action") {
      go("overview");
    }
  }

  // Prompt catalog (spec §4.4): loaded once per person; copying marks it seen.
  let prompts: Prompt[] = $state([]);
  let promptsError = $state("");
  $effect(() => {
    const p = person;
    prompts = [];
    if (!p) return;
    api.prompts(p).then((list) => {
      if (p === person) {
        prompts = list;
        promptsError = "";
      }
    }).catch((e) => (promptsError = errorText(e)));
  });
  // Interview block prompts live in the checklist and do not mark the tab.
  const promptsPending = $derived(prompts.some((p) => p.group !== "interview" && badge(p) != null));

  // Spec §4.4: in the demo step 1 counts as done and nothing is stored.
  const onboardingOf = (id: string) =>
    info.demo ? { agent_done: true, dismissed: false } : (info.onboarding[id] ?? { agent_done: false, dismissed: false });
  async function setOnboarding(change: { agentDone?: boolean; dismissed?: boolean }) {
    const p = person;
    try {
      info.onboarding = { ...info.onboarding, [p]: await api.setOnboarding(p, change) };
    } catch (e) {
      error = errorText(e);
    }
  }
  const prompt = (key: string) => prompts.find((p) => p.key === key);
  function onseen(p: Prompt) {
    const i = prompts.findIndex((x) => x.key === p.key);
    if (i >= 0) prompts[i] = { ...prompts[i], seen: prompts[i].hash };
  }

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
    const p = person;
    try {
      if (path.toLowerCase().endsWith(".md")) {
        const doc = await api.readDocument(path);
        if (p === person) docs = [...docs, doc];
      } else await api.openAttachment(path);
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
  onDestroy(() => {
    unlisten.forEach((u) => u());
    alerts.record = [];
    alerts.root = "";
    backup.reset();
    demo.active = false;
  });

  const BACKUP_DAYS = 30;

  // Spec §4.2: this record's alerts; the area adds the update alert and sorts.
  $effect(() => {
    const list: Alert[] = [];
    const up = info.upgrade;
    if (info.demo) {
      // Spec §4.4: explains the read-only state, so the read-only alert is off.
      list.push({
        id: "demo", level: "info", text: t("demo.alert"),
        action: { label: t("demo.create"), run: oncreate }, dismissible: false,
      });
    } else if (info.read_only) {
      list.push({
        id: "read-only", level: "warn", title: t("shell.read_only"), text: t("shell.read_only_text"),
        detail: info.read_only_reason ?? undefined, dismissible: false,
      });
    }
    // Phase 3 spec §4.3: shown on every tab while an urgent action is open.
    const urgent = data?.actions.filter((a) => a.priority === "urgent").length ?? 0;
    if (urgent) {
      list.push({
        id: "urgent", level: "urgent",
        text: urgent === 1 ? t("alerts.urgent.one") : t("alerts.urgent.many", { count: urgent }),
        action: { label: t("alerts.see"), run: () => go("recommendations") }, dismissible: false,
      });
    }
    const overdue = data?.actions.filter((a) => a.overdue).length ?? 0;
    if (overdue) {
      list.push({
        id: "overdue", level: "warn",
        text: overdue === 1 ? t("alerts.overdue.one") : t("alerts.overdue.many", { count: overdue }),
        action: { label: t("alerts.see"), run: () => go("overview") }, dismissible: true,
      });
    }
    if (up?.needed && tab !== "upgrade") {
      list.push({
        id: "upgrade", level: "info",
        text: up.schema_outdated
          ? t("shell.schema_new")
          : up.from === up.to
            ? t("shell.settings_changed")
            : t("shell.method_new", { from: up.from, to: up.to }),
        action: { label: t("shell.review_upgrade"), run: () => go("upgrade") }, dismissible: false,
      });
    } else if (up?.newer) {
      list.push({ id: "newer-method", level: "warn", text: t("shell.newer", { from: up.from }), dismissible: false });
    }
    const hasData = !!data && (data.timeline.length > 0 || data.labs.length > 0 || data.actions.length > 0);
    const last = info.last_backup;
    if (!info.demo && hasData && (last == null || Date.now() / 1000 - last > BACKUP_DAYS * 86400)) {
      list.push({
        id: "backup", level: "info",
        text: last == null ? t("alerts.backup.never") : t("alerts.backup.old", { date: fmtDate(localISO(new Date(last * 1000))) }),
        action: { label: t("alerts.backup.run"), run: runBackup }, dismissible: true,
      });
    }
    alerts.root = info.root;
    alerts.record = list;
  });

  function runBackup() {
    go("settings");
    backup.run(refresh);
  }

  // Visual redesign spec §4.3: sidebar entries and the header of each tab.
  const nav: NavItem[] = $derived([
    { key: "overview", label: t("tab.overview"), icon: NAV_ICON.overview, group: "health" },
    { key: "recommendations", label: t("tab.recommendations"), icon: NAV_ICON.recommendations, group: "health" },
    { key: "questions", label: t("tab.questions"), icon: NAV_ICON.questions, group: "health" },
    { key: "labs", label: t("tab.labs"), icon: NAV_ICON.labs, group: "health" },
    { key: "imaging", label: t("tab.imaging"), icon: NAV_ICON.imaging, group: "health" },
    { key: "measurements", label: t("tab.measurements"), icon: NAV_ICON.measurements, group: "health" },
    { key: "timeline", label: t("tab.timeline"), icon: NAV_ICON.timeline, group: "health" },
    { key: "inbox", label: t("tab.inbox"), icon: NAV_ICON.inbox, group: "record", badge: info.inbox_count },
    { key: "start", label: t("tab.start"), icon: NAV_ICON.start, group: "record", dot: promptsPending },
    { key: "settings", label: t("tab.settings"), icon: NAV_ICON.settings, group: "footer" },
    { key: "about", label: t("tab.about"), icon: NAV_ICON.about, group: "footer" },
  ]);
  const DESC: Record<string, () => string> = {
    overview: () => t("page.overview.desc"),
    recommendations: () => t("page.recommendations.desc"),
    questions: () => t("page.questions.desc"),
    labs: () => t("page.labs.desc"),
    imaging: () => t("page.imaging.desc"),
    measurements: () => t("page.measurements.desc"),
    timeline: () => t("page.timeline.desc"),
    inbox: () => t("page.inbox.desc"),
    start: () => t("page.start.desc"),
    settings: () => t("page.settings.desc"),
    about: () => t("page.about.desc"),
  };
  /** The tab view itself is shown (not a document, search, form or sub-view). */
  const covered = $derived(adding || showSearch || docs.length > 0);
  const comparing = $derived.by(() => {
    const d: PersonData | null = data;
    return tab === "imaging" && !!compare && !!d?.imaging.some((i) => i.path === compare?.[0]);
  });
  const header = $derived(
    covered || comparing || (tab === "overview" && summary) ? null : nav.find((n) => n.key === tab) ?? null,
  );

  function go(key: string) {
    tab = key;
    searchOpen = false;
    docs = [];
    compare = null;
    adding = false;
    summary = false;
  }

  // Spec R9: select the new person and open its first steps.
  async function added(id: string) {
    await refresh();
    if (info.people.some((p) => p.id === id)) person = id;
    go("start");
  }
</script>

<div class="shell">
<Sidebar
  items={nav} active={covered ? "" : tab} people={info.people} {person} readOnly={info.read_only}
  ongo={go} onperson={(id) => (person = id)} onadd={() => { adding = true; docs = []; }}
/>

<div class="content">
<TopBar
  bind:query root={info.root} onsearch={() => (searchOpen = true)} onkeydown={onSearchKey}
  onfolder={() => api.openFolder()} onswitch={onclose}
/>

<Alerts />

<main class="page" class:wide={tab === "labs" || tab === "measurements" || tab === "overview" || (tab === "imaging" && !!compare)}>
  {#if header}
    <PageHeader icon={header.icon} title={header.label} description={DESC[header.key]()}>
      {#snippet actions()}
        {#if header?.key === "overview" && data && !loadError}
          <button onclick={() => (summary = true)}>{t("summary.open")}</button>
        {/if}
      {/snippet}
    </PageHeader>
  {/if}
  {#if adding}
    <AddPerson onadded={added} oncancel={() => (adding = false)} />
  {:else if showSearch}
    <SearchResults
      query={searchQuery} result={found} {searching} onpick={pick}
      onclose={() => { query = ""; searchOpen = false; }}
    />
  {:else if docs.length}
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
    <PromptNote language={info.config?.record.language} />
    {#if person}
      {#if data && data.id === person}
        {#key person}
          <Onboarding
            progress={data.onboarding} choices={onboardingOf(person)} {prompts} {onseen}
            onstate={setOnboarding} ontab={go} readOnly={info.demo}
          />
        {/key}
      {/if}
      <FirstSteps
        {prompts} error={promptsError} {onseen}
        outdated={!!info.upgrade?.needed && (info.upgrade.from !== info.upgrade.to || info.upgrade.schema_outdated)}
        onupgrade={() => go("upgrade")}
      />
    {:else}<p>{t("shell.no_people.a")} <code>people/</code>{t("shell.no_people.b")}</p>{/if}
  {:else if tab === "inbox"}
    <PromptNote language={info.config?.record.language} />
    <Inbox readOnly={info.read_only} count={info.inbox_count} {results} oncopy={copy} prompt={prompt("import_inbox")} {onseen} />
  {:else if tab === "settings"}
    <Settings {info} onchanged={refresh} />
  {:else if tab === "about"}
    <About {version} />
  {:else if loadError}
    <div class="error">{t("shell.load_error", { error: loadError })}</div>
  {:else if !data}
    <p class="muted">{t("common.loading")}</p>
  {:else if tab === "overview" && summary}
    <ConsultSummary
      {data} name={info.people.find((p) => p.id === data?.id)?.name ?? data.id}
      prompt={prompt("health_summary")} onopen={open} onback={() => (summary = false)} {onseen}
    />
  {:else if tab === "overview"}
    <Overview
      {data} {latest} readOnly={info.read_only} onopen={open} ontab={go} analysis={prompt("analysis")} question={prompt("question")} {onseen}
    />
  {:else if tab === "recommendations"}
    <PromptNote language={info.config?.record.language} />
    <Recommendations {data} {prompt} onopen={open} {onseen} />
  {:else if tab === "questions"}
    <PromptNote language={info.config?.record.language} />
    <Questions questions={data.questions} prompt={prompt("question")} onopen={open} {onseen} />
  {:else if tab === "labs"}
    <Labs panels={data.labs} onopen={open} onstart={() => go("start")} />
  {:else if tab === "measurements"}
    <Measurements charts={data.measurements} onstart={() => go("start")} />
  {:else if comparing && compare}
    <CompareView newer={compare[0]} older={compare[1]} onopen={open} onback={() => (compare = null)} />
  {:else if tab === "imaging"}
    <Imaging items={data.imaging} onopen={open} oncompare={(newer, older) => (compare = [newer, older])} onstart={() => go("start")} />
  {:else if tab === "timeline"}
    <Timeline items={data.timeline} onopen={open} onstart={() => go("start")} />
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</main>
</div>
</div>

{#if dragging}<div class="dropzone">{t("shell.drop")}</div>{/if}

<style>
  .shell { display: grid; grid-template-columns: var(--sidebar-w) minmax(0, 1fr); min-height: 100vh; }
  .content { min-width: 0; }
  main.wide { max-width: 1180px; }
  main { max-width: 900px; }
  .dropzone { position: fixed; inset: 0; background: color-mix(in srgb, var(--brand-600) 15%, transparent); border: 4px dashed var(--accent); display: grid; place-items: center; font-size: 1.4rem; color: var(--accent); pointer-events: none; }
</style>
