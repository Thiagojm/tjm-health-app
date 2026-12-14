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

export const FLAG_COLOR: Record<string, string> = { H: "#c0392b", L: "#2e6fb7", A: "#d68910" };
const NORMAL = "#2f6f5e";
const BAND = "rgba(47, 111, 94, 0.12)";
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
    const color = FLAG_COLOR[p.flag] ?? NORMAL;
    return {
      value: [p.date, p.value],
      point: p,
      symbol: p.converted ? "diamond" : "circle",
      symbolSize: 10,
      itemStyle: p.comparator
        ? { color: "#ffffff", borderColor: color, borderWidth: 2 }
        : { color, borderColor: color },
    };
  });

  return {
    animation: false,
    grid: { left: 56, right: 24, top: 16, bottom: 32 },
    xAxis: {
      type: "time",
      min: ms(pts[0].date) - 10 * DAY,
      max: ms(ends[ends.length - 1]),
      axisLabel: { formatter: (v: number) => fmtDate(iso(v)) },
    },
    yAxis: {
      type: "value",
      name: s.unit,
      nameTextStyle: { align: "right" },
      axisLabel: { formatter: (v: number) => fmtNumber(v) },
      min: lo >= 0 && lo - pad < 0 ? 0 : Number((lo - pad).toPrecision(3)),
      max: Number((hi + pad).toPrecision(3)),
    },
    tooltip: {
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
        lineStyle: { color: "#9a9a94", width: 1.5 },
        markArea: { silent: true, itemStyle: { color: BAND }, data: band },
        markLine: {
          silent: true,
          symbol: "none",
          label: { show: false },
          lineStyle: { color: NORMAL, type: "dashed", width: 1.5 },
          data: thresholds,
        },
      },
      { type: "scatter", data: markers, z: 3 },
    ],
  };
}

/** One metric chart; blood pressure has two lines. */
export function metricOption(c: MetricChart): Option {
  const colors = ["#2f6f5e", "#8e44ad", "#d68910"];
  return {
    animation: false,
    color: colors,
    grid: { left: 56, right: 24, top: c.lines.length > 1 ? 32 : 16, bottom: 32 },
    legend: c.lines.length > 1 ? { top: 0 } : undefined,
    xAxis: { type: "time", axisLabel: { formatter: (v: number) => fmtDate(iso(v)) } },
    yAxis: { type: "value", name: c.unit, scale: true, nameTextStyle: { align: "right" }, axisLabel: { formatter: (v: number) => fmtNumber(v) } },
    tooltip: { trigger: "axis", valueFormatter: (v: number) => `${fmtNumber(v)} ${c.unit}` },
    series: c.lines.map((l) => ({
      type: "line",
      name: named(l.label, l.label_en),
      data: l.points,
      symbolSize: 7,
    })),
  };
}
