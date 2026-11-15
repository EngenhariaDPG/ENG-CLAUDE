<script lang="ts">
  import GanharOportunidade from '../GanharOportunidade.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir, rota } from '$lib/rota.svelte';
  import type { ColunaFunil, Estagio, MotivoPerda, Oportunidade } from '$lib/tipos';
  import { diasAte, ESTAGIOS, moeda, moedaCurta, relativo, rotulo, MOTIVOS_PERDA } from '$lib/formato';
  import FormOportunidade from '../FormOportunidade.svelte';
  import FormPerda from '../FormPerda.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let colunas = $state<ColunaFunil[] | null>(null);
  let nova = $state(rota.consulta.get('novo') === '1');
  let arrastando = $state<Oportunidade | null>(null);
  let sobre = $state<Estagio | null>(null);
  let perdendo = $state<Oportunidade | null>(null);
  let perdaAberta = $state(false);
  let mostrarFechadas = $state(false);

  async function carregar() {
    try {
      colunas = await chamar('funil');
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  $effect(() => aoNovo(() => (nova = true)));

  const visiveis = $derived(colunas ? colunas.filter((c) => mostrarFechadas || (c.estagio !== 'ganha' && c.estagio !== 'perdida')) : []);
  const abertas = $derived(colunas ? colunas.filter((c) => c.estagio !== 'ganha' && c.estagio !== 'perdida') : []);
  const totalAberto = $derived(abertas.reduce((s, c) => s + Number(c.total), 0));
  const totalPonderado = $derived(abertas.reduce((s, c) => s + Number(c.ponderado), 0));

  let ganhar = $state<number | null>(null);
  async function soltar(destino: Estagio) {
    const o = arrastando;
    arrastando = null;
    sobre = null;
    if (!o || o.estagio === destino) return;
    if (destino === 'ganha') {
      ganhar = o.id;
      return;
    }
    if (destino === 'perdida') {
      perdendo = o;
      perdaAberta = true;
      return;
    }
    if (await executar('oportunidade_mover', { id: o.id, estagio: destino }, `${o.codigo} → ${ESTAGIOS[destino]}`)) carregar();
  }

  async function perder(motivo: MotivoPerda) {
    if (!perdendo) return;
    if (await executar('oportunidade_perder', { id: perdendo.id, motivo }, 'Oportunidade marcada como perdida')) carregar();
    perdendo = null;
  }
</script>

<div class="flex h-full flex-col p-6">
  <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">Funil</h1>
      <p class="sub">Aberto {moeda(totalAberto)} · ponderado {moeda(totalPonderado)}. Arraste os cards entre colunas.</p>
    </div>
    <div class="flex items-center gap-3">
      <label class="flex items-center gap-1.5 text-xs text-texto-2"><input type="checkbox" bind:checked={mostrarFechadas} /> ganhas e perdidas (90 dias)</label>
      <button class="btn btn-primario" onclick={() => (nova = true)}>Nova oportunidade</button>
    </div>
  </div>

  {#if !colunas}
    <Carregando />
  {:else}
    <div class="flex min-h-0 flex-1 gap-3 overflow-x-auto pb-2">
      {#each visiveis as c (c.estagio)}
        <section role="list"
          class="flex w-72 shrink-0 flex-col rounded-[4px] border bg-superficie-2 transition-colors {sobre === c.estagio ? 'border-acento bg-acento-suave' : 'border-borda'}"
          ondragover={(e) => { e.preventDefault(); sobre = c.estagio; }}
          ondragleave={() => { if (sobre === c.estagio) sobre = null; }}
          ondrop={(e) => { e.preventDefault(); soltar(c.estagio); }}>
          <header class="border-b border-borda px-3 py-2">
            <div class="flex items-center justify-between">
              <span class="text-[13px] font-semibold">{rotulo(ESTAGIOS, c.estagio)}</span>
              <span class="rounded-full bg-superficie px-1.5 text-[11px] text-texto-3">{c.quantidade}</span>
            </div>
            <div class="text-[11px] text-texto-3 tabular-nums">{moedaCurta(c.total)}{c.estagio !== 'ganha' && c.estagio !== 'perdida' ? ` · pond. ${moedaCurta(c.ponderado)}` : ''}</div>
          </header>
          <div class="flex flex-1 flex-col gap-2 overflow-y-auto p-2">
            {#each c.itens as o (o.id)}
              {@const d = diasAte(o.proxima_atividade_em)}
              <div role="listitem" draggable="true"
                class="card cursor-grab p-2.5 active:cursor-grabbing {arrastando?.id === o.id ? 'opacity-40' : ''}"
                ondragstart={(e) => { arrastando = o; e.dataTransfer?.setData('text/plain', String(o.id)); }}
                ondragend={() => { arrastando = null; sobre = null; }}>
                <button class="block w-full text-left" onclick={() => ir(`/oportunidades/${o.id}`)}>
                  <div class="text-[13px] leading-snug font-medium">{o.titulo}</div>
                  <div class="mt-0.5 truncate text-[11px] text-texto-2">{o.empresa_nome}</div>
                  <div class="mt-2 flex items-center justify-between text-[11px]">
                    <span class="font-semibold tabular-nums">{moeda(o.valor_estimado)}</span>
                    {#if o.estagio === 'perdida'}
                      <span class="text-perigo">{rotulo(MOTIVOS_PERDA, o.motivo_perda)}</span>
                    {:else if o.estagio !== 'ganha'}
                      {#if d === null}
                        <span class="text-perigo" title="Sem próxima atividade">sem follow-up</span>
                      {:else}
                        <span class={d < 0 ? 'text-perigo' : d === 0 ? 'text-alerta' : 'text-texto-3'}>{relativo(o.proxima_atividade_em)}</span>
                      {/if}
                    {/if}
                  </div>
                </button>
              </div>
            {:else}
              <p class="py-4 text-center text-[11px] text-texto-3">Arraste para cá</p>
            {/each}
          </div>
        </section>
      {/each}
      {#if !mostrarFechadas}
        <section role="list" class="flex w-28 shrink-0 flex-col items-center justify-center rounded-[4px] border border-dashed text-center text-[12px] transition-colors {sobre === 'ganha' ? 'border-ok bg-ok-suave text-ok' : 'border-borda-forte text-texto-3'}"
          ondragover={(e) => { e.preventDefault(); sobre = 'ganha'; }} ondragleave={() => (sobre = null)} ondrop={(e) => { e.preventDefault(); soltar('ganha'); }}>
          Solte aqui:<br /><b>Ganha</b>
        </section>
        <section role="list" class="flex w-28 shrink-0 flex-col items-center justify-center rounded-[4px] border border-dashed text-center text-[12px] transition-colors {sobre === 'perdida' ? 'border-perigo bg-perigo-suave text-perigo' : 'border-borda-forte text-texto-3'}"
          ondragover={(e) => { e.preventDefault(); sobre = 'perdida'; }} ondragleave={() => (sobre = null)} ondrop={(e) => { e.preventDefault(); soltar('perdida'); }}>
          Solte aqui:<br /><b>Perdida</b>
        </section>
      {/if}
    </div>
  {/if}
</div>

<FormOportunidade bind:aberto={nova} onsalvo={carregar} />
<FormPerda bind:aberto={perdaAberta} onconfirmar={perder} />

<GanharOportunidade bind:oportunidadeId={ganhar} onmudou={carregar} />
