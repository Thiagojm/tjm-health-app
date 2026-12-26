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
  import Overview from "./Overview.svelte";
  import Recommendations, { type RecView } from "./Recommendations.svelte";
  import Questions from "./Questions.svelte";
  import PromptNote from "./PromptNote.svelte";
  import ConsultSummary from "./ConsultSummary.svelte";
  import Exams, { type ExamView } from "./Exams.svelte";
  import Timeline from "./Timeline.svelte";
  import CompareView from "./CompareView.svelte";
  import DocumentView from "./DocumentView.svelte";
  import SearchResults from "./SearchResults.svelte";
  import Upgrade from "./Upgrade.svelte";
  import AddPerson from "./AddPerson.svelte";
  import Onboarding from "./Onboarding.svelte";
  import Alerts from "./Alerts.svelte";
  import Sidebar, { type NavItem } from "./Sidebar.svelte";
  import TopBar from "./TopBar.svelte";
  import PageHeader from "./PageHeader.svelte";
  import { NAV_ICON } from "$lib/icons";
  import { alerts, type Alert } from "$lib/alerts.svelte";
  import { backup } from "$lib/backup.svelte";
  import { demo } from "$lib/demo.svelte";
  import { fmtDate, localISO, t } from "$lib/i18n";
  import { emptyLabsState } from "$lib/labs";
  import { homeActions, nextStep, onboardingSteps } from "$lib/nextStep";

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
  let docs: Document[] = $state([]);
  /** Imaging reports shown side by side: [newer, older]. */
  let compare: [string, string] | null = $state(null);
  let results: CopyResult[] = $state([]);
  let dragging = $state(false);
  /** The "+ Pessoa" form is shown in place of the tab. */
  let adding = $state(false);
  /** The view shown in place of Início: the health summary or the full history. */
  let sub: "summary" | "history" | null = $state(null);
  /** Selected view of Exames, kept while the record is open. */
  let examView: ExamView = $state("labs");
  /** Filters and open rows of Labs, kept until the person changes. */
  let labs = $state(emptyLabsState());
  /** Filter of Recomendações; navigating there shows everything again. */
  let recView: RecView = $state("all");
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
      if (seq !== loadSeq) return;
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
    labs = emptyLabsState();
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
      labs.returnTo = null;
      docs = [];
      compare = null;
      await open(h.path);
    } else if (h.kind === "lab") {
      examView = "labs";
      go("exams");
      // The analyte must be listed and open, whatever the filters were.
      const open = h.analyte && !labs.open.includes(h.analyte) ? [...labs.open, h.analyte] : labs.open;
      labs = { ...emptyLabsState(), open };
      if (h.analyte) await scrollTo(`analyte-${h.analyte}`);
    } else if (h.kind === "measurement") {
      examView = "measurements";
      go("exams");
      const m = h.metric;
      const chart = data?.measurements.find((c) => c.id === m || c.lines.some((l) => l.metric === m));
      if (chart) await scrollTo(`metric-${chart.id}`);
    } else if (h.kind === "problem" || h.kind === "action") {
      go("recommendations");
    }
  }

  // Short requests to the agent, loaded once per person.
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

  /** `analyte`: where Labs returns to; only for a report shown in the app. */
  async function open(path: string, analyte?: string) {
    error = "";
    const p = person;
    try {
      if (path.toLowerCase().endsWith(".md")) {
        const doc = await api.readDocument(path);
        if (p === person) {
          if (analyte) labs.returnTo = analyte;
          docs = [...docs, doc];
        }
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
    // Shown on every tab while an urgent action is open, except on Início,
    // where the next-step card shows it (simpler navigation spec §4.4).
    const urgent = data?.actions.filter((a) => a.priority === "urgent").length ?? 0;
    if (urgent && !atHome) {
      list.push({
        id: "urgent", level: "urgent",
        text: urgent === 1 ? t("alerts.urgent.one") : t("alerts.urgent.many", { count: urgent }),
        action: { label: t("alerts.see"), run: () => go("recommendations") }, dismissible: false,
      });
    }
    const overdue = data?.actions.filter((a) => a.overdue).length ?? 0;
    // On Início it repeats what the card or the list already shows.
    const seen = atHome && !!data && !!step
      && (("action" in step && step.action.overdue) || homeActions(data, step).some((a) => a.overdue));
    if (overdue && !seen) {
      list.push({
        id: "overdue", level: "warn",
        text: overdue === 1 ? t("alerts.overdue.one") : t("alerts.overdue.many", { count: overdue }),
        action: { label: t("alerts.see"), run: () => go("recommendations") }, dismissible: true,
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
    { key: "exams", label: t("tab.exams"), icon: NAV_ICON.exams, group: "health" },
    { key: "questions", label: t("tab.questions"), icon: NAV_ICON.questions, group: "health" },
    { key: "recommendations", label: t("tab.recommendations"), icon: NAV_ICON.recommendations, group: "health" },
    { key: "inbox", label: t("tab.inbox"), icon: NAV_ICON.inbox, group: "record", badge: info.inbox_count },
    { key: "start", label: t("tab.start"), icon: NAV_ICON.start, group: "record" },
    { key: "settings", label: t("tab.settings"), icon: NAV_ICON.settings, group: "footer" },
  ]);
  const DESC: Record<string, () => string> = {
    overview: () => t("page.overview.desc"),
    recommendations: () => t("page.recommendations.desc"),
    questions: () => t("page.questions.desc"),
    exams: () => t("page.exams.desc"),
    inbox: () => t("page.inbox.desc"),
    start: () => t("page.start.desc"),
    settings: () => t("page.settings.desc"),
  };
  /** The tab view itself is shown (not a document, search, form or sub-view). */
  const covered = $derived(adding || showSearch || docs.length > 0);
  const comparing = $derived.by(() => {
    const d: PersonData | null = data;
    return tab === "exams" && examView === "imaging" && !!compare && !!d?.imaging.some((i) => i.path === compare?.[0]);
  });
  const header = $derived(
    covered || comparing || (tab === "overview" && sub) ? null : nav.find((n) => n.key === tab) ?? null,
  );

  const step = $derived.by(() => {
    const d: PersonData | null = data;
    return d && nextStep(d, info, onboardingOf(d.id));
  });
  /** Início itself is on screen. */
  const atHome = $derived(tab === "overview" && !sub && !covered && !loadError && !!data);

  function go(key: string) {
    recView = "all";
    labs.returnTo = null;
    tab = key;
    searchOpen = false;
    docs = [];
    compare = null;
    adding = false;
    sub = null;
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

<main class="page" class:wide={tab === "exams"}>
  {#if header}
    <PageHeader icon={header.icon} title={header.label} description={DESC[header.key]()}>
      {#snippet actions()}
        {#if header?.key === "overview" && data && !loadError}
          <button onclick={() => (sub = "summary")}>{t("summary.open")}</button>
        {:else if header?.key === "exams"}
          <button class="primary" onclick={() => go("inbox")}>{t("exams.add")}</button>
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
            progress={data.onboarding} choices={onboardingOf(person)} {prompts}
            onstate={setOnboarding} ontab={go} readOnly={info.demo}
          />
        {/key}
      {/if}
      <FirstSteps
        {prompts} error={promptsError}
        outdated={!!info.upgrade?.needed && (info.upgrade.from !== info.upgrade.to || info.upgrade.schema_outdated)}
        onupgrade={() => go("upgrade")}
      />
    {:else}<p>{t("shell.no_people.a")} <code>people/</code>{t("shell.no_people.b")}</p>{/if}
  {:else if tab === "inbox"}
    <PromptNote language={info.config?.record.language} />
    <Inbox readOnly={info.read_only} files={info.inbox_files} {results} oncopy={copy} prompt={prompt("import_inbox")} />
  {:else if tab === "settings"}
    <Settings {info} {version} onchanged={refresh} />
  {:else if loadError}
    <div class="error">{t("shell.load_error", { error: loadError })}</div>
  {:else if !data}
    <p class="muted">{t("common.loading")}</p>
  {:else if tab === "overview" && sub === "summary"}
    <ConsultSummary
      {data} name={info.people.find((p) => p.id === data?.id)?.name ?? data.id}
      prompt={prompt("health_summary")} onopen={open} onback={() => (sub = null)}
    />
  {:else if tab === "overview" && sub === "history"}
    <button onclick={() => (sub = null)}>{t("common.back")}</button>
    <h1 class="history">{t("overview.history")}</h1>
    <Timeline items={data.timeline} onopen={open} />
  {:else if tab === "overview" && step}
    <PromptNote language={info.config?.record.language} />
    <Overview {data} {step} {prompt} onopen={open} ontab={go} onhistory={() => (sub = "history")} />
  {:else if tab === "recommendations"}
    <PromptNote language={info.config?.record.language} />
    <Recommendations {data} bind:view={recView} request={prompt("recommendations")} onopen={open} />
  {:else if tab === "questions"}
    <PromptNote language={info.config?.record.language} />
    <Questions questions={data.questions} prompt={prompt("question")} onopen={open} />
  {:else if comparing && compare}
    <CompareView newer={compare[0]} older={compare[1]} onopen={open} onback={() => (compare = null)} />
  {:else if tab === "exams"}
    <PromptNote language={info.config?.record.language} />
    <Exams
      {data} bind:view={examView} bind:labs request={prompt("analysis")} onopen={open}
      oncompare={(newer, older) => (compare = [newer, older])} onstart={() => go("start")}
    />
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
  .history { margin: 1rem 0; font-size: 1.4rem; }
  .dropzone { position: fixed; inset: 0; background: color-mix(in srgb, var(--brand-600) 15%, transparent); border: 4px dashed var(--accent); display: grid; place-items: center; font-size: 1.4rem; color: var(--accent); pointer-events: none; }
</style>
