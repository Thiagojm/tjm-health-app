// Partial-date helper shared by the staleness rules.

/** `a` is after `b`; partial ISO dates (`YYYY-MM`) compare by their common prefix. */
export function isAfter(a: string, b: string): boolean {
  const n = Math.min(a.length, b.length);
  return a.slice(0, n) > b.slice(0, n);
}
