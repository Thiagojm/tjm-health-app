// UI text catalog (roadmap Phase 1A). Every user-facing string goes through
// `t()` or `label()`; only pt-BR exists, so the locale is a constant for now.
import { ptBR, type Key } from "./pt-BR";

export type { Key };

export const LOCALE = "pt-BR";

const dict: Record<string, string> = ptBR;

/** The text for `key`, with each `{name}` replaced by `params.name`. */
export function t(key: Key, params?: Record<string, string | number>): string {
  const s = dict[key];
  if (!params) return s;
  return s.replace(/\{(\w+)\}/g, (m, name: string) => (name in params ? String(params[name]) : m));
}

/** Display label for a stored value (`group.value`), or the raw value when there is none. */
export function label(group: string, value: string): string {
  return dict[`${group}.${value}`] ?? value;
}

/** `YYYY-MM-DD` → `DD/MM/YYYY`; partial dates keep their parts (`YYYY-MM` → `MM/YYYY`). */
export function fmtDate(iso: string): string {
  return iso.split("-").reverse().join("/");
}

/** Local calendar date of a JS date as `YYYY-MM-DD`. */
export function localISO(d: Date = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

const numberFormat = new Intl.NumberFormat(LOCALE, { maximumFractionDigits: 4 });

export function fmtNumber(n: number): string {
  return numberFormat.format(n);
}

const decimalSep = numberFormat.formatToParts(1.5).find((p) => p.type === "decimal")?.value ?? ".";
/** Record text keeps point decimals ("11.2", "<0.5", "12.5–16"); shows them in the locale's format. */
export function fmtDecimals(s: string): string {
  return decimalSep === "." ? s : s.replace(/(\d)\.(\d)/g, `$1${decimalSep}$2`);
}
