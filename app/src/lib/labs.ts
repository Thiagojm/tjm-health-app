// Rules of the compact labs list (labs list spec §4.2–4.4). Type imports
// only: `unit/labs.test.mjs` runs this file directly in Node.
import type { AnalyteSeries, LabRow, Panel, Point } from "./api";

/** What the Shell keeps of the list while the person is selected. */
export interface LabsState {
  text: string;
  abnormalOnly: boolean;
  /** Ids of the expanded analytes. */
  open: string[];
  /** Analyte whose report is open: the list scrolls back to it on return. */
  returnTo: string | null;
}
export const emptyLabsState = (): LabsState => ({ text: "", abnormalOnly: false, open: [], returnTo: null });

/** Newest date's last flagged row, else its last row, so a repeated test
 *  cannot hide an abnormal result (rows are oldest first). */
export function headline(rows: LabRow[]): LabRow | undefined {
  const last = rows.at(-1);
  return rows.findLast((r) => r.date === last?.date && r.flag) ?? last;
}

/** Last row older than the newest date. */
export function previous(rows: LabRow[]): LabRow | undefined {
  const date = rows.at(-1)?.date;
  return rows.findLast((r) => r.date !== date);
}

/** The flag is the record's; the app never derives one. */
export const isAbnormal = (a: AnalyteSeries): boolean => !!headline(a.rows)?.flag;

const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

/** Panels with the analytes that match both filters; empty panels are dropped. */
export function filterPanels(panels: Panel[], text: string, abnormalOnly: boolean): Panel[] {
  const q = fold(text.trim());
  const matches = (a: AnalyteSeries) =>
    [...new Set([a.label, a.label_en ?? "", a.id, ...a.synonyms, ...a.rows.map((r) => r.label)])].some((n) => fold(n).includes(q));
  return panels
    .map((p) => ({ ...p, analytes: p.analytes.filter((a) => (!abnormalOnly || isAbnormal(a)) && (!q || matches(a))) }))
    .filter((p) => p.analytes.length);
}

/** SVG `points` of the last 12 values by real date; empty without two dates. */
export function sparkline(points: Point[], width: number, height: number): string {
  const pts = points.slice(-12).map((p) => ({ t: Date.parse(p.date), v: p.value }));
  if (!pts.length) return "";
  const t0 = pts[0].t;
  const span = pts[pts.length - 1].t - t0;
  if (!(span > 0)) return "";
  const values = pts.map((p) => p.v);
  const min = Math.min(...values);
  const range = Math.max(...values) - min;
  const at = (n: number) => Number(n.toFixed(1));
  return pts
    .map((p) => `${at(((p.t - t0) / span) * width)},${at(range ? height * (1 - (p.v - min) / range) : height / 2)}`)
    .join(" ");
}
