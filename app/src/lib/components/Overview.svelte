<script lang="ts">
  import type { Document, PersonData } from "$lib/api";
  import {
    AI_BANNER, brDate, CATEGORY_LABEL, KIND_LABEL, ORIGIN_LABEL, PRIORITY_LABEL, STATUS_LABEL,
  } from "$lib/text";
  import Markdown from "./Markdown.svelte";

  let {
    data,
    latest,
    readOnly,
    onopen,
    ontab,
  }: {
    data: PersonData;
    latest: Document | null;
    readOnly: boolean;
    onopen: (path: string) => void;
    ontab: (tab: string) => void;
  } = $props();
  let showViolations = $state(false);
</script>

<div class="grid">
  <section class="panel">
    <h2>Ações pendentes</h2>
    {#if data.actions.length === 0}
      <p class="muted">Nenhuma ação em aberto.</p>
    {:else}
      <ul class="plain list">
        {#each data.actions as a (a.id)}
          <li>
            <div class="row">
              <span class="badge origin-{a.origin}">{ORIGIN_LABEL[a.origin] ?? a.origin}</span>
              <strong>{a.action}</strong>
            </div>
            <div class="muted small">
              {CATEGORY_LABEL[a.category] ?? a.category} · prioridade {PRIORITY_LABEL[a.priority] ?? a.priority}
              {#if a.due} · <span class:late={a.overdue}>até {brDate(a.due)}{a.overdue ? " (atrasada)" : ""}</span>{/if}
              {#if a.source} · <button class="link" onclick={() => a.source && onopen(a.source)}>fonte</button>{/if}
            </div>
            {#if a.notes}<div class="muted small">{a.notes}</div>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="panel">
    <h2>Problemas e achados</h2>
    {#if data.problems.length === 0}
      <p class="muted">Nenhum problema ativo ou em acompanhamento.</p>
    {:else}
      <ul class="plain list">
        {#each data.problems as p (p.id)}
          <li>
            <div class="row">
              <span class="badge {p.status}">{STATUS_LABEL[p.status] ?? p.status}</span>
              <strong>{p.title}</strong>
            </div>
            <div class="muted small">
              {p.kind === "finding" ? "achado" : "problema"}{#if p.since} · desde {brDate(p.since)}{/if}
              {#if p.source} · <button class="link" onclick={() => p.source && onopen(p.source)}>fonte</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<section class="panel">
  <h2>Última análise</h2>
  {#if latest && data.analyses.length}
    <div class="warn">{AI_BANNER}</div>
    <p class="muted">{brDate(data.analyses[0].date)} · {data.analyses[0].title}</p>
    <div class="analysis"><Markdown doc={latest} {onopen} /></div>
    {#if data.analyses.length > 1}
      <h3>Análises anteriores</h3>
      <ul>
        {#each data.analyses.slice(1) as a}
          <li><button class="link" onclick={() => a.path && onopen(a.path)}>{brDate(a.date)} — {a.title}</button></li>
        {/each}
      </ul>
    {/if}
  {:else}
    <p class="muted">Nenhuma análise ainda. Use o pedido “análise” em Primeiros passos.</p>
  {/if}
</section>

<div class="grid">
  <section class="panel">
    <h2>Validação</h2>
    {#if readOnly}
      <p class="muted">Não disponível em modo somente leitura.</p>
    {:else if data.violations.length === 0}
      <div class="ok">Nenhum problema nos arquivos.</div>
    {:else}
      <div class="error">
        {data.violations.length} problema(s) nos arquivos. Peça ao agente para corrigi-los.
        <button class="link" onclick={() => (showViolations = !showViolations)}>{showViolations ? "ocultar" : "ver lista"}</button>
      </div>
      {#if showViolations}<pre class="violations">{data.violations.join("\n")}</pre>{/if}
    {/if}
    <p>
      <button class="link" onclick={() => ontab("inbox")}>{data.inbox_count} arquivo(s) na inbox</button>
    </p>
  </section>

  <section class="panel">
    <h2>Linha do tempo recente</h2>
    {#if data.timeline.length === 0}
      <p class="muted">Nada registrado ainda.</p>
    {:else}
      <ul class="plain list">
        {#each data.timeline.slice(0, 5) as t}
          <li>
            <span class="muted small">{brDate(t.date)} · {KIND_LABEL[t.kind] ?? t.kind}</span><br />
            {#if t.path}<button class="link" onclick={() => t.path && onopen(t.path)}>{t.title}</button>{:else}{t.title}{/if}
          </li>
        {/each}
      </ul>
      <button class="link" onclick={() => ontab("timeline")}>ver tudo</button>
    {/if}
  </section>
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1rem; margin-bottom: 1rem; }
  section.panel { margin-bottom: 1rem; }
  .grid section.panel { margin-bottom: 0; }
  h2 { margin-top: 0; }
  .list li { padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
  .list li:last-child { border-bottom: none; }
  .small { font-size: 0.85rem; }
  .late { color: var(--danger); font-weight: 600; }
  .badge.origin-ai { background: #efe6f7; color: #6c3483; }
  .badge.origin-clinician { background: #e3edf9; color: #1f4e89; }
  .badge.active { background: var(--danger-soft); color: var(--danger); }
  .badge.monitoring { background: var(--warn-soft); color: var(--warn); }
  .analysis { max-height: 28rem; overflow: auto; border-top: 1px solid var(--line); padding-top: 0.5rem; }
  .violations { white-space: pre-wrap; font-size: 0.8rem; max-height: 16rem; overflow: auto; }
</style>
