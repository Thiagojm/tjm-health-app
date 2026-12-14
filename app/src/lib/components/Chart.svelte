<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { echarts, type Option } from "$lib/charts";
  import { locale } from "$lib/i18n";

  let { option, height = 240 }: { option: Option; height?: number } = $props();
  let el: HTMLDivElement;
  let chart: ReturnType<typeof echarts.init> | undefined;
  let ro: ResizeObserver | undefined;

  onMount(() => {
    chart = echarts.init(el, undefined, { renderer: "svg" });
    chart.setOption(option);
    ro = new ResizeObserver(() => chart?.resize());
    ro.observe(el);
  });

  $effect(() => {
    // The axis and tooltip formatters read the locale when echarts calls them,
    // outside Svelte's tracking: redraw on a language change.
    void locale.current;
    chart?.setOption(option, true);
  });

  onDestroy(() => {
    ro?.disconnect();
    chart?.dispose();
  });
</script>

<div bind:this={el} style="height: {height}px; width: 100%"></div>
