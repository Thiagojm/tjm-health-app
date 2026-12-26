import assert from "node:assert/strict";
import { test } from "node:test";
import { filterPanels, headline, isAbnormal, previous, sparkline } from "../src/lib/labs.ts";

const row = (date, value, flag = "", label = "") => ({ date, value, flag, label });
const analyte = (id, label, rows, extra = {}) => ({ id, label, label_en: null, synonyms: [], rows, points: [], ...extra });
const point = (date, value) => ({ date, value });

test("headline prefers the flagged row of the newest date, in either order", () => {
  const old = row("2025-01-01", "9", "H");
  const flagged = row("2026-01-01", "8", "H");
  const normal = row("2026-01-01", "5");
  assert.equal(headline([old, flagged, normal]), flagged);
  assert.equal(headline([old, normal, flagged]), flagged);
  assert.equal(previous([old, flagged, normal]), old);
});

test("headline without flags is the last row; one date has no previous", () => {
  const a = row("2026-01-01", "Não reagente");
  const b = row("2026-01-01", "Reagente");
  assert.equal(headline([a, b]), b);
  assert.equal(previous([a, b]), undefined);
  assert.equal(headline([]), undefined);
});

test("only the newest result makes an analyte abnormal", () => {
  assert.equal(isAbnormal(analyte("x", "X", [row("2025-01-01", "9", "H"), row("2026-01-01", "5")])), false);
  assert.equal(isAbnormal(analyte("x", "X", [row("2026-01-01", "9", "A")])), true);
});

const panels = [
  { panel: "cbc", analytes: [analyte("hemoglobin", "Hemoglobina", [row("2026-01-01", "14")], { synonyms: ["Hb", "Hgb"], label_en: "Hemoglobin" })] },
  {
    panel: "other",
    analytes: [
      analyte("uric_acid", "Ácido úrico", [row("2026-01-01", "8", "H")]),
      analyte("tsh", "TSH", [row("2026-01-01", "2", "", "Tireotrofina ultrassensível")]),
    ],
  },
];
const ids = (text, abnormalOnly = false) => filterPanels(panels, text, abnormalOnly).flatMap((p) => p.analytes.map((a) => a.id));

test("text matches every name, ignoring case, accents and outer spaces", () => {
  for (const q of ["Hb", "hemoglobina", "HEMOGLOBINA", " hemoglobin "]) assert.deepEqual(ids(q), ["hemoglobin"], q);
  assert.deepEqual(ids("acido"), ["uric_acid"]);
  assert.deepEqual(ids("uric_"), ["uric_acid"]);
  assert.deepEqual(ids("tireotrofina"), ["tsh"]);
});

test("filters combine and empty panels are dropped", () => {
  assert.equal(filterPanels(panels, "", false).length, 2);
  assert.deepEqual(filterPanels(panels, "", true).map((p) => p.panel), ["other"]);
  assert.deepEqual(ids("acido", true), ["uric_acid"]);
  assert.deepEqual(ids("tsh", true), []);
});

test("sparkline places the last 12 values by date", () => {
  assert.equal(sparkline([point("2026-01-01", 1), point("2026-01-02", 3), point("2026-01-05", 2)], 80, 20), "0,20 20,0 80,10");
  const many = Array.from({ length: 15 }, (_, i) => point(`2026-01-${String(i + 1).padStart(2, "0")}`, i));
  assert.equal(sparkline(many, 80, 20).split(" ").length, 12);
});

test("sparkline is flat for equal values and empty without two dates", () => {
  assert.equal(sparkline([point("2025-01", 5), point("2026-01", 5)], 80, 20), "0,10 80,10");
  assert.equal(sparkline([], 80, 20), "");
  assert.equal(sparkline([point("2026-01-01", 5)], 80, 20), "");
  assert.equal(sparkline([point("2026-01-01", 5), point("2026-01-01", 6)], 80, 20), "");
});
