<script lang="ts">
  // O sininho da barra do topo (ERP 1.4; nos dois programas desde a 2.43, F4-R03): quantas coisas
  // precisam de você agora (as mesmas da tela Hoje) e as primeiras numa lista; "Ver tudo" abre o Hoje.
  // Vale em qualquer tela — e é o que garante que nada se perde quando a tela inicial escolhida não é
  // o Hoje. Confere a cada 5 min. Cada programa passa a função que junta as pendências dele
  // (`erp/hoje.ts`, `modulos/painel/hoje.ts`).
  import { onMount } from 'svelte';
  import { COR_GRAVIDADE as COR, type Pendencia } from '../pendencias';
  import Icone from './Icone.svelte';

  let { carregar, hoje = '#/' }: { carregar: () => Promise<Pendencia[]>; hoje?: string } = $props();

  let lista = $state<Pendencia[]>([]);
  let aberto = $state(false);
  let raiz: HTMLElement | undefined = $state();
  /** Só o que passou do prazo ou vence logo conta no número (o "para saber" fica no Hoje). */
  const urgentes = $derived(lista.filter((p) => p.gravidade !== 'normal'));

  async function conferir() {
    try {
      lista = await carregar();
    } catch {
      /* sem banco por um instante: tenta na próxima */
    }
  }
  onMount(() => {
    conferir();
    const t = setInterval(conferir, 5 * 60 * 1000);
    return () => clearInterval(t);
  });
  function fora(e: MouseEvent) {
    if (aberto && raiz && !raiz.contains(e.target as Node)) aberto = false;
  }
</script>

<svelte:window onmousedown={fora} onkeydown={(e) => { if (e.key === 'Escape') aberto = false; }} />

<div class="relative" bind:this={raiz}>
  <button class="btn btn-fantasma btn-sm relative" aria-haspopup="dialog" aria-expanded={aberto}
    aria-label={urgentes.length ? `${urgentes.length} coisas precisam de você` : 'Nada urgente'}
    title={urgentes.length ? `${urgentes.length} coisa(s) precisam de você` : 'Nada urgente'}
    onclick={() => { aberto = !aberto; if (aberto) conferir(); }}>
    <Icone nome="sino" tamanho={15} />
    {#if urgentes.length}
      <span class="absolute -top-0.5 -right-0.5 min-w-4 rounded-full bg-perigo px-1 text-center text-[10px] leading-4 font-semibold text-white">{urgentes.length}</span>
    {/if}
  </button>
  {#if aberto}
    <div role="dialog" aria-label="Precisa de você" class="absolute top-full right-0 z-40 mt-1 w-96 rounded-[3px] border border-borda bg-superficie shadow-lg">
      <div class="border-b border-borda px-3 py-2 text-[12px] font-semibold">Precisa de você</div>
      <div class="max-h-96 divide-y divide-borda overflow-y-auto">
        {#each lista.slice(0, 8) as p (p.chave)}
          <a class="flex items-start gap-2 px-3 py-2 hover:bg-superficie-2" href={'#' + p.caminho} onclick={() => (aberto = false)}>
            <span class="mt-1.5 h-2 w-2 shrink-0 rounded-full {COR[p.gravidade]}"></span>
            <span class="min-w-0">
              <span class="block truncate text-[13px]">{p.titulo}</span>
              <span class="block truncate text-[11px] text-texto-3">{p.detalhe}</span>
            </span>
          </a>
        {:else}
          <p class="px-3 py-5 text-center text-[13px] text-texto-3">Nada pendente.</p>
        {/each}
      </div>
      <a class="block border-t border-borda px-3 py-2 text-center text-[12px] text-acento hover:bg-superficie-2" href={hoje} onclick={() => (aberto = false)}>Ver tudo no Hoje</a>
    </div>
  {/if}
</div>
