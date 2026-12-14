<script lang="ts" module>
  import type { Icon } from "$lib/icons";

  export interface NavItem {
    key: string;
    label: string;
    icon: Icon;
    group: "health" | "record" | "footer";
    badge?: number;
    dot?: boolean;
  }
</script>

<script lang="ts">
  // Record navigation (visual redesign spec §4.3). Presentation only: the
  // Shell owns the tab, the person and every side effect.
  import { ACTION_ICON } from "$lib/icons";
  import { t } from "$lib/i18n";
  import { initials } from "$lib/initials";
  import AppMark from "./AppMark.svelte";

  let {
    items,
    active,
    people,
    person,
    readOnly,
    ongo,
    onperson,
    onadd,
  }: {
    items: NavItem[];
    /** Highlighted key; empty while a document, search or form covers the tab. */
    active: string;
    people: { id: string; name: string }[];
    person: string;
    readOnly: boolean;
    ongo: (key: string) => void;
    onperson: (id: string) => void;
    onadd: () => void;
  } = $props();

  let menuOpen = $state(false);
  let personBlock: HTMLElement | undefined = $state();
  const current = $derived(people.find((p) => p.id === person));
  const AddIcon = ACTION_ICON.addPerson;

  function choose(id: string) {
    menuOpen = false;
    onperson(id);
  }

  function add() {
    menuOpen = false;
    onadd();
  }

  function outside(e: MouseEvent) {
    if (menuOpen && personBlock && !personBlock.contains(e.target as Node)) menuOpen = false;
  }
</script>

<svelte:window onclick={outside} onkeydown={(e) => e.key === "Escape" && (menuOpen = false)} />

