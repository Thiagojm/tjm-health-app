// UI text catalog (roadmap Phase 1A, English in Phase 4B). Every user-facing
// string goes through `t()` or `label()`; both read the reactive locale.
import { en } from "./en";
import { locale, type Locale } from "./locale.svelte";
import { ptBR, type Key } from "./pt-BR";

export type { Key, Locale };
export { locale };

const dicts: Record<Locale, Record<string, string>> = { "pt-BR": ptBR, en };

/** Chooses the UI language; the caller saves it (`api.setUiLanguage`). */
export function setLocale(l: Locale) {
  locale.current = l;
  if (typeof document !== "undefined") document.documentElement.lang = l;
}

/** Saved choice, else the OS language: Portuguese → pt-BR, anything else → en. */
export function initialLocale(saved: string | null | undefined): Locale {
  if (saved === "pt-BR" || saved === "en") return saved;
  const os = typeof navigator === "undefined" ? "pt-BR" : navigator.language;
  return os.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

/** Whether the catalog has `key` (used for backend codes). */
export function has(key: string): boolean {
  return key in dicts[locale.current];
}

/** The text for `key`, with each `{name}` replaced by `params.name`. */
export function t(key: Key, params?: Record<string, string | number>): string {
  return fill(dicts[locale.current][key], params);
}

/** `t()` for a key built at run time (backend codes); `fallback` when unknown. */
export function tCode(key: string, params: Record<string, string | number> | undefined, fallback: string): string {
  const s = dicts[locale.current][key];
  return s === undefined ? fallback : fill(s, params);
}

function fill(s: string, params?: Record<string, string | number>): string {
  if (!params) return s;
  return s.replace(/\{(\w+)\}/g, (m, name: string) => (name in params ? String(params[name]) : m));
}

/** An analyte or metric name in the UI language: the English label when the
 * UI is in English and the id is a shipped one, else the record's label. */
export function named(label: string, labelEn: string | null): string {
  return locale.current === "en" && labelEn ? labelEn : label;
}

/** Display label for a stored value (`group.value`), or the raw value when there is none. */
export function label(group: string, value: string): string {
  return dicts[locale.current][`${group}.${value}`] ?? value;
}

/** pt-BR: `YYYY-MM-DD` → `DD/MM/YYYY`, partial dates keep their parts (`YYYY-MM` → `MM/YYYY`).
 *  en: the ISO text unchanged (spec R11). */
export function fmtDate(iso: string): string {
  return locale.current === "en" ? iso : iso.split("-").reverse().join("/");
}

/** Local calendar date of a JS date as `YYYY-MM-DD`. */
export function localISO(d: Date = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

const numberFormats: Record<Locale, Intl.NumberFormat> = {
  "pt-BR": new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 4 }),
  en: new Intl.NumberFormat("en", { maximumFractionDigits: 4 }),
};

export function fmtNumber(n: number): string {
  return numberFormats[locale.current].format(n);
}

const decimalSeps = Object.fromEntries(
  Object.entries(numberFormats).map(([l, f]) => [l, f.formatToParts(1.5).find((p) => p.type === "decimal")?.value ?? "."]),
) as Record<Locale, string>;
/** Record text keeps point decimals ("11.2", "<0.5", "12.5–16"); shows them in the locale's format. */
export function fmtDecimals(s: string): string {
  const sep = decimalSeps[locale.current];
  return sep === "." ? s : s.replace(/(\d)\.(\d)/g, `$1${sep}$2`);
}
