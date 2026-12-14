<script lang="ts">
  // Record top bar (visual redesign spec §4.3): search, record name and the
  // record-wide actions. The search state and handlers stay in the Shell.
  import { ACTION_ICON } from "$lib/icons";
  import { t } from "$lib/i18n";

  let {
    query = $bindable(),
    root,
    onsearch,
    onkeydown,
    onfolder,
    onswitch,
  }: {
    query: string;
    /** Absolute path of the open record. */
    root: string;
    /** The box was focused or typed in. */
    onsearch: () => void;
    onkeydown: (e: KeyboardEvent) => void;
    onfolder: () => void;
    onswitch: () => void;
  } = $props();

  const name = $derived(root.split(/[\\/]/).filter(Boolean).at(-1) ?? root);
  const SearchIcon = ACTION_ICON.search;
  const FolderIcon = ACTION_ICON.openFolder;
  const SwitchIcon = ACTION_ICON.switchRecord;
</script>

<div class="topbar">
  <label class="search">
    <SearchIcon size={16} aria-hidden="true" />
    <input
      type="search" placeholder={t("search.placeholder")} aria-label={t("search.placeholder")}
      bind:value={query} oninput={onsearch} onfocus={onsearch} {onkeydown}
    />
  </label>
  <span class="record" title={t("topbar.record", { path: root })}>{name}</span>
  <button class="icon-btn ghost" title={t("common.open_folder")} aria-label={t("common.open_folder")} onclick={onfolder}>
    <FolderIcon size={18} aria-hidden="true" />
  </button>
  <button class="icon-btn ghost" title={t("shell.switch")} aria-label={t("shell.switch")} onclick={onswitch}>
    <SwitchIcon size={18} aria-hidden="true" />
  </button>
</div>

<style>
  .topbar {
    position: sticky; top: 0; z-index: 10; display: flex; align-items: center; gap: 0.5rem;
    padding: 0.6rem 1.5rem; background: var(--surface); border-bottom: 1px solid var(--line);
  }
  .search { position: relative; flex: 1; max-width: 26rem; min-width: 8rem; display: flex; align-items: center; color: var(--muted); }
  .search :global(svg) { position: absolute; left: 0.7rem; pointer-events: none; }
  .search input { width: 100%; padding-left: 2.1rem; background: var(--surface-2); }
  .search input:focus { background: var(--surface); }
  .record {
    margin-left: auto; min-width: 0; max-width: 18rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    color: var(--muted); font-size: 0.9rem; font-weight: 500;
  }
</style>
