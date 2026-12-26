// ECharts options for the lab and measurement charts (spec §4.7). The data
// rules (units, comparators, conversions) are applied in Rust; this file
// only draws what it gets.
import * as echarts from "echarts/core";
import { LineChart, ScatterChart } from "echarts/charts";
import {
  GridComponent,
  TooltipComponent,
  LegendComponent,
  MarkAreaComponent,
  MarkLineComponent,
} from "echarts/components";
import { SVGRenderer } from "echarts/renderers";
import type { AnalyteSeries, MetricChart, Point } from "./api";
import { fmtDate, fmtNumber, label, named, t } from "./i18n";
import { theme } from "./theme.svelte";

echarts.use([
  LineChart,
  ScatterChart,
  GridComponent,
  TooltipComponent,
  LegendComponent,
  MarkAreaComponent,
  MarkLineComponent,
  SVGRenderer,
]);

export { echarts };
export type Option = echarts.EChartsCoreOption;

/** Flag colors for HTML (legend, table): the CSS tokens behind the chart flags. */
export const FLAG_COLOR: Record<string, string> = { H: "var(--danger)", L: "var(--info)", A: "var(--warn)" };

// Light-theme values, used when the CSS tokens cannot be read (no DOM).
const FALLBACK = {
  brand: "#0e5f63",
  danger: "#b42318",
  info: "#1f5fa8",
  warn: "#9a5b00",
  ai: "#6b3fa0",
  muted: "#5b6b75",
  line: "#e1e8ec",
  surface: "#ffffff",
  text: "#14212b",
};

/** `#rrggbb` with an alpha, as `rgba()`; ECharts parses rgba but not `color-mix()`. */
function alpha(hex: string, a: number): string {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  if (!m) return hex;
  const [r, g, b] = m.slice(1).map((x) => parseInt(x, 16));
  return `rgba(${r}, ${g}, ${b}, ${a})`;
}

/** Chart colors resolved from the design tokens in `app.css` (spec §4.6). */
export function chartTheme() {
  // Read the theme so a template that builds an option re-runs on an OS switch.
  void theme.dark;
  const css = typeof document === "undefined" ? null : getComputedStyle(document.documentElement);
  const v = (name: string, fallback: string) => css?.getPropertyValue(name).trim() || fallback;
  const brand = v("--brand-600", FALLBACK.brand);
  const flags: Record<string, string> = {
    H: v("--danger", FALLBACK.danger),
    L: v("--info", FALLBACK.info),
    A: v("--warn", FALLBACK.warn),
  };
  return {
    normal: brand,
    flags,
    band: alpha(brand, 0.14),
    reference: v("--muted", FALLBACK.muted),
    axis: v("--muted", FALLBACK.muted),
    grid: v("--line", FALLBACK.line),
    surface: v("--surface", FALLBACK.surface),
    text: v("--text", FALLBACK.text),
    series: [brand, v("--ai", FALLBACK.ai), v("--warn", FALLBACK.warn)],
  };
}
type Theme = ReturnType<typeof chartTheme>;

/** Axis, grid and tooltip styling shared by both chart kinds. */
function axisStyle(th: Theme) {
  return {
    axisLine: { lineStyle: { color: th.grid } },
    axisLabel: { color: th.axis },
    splitLine: { lineStyle: { color: th.grid } },
    nameTextStyle: { color: th.axis, align: "right" },
  };
}
function tooltipStyle(th: Theme) {
  return { backgroundColor: th.surface, borderColor: th.grid, textStyle: { color: th.text } };
}
const DAY = 86_400_000;

const ms = (d: string) => Date.parse(d.length === 7 ? `${d}-01` : d);
const iso = (t: number) => new Date(t).toISOString().slice(0, 10);

/** End of each point's reference segment: the next point's date, or a margin after the last. */
function segmentEnds(points: Point[]): string[] {
  const first = ms(points[0].date);
  const last = ms(points[points.length - 1].date);
  const margin = Math.max((last - first) * 0.04, 10 * DAY);
  return points.map((p, i) => (i + 1 < points.length ? points[i + 1].date : iso(ms(p.date) + margin)));
}

/**
 * One analyte: values as markers colored by the recorded flag (hollow for
 * comparator values), the reference band stepped per row, and one-sided
 * bounds drawn as threshold lines.
 */
