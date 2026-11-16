<script lang="ts">
  // A tela do mapa dos clientes, a mesma no Eng CRM e no Eng ERP (2.41 / 1.3, ADR 0048): os filtros
  // de cada programa em cima (`filtros`), a legenda das cores, o mapa e, embaixo, quem ficou de fora
  // por falta de endereço. "Localizar os endereços" procura os que faltam, 5 de cada vez (um por
  // segundo, a regra do OpenStreetMap), redesenhando o mapa a cada rodada, até acabar ou parar.
  import type { Snippet } from 'svelte';
  import { tratarErro } from '$lib/canal';
  import Carregando from './Carregando.svelte';
  import Mapa, { type Marcador } from './Mapa.svelte';

  /** O mapa do servidor (`eng_geo::Mapa`). */
  interface Dados {
    marcadores: Marcador[];
    sem_endereco: string[];
    a_procurar: number;
  }

  let {
    titulo = 'Mapa dos clientes',
    carregar,
    localizar,
    cores,
    legenda,
    filtros,
  }: {
    titulo?: string;
    /** busca o mapa com os filtros da tela */
    carregar: () => Promise<Dados>;
    /** procura uma rodada de endereços */
    localizar: () => Promise<{ procurados: number; achados: number; faltam: number }>;
    cores: Record<string, string>;
    /** grupo → nome na legenda */
    legenda: Record<string, string>;
    filtros?: Snippet;
  } = $props();

  let dados = $state<Dados | null>(null);
  let rodando = $state(false);
  let parar = false;
  let progresso = $state('');
  let mapa = $state<ReturnType<typeof Mapa> | null>(null);

  /** Recarrega (os filtros chamam). */
  export async function recarregar() {
    try {
      dados = await carregar();
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    recarregar();
  });

  /** Procura os endereços que faltam, rodada a rodada, redesenhando. */
  async function procurar() {
    rodando = true;
    parar = false;
    let feitos = 0;
    let achados = 0;
    try {
      while (!parar) {
        const r = await localizar();
        feitos += r.procurados;
        achados += r.achados;
        progresso = `${feitos} procurado(s), ${achados} achado(s); faltam ${r.faltam}`;
        await recarregar();
        if (!r.faltam || !r.procurados) break;
      }
    } catch (e) {
      tratarErro(e);
    } finally {
      rodando = false;
    }
  }
  const presentes = $derived(new Set((dados?.marcadores ?? []).map((m) => m.grupo)));
</script>

<div class="w-full space-y-3 px-6 py-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">{titulo}</h1>
    {#if filtros}{@render filtros()}{/if}
    <div class="ml-auto flex items-center gap-2">
      {#if rodando}
        <span class="text-[12px] text-texto-2">{progresso || 'Procurando…'}</span>
        <button class="btn btn-sm" onclick={() => (parar = true)}>Parar</button>
      {:else if dados?.a_procurar}
        <button class="btn btn-primario btn-sm" onclick={procurar} title="Procura cada endereço no OpenStreetMap (internet), um por segundo">Localizar os endereços ({dados.a_procurar})</button>
      {/if}
      <button class="btn btn-sm" onclick={() => mapa?.enquadrar()}>Ver todos</button>
    </div>
  </div>
  {#if !dados}
    <Carregando />
  {:else}
    <div class="flex flex-wrap items-center gap-4 text-[12px] text-texto-2">
      {#each Object.entries(legenda) as [g, nome] (g)}
        {#if presentes.has(g)}
          <span class="inline-flex items-center gap-1.5"><span class="h-2.5 w-2.5 rounded-full" style="background: {cores[g]}"></span>{nome} ({dados.marcadores.filter((m) => m.grupo === g).length})</span>
        {/if}
      {/each}
      <span class="inline-flex items-center gap-1.5"><span class="h-2.5 w-2.5 rounded-full border border-dashed border-texto-2"></span>tracejado: centro da cidade</span>
      {#if progresso && !rodando}<span>· {progresso}</span>{/if}
    </div>
    <Mapa bind:this={mapa} marcadores={dados.marcadores} {cores} />
    {#if dados.sem_endereco.length}
      <details class="text-[12px] text-texto-2">
        <summary class="cursor-pointer">{dados.sem_endereco.length} sem cidade e UF (nem CEP) no cadastro: não aparecem no mapa</summary>
        <p class="mt-1">{dados.sem_endereco.join(' · ')}</p>
      </details>
    {/if}
    <p class="text-[11px] text-texto-3">O fundo do mapa e a busca dos endereços usam a internet (OpenStreetMap). Cada endereço é procurado uma vez; mudou o endereço no cadastro, ele é procurado de novo.</p>
  {/if}
</div>
