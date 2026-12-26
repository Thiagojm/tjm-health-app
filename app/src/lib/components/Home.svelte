<script lang="ts">
  // Home screen (visual redesign spec §4.5, R9, R17, R18).
  import type { AppStateView, Recent } from "$lib/api";
  import { t } from "$lib/i18n";
  import { ACTION_ICON } from "$lib/icons";
  import { initials } from "$lib/initials";
  import AppMark from "./AppMark.svelte";
  import LanguageSelect from "./LanguageSelect.svelte";

  let {
    state,
    restoring,
    oncreate,
    onpick,
    onopen,
    onrestore,
    ondemo,
    onforget,
  }: {
    state: AppStateView;
    /** A restore is running: the other choices wait for it. */
    restoring: boolean;
    onrestore: () => void;
    oncreate: () => void;
    ondemo: () => void;
    onpick: () => void;
    onopen: (path: string) => void;
    /** Removes the entry from the recent list; the folder stays. */
    onforget: (path: string) => void;
  } = $props();

  const CreateIcon = ACTION_ICON.create;
  const OpenIcon = ACTION_ICON.open;
  const RestoreIcon = ACTION_ICON.restore;
  const DemoIcon = ACTION_ICON.demo;
  const FolderIcon = ACTION_ICON.openFolder;
  const RemoveIcon = ACTION_ICON.remove;

  const folder = (path: string) => path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
  /** Spec R17: people names, at most three and "+n"; the folder name otherwise. */
  function title(r: Recent) {
    if (!r.people.length) return folder(r.path);
    const shown = r.people.slice(0, 3).join(", ");
    return r.people.length > 3 ? `${shown} ${t("home.more", { count: r.people.length - 3 })}` : shown;
  }
</script>

<section class="card hero">
  <div class="brand">
    <AppMark size={52} />
    <div>
      <h1>{t("app.name")}</h1>
      <p class="muted">{t("home.tagline")}</p>
    </div>
  </div>
  <div class="lang"><LanguageSelect /></div>
</section>

<div class="choices" inert={restoring}>
  <button class="choice main" onclick={oncreate}>
    <span class="ico"><CreateIcon size={22} aria-hidden="true" /></span>
    <strong>{t("home.create")}</strong>
    <span class="desc">{t("home.create_text")}</span>
  </button>
  <button class="choice" onclick={onpick}>
    <span class="ico"><OpenIcon size={22} aria-hidden="true" /></span>
    <strong>{t("home.open")}</strong>
    <span class="desc">{t("home.open_text")}</span>
  </button>
  <button class="choice" onclick={onrestore}>
    <span class="ico"><RestoreIcon size={22} aria-hidden="true" /></span>
    <strong>{t("home.restore")}</strong>
    <span class="desc">{t("home.restore_text")}</span>
  </button>
  <button class="choice" onclick={ondemo}>
    <span class="ico"><DemoIcon size={22} aria-hidden="true" /></span>
    <strong>{t("home.demo")}</strong>
    <span class="desc">{t("home.demo_text")}</span>
  </button>
</div>

{#if restoring}<p role="status">{t("home.restore_busy")}</p>{/if}

{#if state.recent.length}
  <h2 class="eyebrow">{t("home.recent")}</h2>
  <ul class="recent" inert={restoring}>
    {#each state.recent as r (r.path)}
      <li class="card" class:missing={!r.exists}>
        <button class="open" disabled={!r.exists} onclick={() => onopen(r.path)} title={r.people.join(", ") || r.path}>
          {#if r.people.length}
            <span class="avatar">{initials(r.people[0])}</span>
          {:else}
            <span class="avatar folder"><FolderIcon size={18} aria-hidden="true" /></span>
          {/if}
          <span class="who">
            <strong>{title(r)}</strong>
            <span class="path">{r.path}</span>
          </span>
          {#if !r.exists}<span class="badge">{t("home.not_found")}</span>{/if}
        </button>
        <button class="icon-btn ghost remove" title={t("home.remove")} aria-label={t("home.remove")} onclick={() => onforget(r.path)}>
          <RemoveIcon size={18} aria-hidden="true" />
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .hero { display: flex; justify-content: space-between; align-items: flex-start; gap: 1rem; flex-wrap: wrap; background: linear-gradient(135deg, var(--brand-50), var(--surface) 60%); }
  .brand { display: flex; gap: 1rem; align-items: center; flex: 1; min-width: 16rem; }
  .brand h1 { margin: 0; font-size: 1.6rem; color: var(--brand-700); }
  .brand p { margin: 0.2rem 0 0; }
  .lang :global(label) { font-size: 0.9rem; }

  .choices { display: grid; grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr)); gap: 0.85rem; margin: 1.1rem 0 1.6rem; }
  .choice {
    flex-direction: column; align-items: flex-start; justify-content: flex-start; gap: 0.35rem; text-align: left;
    padding: 1rem 1.1rem; border-radius: var(--radius-md); border-color: var(--line); box-shadow: var(--shadow-sm); font-weight: 400;
  }
  .choice:hover:not(:disabled) { box-shadow: var(--shadow-md); }
  .choice strong { font-weight: 620; }
  .choice .desc { color: var(--muted); font-size: 0.85rem; }
  .ico { display: grid; place-items: center; width: 2.4rem; height: 2.4rem; border-radius: var(--radius-sm); background: var(--brand-50); color: var(--brand-600); margin-bottom: 0.2rem; }
  .choice.main { background: var(--brand-600); border-color: var(--brand-600); color: var(--on-brand); }
  .choice.main:hover:not(:disabled) { background: var(--brand-700); border-color: var(--brand-700); }
  .choice.main .desc { color: color-mix(in srgb, var(--on-brand) 82%, transparent); }
  .choice.main .ico { background: color-mix(in srgb, var(--on-brand) 18%, transparent); color: var(--on-brand); }

  h2.eyebrow { margin: 0 0 0.6rem; font-size: 0.75rem; }
  .recent { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; }
  .recent li { display: flex; align-items: center; gap: 0.4rem; padding: 0.35rem 0.5rem 0.35rem 0.35rem; }
  .open { flex: 1; min-width: 0; justify-content: flex-start; gap: 0.8rem; border: none; background: transparent; padding: 0.4rem; text-align: left; font-weight: 400; }
  .open:hover:not(:disabled) { background: var(--brand-50); }
  .open:disabled { opacity: 1; }
  .who { display: flex; flex-direction: column; min-width: 0; flex: 1; }
  .who strong { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .path { color: var(--muted); font-size: 0.82rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .avatar { flex: none; display: grid; place-items: center; width: 2.3rem; height: 2.3rem; border-radius: 50%; background: var(--brand-100); color: var(--brand-700); font-size: 0.85rem; font-weight: 650; }
  .avatar.folder { background: var(--bg); color: var(--muted); }
  .missing .who strong, .missing .avatar { opacity: 0.6; }
  .remove { flex: none; color: var(--muted); }
  .remove:hover:not(:disabled) { color: var(--danger); background: var(--danger-soft); }
</style>
