import assert from "node:assert/strict";
import { test } from "node:test";
import { bucket, groupActions, parseNotes, section, situation, SUMMARY } from "../src/lib/recNotes.ts";

test("labelled notes parse in both languages, keeping links", () => {
  assert.deepEqual(
    parseNotes("Assunto: Fígado | Por quê: ver se mudou. | Como: em jejum: 8 h. | Dados: estável. | Fonte: X, 2025, https://example.org/a:b"),
    { subject: "Fígado", why: "ver se mudou.", how: "em jejum: 8 h.", data: "estável.", source: "X, 2025, https://example.org/a:b" },
  );
  assert.deepEqual(parseNotes("Subject: Liver | Why: to compare. | Source: X, 2025"), { subject: "Liver", why: "to compare.", source: "X, 2025" });
});

test("old, free, empty and malformed notes are not parsed", () => {
  for (const n of [
    "",
    "Motivo: sem exame. Fonte: diretriz, 2024.",
    "Sugerido na dúvida.",
    "Por quê: x | Assunto: Rins",
    "Assunto: Rins | Nota: x",
    "Assunto: Rins | solto",
    "Assunto: Rins | Como: x | Como: y",
    "Assunto: | Por quê: x",
  ]) assert.equal(parseNotes(n), null, n);
});

const doc = [
  "# Análise", "", "## Resumo", "", "1. Um", "", "### Junto", "dois", "",
  "## Por assunto", "", "### Fígado", "", "<!-- nota -->", "Está estável.", "Sem pressa.", "", "**O que fazer**", "", "- x", "",
  "### Rins", "", "**O que fazer**", "", "- y", "",
  "## Detalhes técnicos", "", "### Fígado", "", "**Fatos**", "", "### Sono", "", "Técnico.",
].join("\n");

test("section stops at the same or a higher level", () => {
  assert.equal(section(doc, SUMMARY), "1. Um\n\n### Junto\ndois");
  assert.equal(section(doc.replaceAll("\n", "\r\n"), SUMMARY), "1. Um\n\n### Junto\ndois");
  assert.equal(section(doc, ["Nada"]), null);
  assert.equal(section("## Summary\n\n## Next", SUMMARY), null);
});

test("situation reads the first paragraph, only in the reading part", () => {
  assert.equal(situation(doc, " fígado "), "Está estável.\nSem pressa.");
  assert.equal(situation(doc.replaceAll("\n", "\r\n"), "Fígado"), "Está estável.\nSem pressa.");
  assert.equal(situation(doc, "Rins"), null);
  assert.equal(situation(doc, "Sono"), null);
  assert.equal(situation("## Fatos registrados\n\n- x", "Fígado"), null);
});

test("bucket at the 3-month limit", () => {
  assert.equal(bucket("2026-04-14", "2026-01-15"), "now");
  assert.equal(bucket("2026-04-15", "2026-01-15"), "now");
  assert.equal(bucket("2026-04-16", "2026-01-15"), "later");
  assert.equal(bucket("2026-04", "2026-01-15"), "now");
  assert.equal(bucket("2026-05", "2026-01-15"), "later");
  // From day 31 the limit is the last day of a shorter month; it also crosses the year.
  assert.equal(bucket("2027-02-28", "2026-11-30"), "now");
  assert.equal(bucket("2027-03-01", "2026-11-30"), "later");
  assert.equal(bucket("2026-04-30", "2026-01-31"), "now");
  assert.equal(bucket("2026-05-01", "2026-01-31"), "later");
  assert.equal(bucket("2025-01", "2026-01-15"), "now");
  assert.equal(bucket("", "2026-01-15"), "undated");
});

test("every action appears once, grouped by subject, with the others last", () => {
  const a = (id, due, notes) => ({ id, due, notes });
  const actions = [
    a("old", "2026-01", "texto livre"),
    a("l1", "2026-02", "Assunto: Fígado | Por quê: x"),
    a("k1", "2026-02", "Assunto: Rins | Por quê: x"),
    a("l2", "2026-03", "Assunto: fígado  | Por quê: x"),
    a("l3", "2029-01", "Assunto: Fígado | Por quê: x"),
  ];
  const s = groupActions(actions, "2026-01-15");
  assert.deepEqual(
    s.map((x) => [x.bucket, x.count, x.groups.map((g) => [g.subject, g.first, g.items.map((i) => i.action.id)])]),
    [
      ["now", 4, [["Fígado", true, ["l1", "l2"]], ["Rins", true, ["k1"]], [null, false, ["old"]]]],
      ["later", 1, [["Fígado", false, ["l3"]]]],
    ],
  );
});
