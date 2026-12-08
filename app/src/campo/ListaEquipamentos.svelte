<script lang="ts">
  // Os equipamentos no celular (fase 8; a busca, fase 15, F15-R04): os que estão em obra e os de fora, com a
  // situação do prazo e o aviso da mudança que espera o ERP. Toque abre a ficha; "Novo equipamento" cadastra na rua.
  import { data as dataBr } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { SITUACAO } from '../erp/telas/equipamentos/comum';
  import Busca from './Busca.svelte';
  import { campo, visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { achou } from './texto';

  const v = $derived(visao());
  let busca = $state('');
  const lista = $derived(v.equipamentos.filter((e) => achou(busca, e.resumo.identificacao, e.resumo.parceiro_nome, e.obra?.nome, e.resumo.numero_serie, e.resumo.codigo)));
  const grupos = $derived([['Em obra', lista.filter((e) => e.obra)], ['Fora de obra', lista.filter((e) => !e.obra)]] as const);
</script>

<section class="space-y-2" data-lista>
  {#if campo.dados}
    <button class="btn btn-primario min-h-11 w-full justify-center" onclick={() => ir({ nome: 'novo-equipamento' })} data-novo-equipamento-abrir>Novo equipamento</button>
    <Busca bind:valor={busca} dica="Buscar pelo nome, cliente, obra ou série" />
    {#each grupos as [titulo, l] (titulo)}
      {#if l.length}<h2 class="pt-2 t-legenda font-semibold text-texto-2">{titulo}</h2>{/if}
      {#each l as e (e.resumo.id)}
        {@const s = e.resumo.situacao}
        <button class="t-cartao block w-full space-y-1 text-left" data-equipamento={e.resumo.id} onclick={() => ir({ nome: 'equipamento', id: e.resumo.id })}>
          <span class="flex items-center justify-between gap-2">
            <span class="font-medium">{e.resumo.identificacao}</span>
            {#if v.pendentes.has(e.resumo.id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">mudança para o ERP</span>
            {:else if s}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA[SITUACAO[s][1]]}">{SITUACAO[s][0]}</span>{/if}
          </span>
          {#if e.obra}<span class="block t-legenda text-texto-2">{e.obra.nome}{e.obra.construtora ? ` · ${e.obra.construtora}` : ''}</span>{/if}
          <span class="block t-legenda text-texto-3">{e.resumo.parceiro_nome}{e.resumo.proxima ? ` · próxima ${dataBr(e.resumo.proxima)}` : ''}{e.pendencias.length ? ` · ${e.pendencias.length} pendência(s)` : ''}</span>
        </button>
      {/each}
    {/each}
    {#if !v.equipamentos.length}<p class="t-legenda text-texto-3">Nenhum equipamento ainda. Crie um aqui ou no ERP.</p>
    {:else if !lista.length}<p class="t-legenda text-texto-3">Nada com "{busca}".</p>{/if}
  {:else}
    <p class="t-legenda text-texto-3">Pareie com o ERP para trazer os equipamentos, ou comece sem o computador em Ajustes.</p>
  {/if}
</section>