{#snippet entry(item: NavItem)}
  <li>
    <button
      class="nav-item" class:active={active === item.key} aria-current={active === item.key ? "page" : undefined}
      title={item.label} onclick={() => ongo(item.key)}
    >
      <item.icon size={18} aria-hidden="true" />
      <span class="label">{item.label}</span>
      {#if item.badge}<span class="count">{item.badge}</span>{/if}
      {#if item.dot}<span class="dot" aria-hidden="true"></span><span class="sr">{t("nav.pending")}</span>{/if}
    </button>
  </li>
{/snippet}

<aside class="sidebar">
  <div class="brand">
    <AppMark />
    <span class="label">{t("app.name")}</span>
  </div>

  {#if current}
    <div class="person" bind:this={personBlock}>
      {#if people.length > 1}
        <button
          class="who" aria-haspopup="menu" aria-expanded={menuOpen} title={t("person.menu")}
          onclick={() => (menuOpen = !menuOpen)}
        >
          <span class="avatar">{initials(current.name)}</span>
          <span class="label name">{current.name}</span>
          <span class="label caret" aria-hidden="true">▾</span>
        </button>
        {#if menuOpen}
          <div class="menu" role="menu" aria-label={t("person.menu")}>
            {#each people as p (p.id)}
              <button role="menuitemradio" aria-checked={p.id === person} class:selected={p.id === person} onclick={() => choose(p.id)}>
                <span class="avatar small">{initials(p.name)}</span>{p.name}
              </button>
            {/each}
            {#if !readOnly}
              <button role="menuitem" class="add" onclick={add}><AddIcon size={16} aria-hidden="true" />{t("person.add_title")}</button>
            {/if}
          </div>
        {/if}
      {:else}
        <div class="who static" title={current.name}>
          <span class="avatar">{initials(current.name)}</span>
          <span class="label name">{current.name}</span>
        </div>
        {#if !readOnly}
          <button class="ghost add-one" title={t("person.add_title")} aria-label={t("person.add_title")} onclick={onadd}>
            <AddIcon size={16} aria-hidden="true" /><span class="label">{t("person.add")}</span>
          </button>
        {/if}
      {/if}
    </div>
  {:else if !readOnly}
    <div class="person">
      <button class="ghost add-one" title={t("person.add_title")} aria-label={t("person.add_title")} onclick={onadd}>
        <AddIcon size={16} aria-hidden="true" /><span class="label">{t("person.add")}</span>
      </button>
    </div>
  {/if}

  <nav aria-label={t("nav.label")}>
    <p class="eyebrow label">{t("nav.group.health")}</p>
    <ul>{#each items.filter((i) => i.group === "health") as item (item.key)}{@render entry(item)}{/each}</ul>
    <p class="eyebrow label">{t("nav.group.record")}</p>
    <ul>{#each items.filter((i) => i.group === "record") as item (item.key)}{@render entry(item)}{/each}</ul>
    <ul class="footer">{#each items.filter((i) => i.group === "footer") as item (item.key)}{@render entry(item)}{/each}</ul>
  </nav>
</aside>

<style>
  .sidebar {
    position: sticky; top: 0; height: 100vh; overflow-y: auto; box-sizing: border-box;
    display: flex; flex-direction: column; gap: 0.75rem; padding: 0.9rem 0.7rem 3rem;
    background: var(--surface-2); border-right: 1px solid var(--line);
  }
  .brand { display: flex; align-items: center; gap: 0.6rem; padding: 0.2rem 0.45rem; font-weight: 650; font-size: 1.05rem; color: var(--brand-700); }

  .person { position: relative; display: flex; flex-direction: column; gap: 0.35rem; padding-bottom: 0.75rem; border-bottom: 1px solid var(--line); }
  .who { display: flex; align-items: center; gap: 0.6rem; width: 100%; justify-content: flex-start; padding: 0.45rem; border-color: transparent; background: transparent; text-align: left; }
  .who.static { padding: 0.45rem; }
  .who .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .caret { color: var(--muted); }
  .avatar {
    flex: none; display: grid; place-items: center; width: 2rem; height: 2rem; border-radius: 50%;
    background: var(--brand-100); color: var(--brand-700); font-size: 0.8rem; font-weight: 650;
  }
  .avatar.small { width: 1.6rem; height: 1.6rem; font-size: 0.7rem; }
  .add-one { justify-content: flex-start; font-size: 0.85rem; padding: 0.3rem 0.5rem; color: var(--brand-600); }
  .menu {
    position: absolute; top: calc(100% - 0.5rem); left: 0; z-index: 20; min-width: 14rem;
    display: flex; flex-direction: column; padding: 0.3rem; gap: 0.1rem;
    background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); box-shadow: var(--shadow-md);
  }
  .menu button { justify-content: flex-start; border-color: transparent; background: transparent; padding: 0.4rem 0.5rem; gap: 0.55rem; text-align: left; }
  .menu button.selected { background: var(--brand-50); color: var(--brand-700); font-weight: 600; }
  .menu .add { color: var(--brand-600); border-top: 1px solid var(--line); border-radius: 0; margin-top: 0.2rem; padding-top: 0.55rem; }

  nav { display: flex; flex-direction: column; flex: 1; }
  nav .eyebrow { margin: 0.6rem 0.55rem 0.3rem; font-size: 0.7rem; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.1rem; }
  ul.footer { margin-top: auto; padding-top: 0.75rem; border-top: 1px solid var(--line); }
  .nav-item {
    width: 100%; justify-content: flex-start; gap: 0.65rem; padding: 0.5rem 0.6rem;
    border: none; background: transparent; color: var(--muted); font-weight: 500; position: relative;
  }
  .nav-item:hover:not(:disabled) { background: var(--brand-50); color: var(--text); }
  .nav-item.active { background: var(--brand-100); color: var(--brand-700); font-weight: 600; }
  .nav-item.active::before { content: ""; position: absolute; left: -0.7rem; top: 0.35rem; bottom: 0.35rem; width: 3px; border-radius: 0 3px 3px 0; background: var(--brand-600); }
  .nav-item .label { flex: 1; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .count { min-width: 1.35rem; padding: 0 0.4rem; border-radius: 999px; background: var(--brand-600); color: var(--on-brand); font-size: 0.72rem; font-weight: 650; line-height: 1.35rem; text-align: center; }
  .dot { width: 0.5rem; height: 0.5rem; border-radius: 50%; background: var(--warn); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }

  /* Spec §4.3: icons only below 900 px. */
  @media (max-width: 900px) {
    .sidebar { padding-inline: 0.5rem; align-items: center; }
    .label { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
    nav .eyebrow { display: none; }
    .brand { padding: 0.2rem 0; }
    .person { width: 100%; align-items: center; }
    .who, .who.static { width: auto; padding: 0.3rem; }
    .menu { position: fixed; top: 3.5rem; left: calc(var(--sidebar-w) + 0.25rem); }
    .add-one { padding: 0.3rem; }
    .nav-item { justify-content: center; padding: 0.55rem; }
    .nav-item.active::before { left: -0.5rem; }
    .count { position: absolute; top: 0.05rem; right: 0.05rem; min-width: 1.05rem; line-height: 1.05rem; padding: 0 0.25rem; font-size: 0.62rem; }
    .dot { position: absolute; top: 0.35rem; right: 0.35rem; }
    ul.footer { width: 100%; }
    nav { width: 100%; }
  }
</style>
