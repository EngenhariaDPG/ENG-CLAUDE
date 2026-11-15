<script lang="ts">
  // Ajuda (ERP 0.9): o manual do ERP dentro do programa — o mesmo `erp/MANUAL.md` que o Prumo consulta.
  // À esquerda as seções; em cima, a busca (filtra as seções pelas palavras, sem acento); o botão
  // "Perguntar ao Prumo" abre o assistente. F1 abre esta tela de qualquer lugar.
  import manual from '../../../../erp/MANUAL.md?raw';
  import { secoes } from '$lib/markdown';
  import { alternarPrumo } from '$lib/prumo/estado.svelte';

  const todas = secoes(manual);
  let busca = $state('');
  let atual = $state(todas[0]?.id ?? '');

  const sem = (t: string) => t.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  const achadas = $derived.by(() => {
    const ps = sem(busca).split(/\s+/).filter((p) => p.length > 1);
    return ps.length ? todas.filter((s) => ps.every((p) => sem(`${s.titulo} ${s.texto}`).includes(p))) : todas;
  });
  const mostrada = $derived(achadas.find((s) => s.id === atual) ?? achadas[0] ?? null);
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Ajuda</h1>
    <input class="input w-80" type="search" bind:value={busca} placeholder="Procurar no manual (ex.: reajuste, nota, backup)" aria-label="Procurar no manual" />
    <button class="btn ml-auto" onclick={alternarPrumo}>Perguntar ao Prumo (Ctrl+J)</button>
  </div>
  <div class="grid gap-4 lg:grid-cols-[260px_1fr]">
    <nav class="card h-fit p-2 text-[13px] lg:sticky lg:top-4" aria-label="Seções do manual">
      {#each achadas as s (s.id)}
        <button class="block w-full rounded-[2px] px-3 py-1.5 text-left {mostrada?.id === s.id ? 'bg-acento-suave text-texto font-medium' : 'text-texto-2 hover:bg-superficie-2'}" onclick={() => (atual = s.id)}>{s.titulo}</button>
      {:else}
        <p class="px-3 py-2 text-texto-3">Nada no manual com essas palavras. Pergunte ao Prumo.</p>
      {/each}
    </nav>
    {#if mostrada}
      <article class="card manual px-6 py-5 text-[14px] leading-relaxed">
        <h2 class="mb-3 text-[16px] font-semibold">{mostrada.titulo}</h2>
        <!-- o HTML vem do manual do próprio programa, já escapado pelo $lib/markdown -->
        {@html mostrada.html}
      </article>
    {/if}
  </div>
</div>

<style>
  .manual :global(p) { margin: 0 0 0.75rem; }
  .manual :global(ul), .manual :global(ol) { margin: 0 0 0.75rem 1.25rem; }
  .manual :global(ul) { list-style: disc; }
  .manual :global(ol) { list-style: decimal; }
  .manual :global(li) { margin-bottom: 0.35rem; }
  .manual :global(h3), .manual :global(h4) { margin: 1rem 0 0.5rem; font-weight: 600; }
  .manual :global(code) { font-family: var(--font-mono, monospace); font-size: 0.9em; }
</style>
