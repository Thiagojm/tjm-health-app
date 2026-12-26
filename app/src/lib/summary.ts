// Visit summary (roadmap phase 3 spec §4.5): data shaping and the Markdown
// text for "Copiar como texto", kept apart from the component.
import type { ActionView, Document, PersonData, ProblemView } from "$lib/api";
import { fmtDate, label, named, t } from "$lib/i18n";
import { yearBefore } from "$lib/recommendations";

export interface AbnormalLab {
  label: string;
  value: string;
  unit: string;
  reference: string;
  flag: string;
  date: string;
}

export interface LatestMeasure {
  metric: string;
  value: string;
  unit: string;
  date: string;
}

export interface Summary {
  name: string;
  today: string;
  /** Cleaned Markdown of `04-medications.md` / `05-allergies-vaccines.md`; null when missing or empty. */
  medications: string | null;
  allergies: string | null;
  problems: ProblemView[];
  labs: AbnormalLab[];
  measures: LatestMeasure[];
  actions: ActionView[];
  /** Newest recommendation analysis date per kind, when present. */
  recommendations: { kind: "prevention" | "specific"; date: string }[];
}

/** Drops the document's own H1 and demotes the other headings by two levels. */
export function cleanBody(doc: Document | null): string | null {
  if (!doc) return null;
  const body = doc.body
    .replace(/^# .*\n?/m, "")
    .replace(/^(#{1,4}) /gm, "##$1 ")
    .trim();
  return body || null;
}

export function buildSummary(
  data: PersonData,
  name: string,
  today: string,
  medications: Document | null,
  allergies: Document | null,
): Summary {
  const cutoff = yearBefore(today);
  const labs: AbnormalLab[] = [];
  for (const panel of data.labs) {
    for (const a of panel.analytes) {
      // Rows are in date order: the last flagged row in the window is the latest.
      const r = a.rows.filter((r) => r.flag && r.date >= cutoff).at(-1);
      if (r) labs.push({ label: r.label || named(a.label, a.label_en), value: r.value, unit: r.unit, reference: r.reference, flag: r.flag, date: r.date });
    }
  }
  const measures: LatestMeasure[] = [];
  for (const chart of data.measurements) {
    const latest = new Map<string, LatestMeasure>();
    for (const r of chart.rows) {
      const cur = latest.get(r.metric);
      if (!cur || r.date >= cur.date) latest.set(r.metric, { metric: named(r.metric, r.metric_en), value: r.value, unit: r.unit, date: r.date });
    }
    measures.push(...latest.values());
  }
  const recommendations = (["prevention", "specific"] as const).flatMap((kind) => {
    const a = data.analyses.find((x) => x.analysis_kind === kind);
    return a ? [{ kind, date: a.date }] : [];
  });
  return {
    name,
    today,
    medications: cleanBody(medications),
    allergies: cleanBody(allergies),
    problems: data.problems.filter((p) => p.status === "active" || p.status === "monitoring"),
    labs,
    measures,
    actions: data.actions,
    recommendations,
  };
}

export const problemLine = (p: ProblemView) =>
  [
    p.kind === "finding" ? t("recommendations.finding") : t("recommendations.problem"),
    label("status", p.status),
    p.since ? t("recommendations.since", { date: fmtDate(p.since) }) : "",
  ].filter(Boolean).join(", ");

export const labLine = (l: AbnormalLab) =>
  [`${l.value} ${l.unit}`.trim(), l.reference ? t("summary.reference", { reference: l.reference }) : "", label("flag", l.flag)]
    .filter(Boolean).join(" · ");

export const actionLine = (a: ActionView) =>
  [
    label("priority", a.priority),
    label("category", a.category),
    a.due ? t("overview.due", { date: fmtDate(a.due) }) + (a.overdue ? t("overview.late") : "") : "",
  ].filter(Boolean).join(" · ");

export const recommendationsLine = (s: Summary) =>
  t("summary.recommendations", {
    list: s.recommendations.map((r) => t(`summary.rec_${r.kind}`, { date: fmtDate(r.date) })).join("; "),
  });

/** The summary as Markdown, for "Copiar como texto". */
export function summaryMarkdown(s: Summary): string {
  const out: string[] = [`# ${t("summary.title")} — ${s.name}`, "", t("summary.generated", { date: fmtDate(s.today) })];
  const section = (title: string, lines: string[]) => out.push("", `## ${title}`, "", ...(lines.length ? lines : ["—"]));
  section(t("summary.medications"), s.medications ? [s.medications] : []);
  section(t("summary.allergies"), s.allergies ? [s.allergies] : []);
  section(t("summary.problems"), s.problems.map((p) => `- ${p.title} (${problemLine(p)})`));
  section(t("summary.labs"), s.labs.map((l) => `- ${l.label}: ${labLine(l)} — ${fmtDate(l.date)}`));
  section(t("summary.measures"), s.measures.map((m) => `- ${m.metric}: ${`${m.value} ${m.unit}`.trim()} — ${fmtDate(m.date)}`));
  section(t("summary.actions"), s.actions.map((a) => `- ${a.action} (${actionLine(a)})`));
  if (s.recommendations.length) out.push("", recommendationsLine(s));
  out.push("", "---", "", t("summary.disclaimer"));
  return out.join("\n") + "\n";
}

/** `value` when it is a `YYYY-MM-DD` date, otherwise `null`. */
export function isoDate(value: string | null | undefined): string | null {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value) ? value : null;
}

/** Newest date among the person's timeline items and measurement rows, or
 * `""`; the saved summary is out of date when it is newer (spec R9). */
export function newestRecordDate(data: PersonData): string {
  const dates = [...data.timeline.map((i) => i.date), ...data.measurements.flatMap((m) => m.rows.map((r) => r.date))];
  return dates.reduce((max, d) => (isoDate(d) && d > max ? d : max), "");
}
