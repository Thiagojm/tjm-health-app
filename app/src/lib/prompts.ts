// Prompt catalog helpers (roadmap phase 1 spec §4.4).
import type { Prompt } from "$lib/api";

/** "new" when never copied, "updated" when its wording changed since. */
export function badge(p: Prompt): "new" | "updated" | null {
  if (p.seen == null) return "new";
  return p.seen === p.hash ? null : "updated";
}

/** `a` is after `b`; partial ISO dates (`YYYY-MM`) compare by their common prefix. */
export function isAfter(a: string, b: string): boolean {
  const n = Math.min(a.length, b.length);
  return a.slice(0, n) > b.slice(0, n);
}
