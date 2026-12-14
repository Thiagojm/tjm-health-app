<script lang="ts">
  // Overview summary tile (visual redesign spec §4.4, R8).
  import type { Icon } from "$lib/icons";

  let { icon: IconC, value, label, status = "", tone = "muted", onclick }: {
    icon: Icon;
    value: string;
    label: string;
    /** Optional line under the label. */
    status?: string;
    tone?: "muted" | "danger" | "warn";
    onclick: () => void;
  } = $props();
</script>

<button class="tile" {onclick}>
  <span class="ico" aria-hidden="true"><IconC size={20} /></span>
  <span class="value num">{value}</span>
  <span class="label">{label}</span>
  {#if status}<span class="status {tone}">{status}</span>{/if}
</button>

<style>
  .tile {
    flex-direction: column; align-items: flex-start; justify-content: flex-start; gap: 0.15rem; text-align: left;
    padding: 0.9rem 1rem; border-color: var(--line); border-radius: var(--radius-md); box-shadow: var(--shadow-sm); font-weight: 400; min-width: 0;
  }
  .tile:hover:not(:disabled) { box-shadow: var(--shadow-md); }
  .ico { display: grid; place-items: center; width: 2.1rem; height: 2.1rem; border-radius: var(--radius-sm); background: var(--brand-50); color: var(--brand-600); margin-bottom: 0.35rem; }
  .value { font-size: 1.55rem; font-weight: 650; line-height: 1.15; color: var(--text); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .label { color: var(--muted); font-size: 0.88rem; }
  .status { font-size: 0.8rem; font-weight: 600; }
  .status.muted { color: var(--muted); font-weight: 500; }
  .status.danger { color: var(--danger); }
  .status.warn { color: var(--warn); }
</style>