export function labOption(s: AnalyteSeries): Option {
  const th = chartTheme();
  const pts = s.points;
  const ends = segmentEnds(pts);
  const band: unknown[] = [];
  const thresholds: unknown[] = [];
  pts.forEach((p, i) => {
    const [x0, x1] = [p.date, ends[i]];
    if (p.ref_low !== null && p.ref_high !== null) {
      band.push([{ xAxis: x0, yAxis: p.ref_low }, { xAxis: x1, yAxis: p.ref_high }]);
    } else {
      for (const y of [p.ref_low, p.ref_high]) {
        if (y !== null) thresholds.push([{ coord: [x0, y] }, { coord: [x1, y] }]);
      }
    }
  });

  const ys = pts.flatMap((p) => [p.value, p.ref_low, p.ref_high]).filter((v): v is number => v !== null);
  const lo = Math.min(...ys);
  const hi = Math.max(...ys);
  const pad = (hi - lo || Math.abs(hi) || 1) * 0.15;

  const markers = pts.map((p) => {
    const color = th.flags[p.flag] ?? th.normal;
    return {
      value: [p.date, p.value],
      point: p,
      symbol: p.converted ? "diamond" : "circle",
      symbolSize: 10,
      itemStyle: p.comparator
        ? { color: th.surface, borderColor: color, borderWidth: 2 }
        : { color, borderColor: color },
    };
  });

  return {
    animation: false,
    grid: { left: 56, right: 24, top: 16, bottom: 32 },
    xAxis: {
      type: "time",
      min: ms(pts[0].date) - 10 * DAY,
      // As a string, so ECharts reads it in local time like the marks: in UTC
      // the last reference line would end past the axis and not be drawn.
      max: ends[ends.length - 1],
      ...axisStyle(th),
      axisLabel: { color: th.axis, hideOverlap: true, formatter: (v: number) => fmtDate(iso(v)) },
    },
    yAxis: {
      type: "value",
      name: s.unit,
      ...axisStyle(th),
      axisLabel: { color: th.axis, formatter: (v: number) => fmtNumber(v) },
      min: lo >= 0 && lo - pad < 0 ? 0 : Number((lo - pad).toPrecision(3)),
      max: Number((hi + pad).toPrecision(3)),
    },
    tooltip: {
      ...tooltipStyle(th),
      trigger: "item",
      formatter: (params: { data?: { point?: Point } }) => {
        const p = params.data?.point;
        if (!p) return "";
        const parts = [
          `<b>${fmtDate(p.date)}</b>`,
          `${p.comparator ?? ""}${fmtNumber(p.value)} ${s.unit}`,
        ];
        if (p.flag) parts.push(label("flag", p.flag));
        if (p.converted) parts.push(t("charts.converted"));
        return parts.join("<br>");
      },
    },
    series: [
      {
        type: "line",
        data: pts.map((p) => [p.date, p.value]),
        showSymbol: false,
        silent: true,
        lineStyle: { color: th.reference, width: 1.5 },
        markArea: { silent: true, itemStyle: { color: th.band }, data: band },
        markLine: {
          silent: true,
          symbol: "none",
          label: { show: false },
          lineStyle: { color: th.normal, type: "dashed", width: 1.5 },
          data: thresholds,
        },
      },
      { type: "scatter", data: markers, z: 3 },
    ],
  };
}

/** One metric chart; blood pressure has two lines. */
export function metricOption(c: MetricChart): Option {
  const th = chartTheme();
  return {
    animation: false,
    color: th.series,
    grid: { left: 56, right: 24, top: c.lines.length > 1 ? 32 : 16, bottom: 32 },
    legend: c.lines.length > 1 ? { top: 0, textStyle: { color: th.text } } : undefined,
    xAxis: {
      type: "time", ...axisStyle(th),
      axisLabel: { color: th.axis, hideOverlap: true, formatter: (v: number) => fmtDate(iso(v)) },
    },
    yAxis: {
      type: "value", name: c.unit, scale: true, ...axisStyle(th),
      axisLabel: { color: th.axis, formatter: (v: number) => fmtNumber(v) },
    },
    tooltip: { ...tooltipStyle(th), trigger: "axis", valueFormatter: (v: number) => `${fmtNumber(v)} ${c.unit}` },
    series: c.lines.map((l) => ({
      type: "line",
      name: named(l.label, l.label_en),
      data: l.points,
      symbolSize: 7,
    })),
  };
}
