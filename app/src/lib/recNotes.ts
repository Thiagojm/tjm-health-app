// Pure logic of the Recommendations screen (readable recommendations spec
// §4.5): labelled notes, sections of an analysis, periods and subjects.
// Type imports only, so Node can test it.
import type { ActionView } from "$lib/api";

type Field = "subject" | "why" | "how" | "data" | "source";
export type RecNotes = { subject: string } & Partial<Record<Field, string>>;

/** Labels written by the agent, in both record languages (`placeholders()` in method.rs). */
const LABELS: Record<string, Field> = {
  Assunto: "subject", "Por quê": "why", Como: "how", Dados: "data", Fonte: "source",
  Subject: "subject", Why: "why", How: "how", Data: "data", Source: "source",
};
export const SUMMARY = ["Resumo", "Summary"];
const BY_SUBJECT = ["Por assunto", "By subject"];

const norm = (s: string) => s.normalize("NFC").trim().toLowerCase();

/** The fields of labelled notes; `null` for old, free or malformed text. */
export function parseNotes(notes: string): RecNotes | null {
  const out: Partial<Record<Field, string>> = {};
  for (const [i, part] of notes.split(" | ").entries()) {
    const colon = part.indexOf(":");
    const field = LABELS[part.slice(0, Math.max(colon, 0)).normalize("NFC").trim()];
    if (!field || field in out || (i === 0 && field !== "subject")) return null;
    out[field] = part.slice(colon + 1).trim();
  }
  return out.subject ? (out as RecNotes) : null;
}

/** The text under the first matching heading, up to the next one of the same or a higher level. */
export function section(markdown: string, headings: string[]): string | null {
  const wanted = headings.map(norm);
  const lines = markdown.split(/\r?\n/);
  const level = (l: string) => /^(#{1,6})\s/.exec(l)?.[1].length ?? 0;
  const start = lines.findIndex((l) => level(l) > 0 && wanted.includes(norm(l.replace(/^#+/, ""))));
  if (start < 0) return null;
  const top = level(lines[start]);
  const end = lines.findIndex((l, i) => i > start && level(l) > 0 && level(l) <= top);
  return lines.slice(start + 1, end < 0 ? undefined : end).join("\n").trim() || null;
}

/** The paragraph that opens a subject in the reading part of an analysis. */
export function situation(markdown: string, subject: string): string | null {
  const body = section(section(markdown, BY_SUBJECT) ?? "", [subject]);
  const first = body?.replace(/<!--[\s\S]*?-->/g, "").trim().split(/\n\s*\n/)[0];
  // No situation written: the subject starts at its list or at a label such as "**O que fazer**".
  return !first || /^([-*#]\s|#|\*\*[^*]+\*\*\s*$)/.test(first) ? null : first;
}

export type Bucket = "now" | "undated" | "later";

/** `later` is more than 3 months after `today`; a `YYYY-MM` counts from its first day. */
export function bucket(due: string, today: string): Bucket {
  if (!due) return "undated";
  const [y, m, d] = today.split("-").map(Number);
  // Day 0 of the following month is the last day of the target month.
  const last = new Date(Date.UTC(y, m + 3, 0)).getUTCDate();
  const limit = new Date(Date.UTC(y, m + 2, Math.min(d, last))).toISOString().slice(0, 10);
  return `${due}-01`.slice(0, 10) > limit ? "later" : "now";
}

export interface RecItem {
  action: ActionView;
  notes: RecNotes | null;
}
export interface SubjectGroup {
  /** `null`: actions without labelled notes ("Outros assuntos"). */
  subject: string | null;
  items: RecItem[];
  /** First group of this subject on the screen; it carries the situation. */
  first: boolean;
}
export interface RecSection {
  bucket: Bucket;
  count: number;
  groups: SubjectGroup[];
}

/** Non-empty sections in screen order; subjects follow their first action, unlabelled ones last. */
export function groupActions(actions: ActionView[], today: string): RecSection[] {
  const seen = new Set<string>();
  return (["now", "undated", "later"] as Bucket[])
    .map((b) => {
      const groups = new Map<string, SubjectGroup>();
      const others: RecItem[] = [];
      const items = actions.filter((a) => bucket(a.due, today) === b);
      for (const action of items) {
        const notes = parseNotes(action.notes);
        if (!notes) {
          others.push({ action, notes });
          continue;
        }
        const key = norm(notes.subject);
        if (!groups.has(key)) groups.set(key, { subject: notes.subject, items: [], first: !seen.has(key) });
        seen.add(key);
        groups.get(key)!.items.push({ action, notes });
      }
      const all = [...groups.values()];
      if (others.length) all.push({ subject: null, items: others, first: false });
      return { bucket: b, count: items.length, groups: all };
    })
    .filter((s) => s.count > 0);
}
