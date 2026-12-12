<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { echarts, type Option } from "$lib/charts";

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
    chart?.setOption(option, true);
  });

  onDestroy(() => {
    ro?.disconnect();
    chart?.dispose();
  });
</script>

<div bind:this={el} style="height: {height}px; width: 100%"></div>
