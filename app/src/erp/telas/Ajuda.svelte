<script lang="ts">
  // Ajuda (ERP 0.9): o manual do ERP dentro do programa — o mesmo `erp/MANUAL.md` que o Prumo consulta.
  // À esquerda as seções; em cima, a busca (filtra as seções pelas palavras, sem acento); o botão
  // "Perguntar ao Prumo" abre o assistente. F1 abre esta tela de qualquer lugar. "Imprimir ou salvar em
  // PDF" mostra o manual inteiro e chama a impressão (no Windows, "Microsoft Print to PDF" salva o PDF);
  // "Ver se há versão nova" abre a página dos instaladores (1.0).
  import { tick } from 'svelte';
  import manual from '../../../../erp/MANUAL.md?raw';
  import { secoes } from '$lib/markdown';
  import { alternarPrumo } from '$lib/prumo/estado.svelte';
  import { executar } from '../api';

  /** Onde ficam os instaladores mais novos (a Release do GitHub, ver README). */
  const INSTALADORES = 'https://github.com/muitozika12/ENG-CLAUDE/releases/tag/instaladores';

  const todas = secoes(manual);
  let busca = $state('');
  let atual = $state(todas[0]?.id ?? '');

  const sem = (t: string) => t.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  const achadas = $derived.by(() => {
    const ps = sem(busca).split(/\s+/).filter((p) => p.length > 1);
    return ps.length ? todas.filter((s) => ps.every((p) => sem(`${s.titulo} ${s.texto}`).includes(p))) : todas;
  });
  const mostrada = $derived(achadas.find((s) => s.id === atual) ?? achadas[0] ?? null);
  let imprimindo = $state(false);

  /** O manual inteiro na tela e a janela de impressão do Windows (dá para salvar em PDF). */
  async function imprimir() {
    imprimindo = true;
    await tick();
    window.print();
    imprimindo = false;
  }
  async function versaoNova() {
    await executar('sistema_abrir', { url: INSTALADORES });
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Ajuda</h1>
    <input class="input w-96" type="search" bind:value={busca} placeholder="Procurar no manual (ex.: reajuste, nota, backup)" aria-label="Procurar no manual" />
    <button class="btn ml-auto" onclick={imprimir}>Imprimir ou salvar em PDF</button>
    <button class="btn" onclick={versaoNova}>Ver se há versão nova</button>
    <button class="btn" onclick={alternarPrumo}>Perguntar ao Prumo (Ctrl+J)</button>
  </div>
  {#if imprimindo}
    <!-- só na impressão: o manual inteiro, seção por seção -->
    <article class="manual impressao">
      <h1>Manual do Eng ERP</h1>
      {#each todas as s (s.id)}<h2>{s.titulo}</h2>{@html s.html}{/each}
    </article>
  {/if}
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
  .impressao { display: none; }
  .impressao h1 { font-size: 20px; font-weight: 700; margin-bottom: 12px; }
  .impressao h2 { font-size: 15px; font-weight: 600; margin: 16px 0 6px; break-after: avoid; }
  /* na impressão some tudo do programa e fica só o manual, em preto no branco */
  @media print {
    :global(body *) { visibility: hidden; }
    .impressao, .impressao :global(*) { visibility: visible; color: #000 !important; background: #fff !important; }
    .impressao { display: block; position: absolute; left: 0; top: 0; width: 100%; padding: 0 12mm; font-size: 11pt; line-height: 1.45; }
  }
</style>
