// Recommendations tab logic (roadmap phase 3 spec §4.3, R8): grouping and
// staleness, kept apart from the component.
import type { ActionView, PersonData, TimelineItem } from "$lib/api";
import { isAfter } from "$lib/prompts";

export type RecKind = "prevention" | "specific";

export interface RecBlock {
  kind: RecKind;
  /** Newest analysis of this kind, if any. */
  latest: TimelineItem | null;
  stale: boolean;
  /** Open actions whose source is any analysis of this kind, newest analysis first. */
  items: ActionView[];
}

/** Open urgent actions, in the dashboard order. */
export function urgentActions(data: PersonData): ActionView[] {
  return data.actions.filter((a) => a.priority === "urgent");
}

/** `YYYY-MM-DD` twelve months before `today`. */
export function yearBefore(today: string): string {
  return `${Number(today.slice(0, 4)) - 1}${today.slice(4)}`;
}

/**
 * Stale when a lab (lab-results row or `exams/labs` item) or an imaging item
 * is newer than the analysis, or the analysis is older than 12 months.
 */
export function isStale(data: PersonData, date: string, today: string): boolean {
  if (isAfter(yearBefore(today), date)) return true;
  const labRows = data.labs.flatMap((p) => p.analytes.flatMap((a) => a.rows.map((r) => r.date)));
  const events = data.timeline.filter((i) => i.kind === "lab" || i.kind === "imaging").map((i) => i.date);
  const imaging = data.imaging.map((i) => i.date);
  return [...labRows, ...events, ...imaging].some((d) => isAfter(d, date));
}

export function recBlock(data: PersonData, kind: RecKind, today: string): RecBlock {
  // `analyses` is newest first.
  const analyses = data.analyses.filter((a) => a.analysis_kind === kind && a.path);
  const latest = analyses[0] ?? null;
  const rank = new Map(analyses.map((a, i) => [a.path, i]));
  const items = data.actions
    .filter((a) => a.priority !== "urgent" && a.source != null && rank.has(a.source))
    .map((a, i) => ({ a, i }))
    .sort((x, y) => rank.get(x.a.source)! - rank.get(y.a.source)! || x.i - y.i)
    .map((x) => x.a);
  return { kind, latest, stale: !!latest && isStale(data, latest.date, today), items };
}
