<script lang="ts">
  // The app icon (src-tauri/icons/app-icon.svg), same colors in both themes.
  let { size = 30 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 160 160" width={size} height={size} aria-hidden="true">
  <rect width="160" height="160" rx="36" fill="var(--mark-bg)" />
  <path d="M34 46 H64 L74 58 H126 Q132 58 132 64 V124 Q132 130 126 130 H34 Q28 130 28 124 V52 Q28 46 34 46 Z" fill="var(--mark-fg)" />
  <polyline points="36,96 60,96 68,80 78,114 88,74 96,96 124,96" fill="none" stroke="var(--mark-bg)" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" />
</svg>

<style>
  svg { flex: none; display: block; }
</style>
