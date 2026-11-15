<script lang="ts">
  // Contratos: a lista por status, com busca no código, título ou cliente, e os avisos (renovar,
  // reajuste, vigência vencida). "Novo contrato" abre um rascunho em branco; o caminho mais comum é
  // o botão "Gerar contrato" do orçamento aceito.
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoContrato } from '../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { STATUS, porPeriodo } from './contrato/comum';

  let lista = $state<ResumoContrato[] | null>(null);
  let busca = $state('');
  let status = $state('ativo');
  let espera: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    try {
      lista = await chamar('contrato_listar', { busca, status });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void status;
    untrack(carregar);
  });
  const abas = [
    { id: 'ativo', rotulo: 'Ativos' }, { id: 'rascunho', rotulo: 'Rascunhos' }, { id: 'encerrado', rotulo: 'Encerrados' },
    { id: 'cancelado', rotulo: 'Cancelados' }, { id: '', rotulo: 'Todos' },
  ];
  // quanto os recorrentes ativos somam por mês (o valor do período dividido pelos meses)
  const porMes = $derived(
    (lista ?? []).filter((c) => c.status === 'ativo' && c.tipo === 'recorrente').reduce((s, c) => s + Number(c.valor) / c.periodicidade_meses, 0),
  );
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Contratos</h1>
    <div class="ml-auto flex items-center gap-2">
      <input class="input w-72" placeholder="Buscar por código, título ou cliente" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <a class="btn btn-primario" href="#/contratos/novo">Novo contrato</a>
    </div>
  </div>
  <div class="flex items-end gap-3">
    <Abas {abas} bind:atual={status} />
    {#if porMes > 0}<span class="ml-auto pb-2 text-[12px] text-texto-2">Recorrentes ativos: <b class="num">{moeda(porMes)}</b> por mês</span>{/if}
  </div>
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca || status !== 'ativo' ? 'Nada encontrado' : 'Nenhum contrato ativo'}
        texto={busca || status !== 'ativo' ? '' : 'O orçamento aceito vira contrato pelo botão “Gerar contrato”; as parcelas saem sozinhas.'}>
        {#snippet acao()}{#if !busca && status === 'ativo'}<a class="btn" href="#/orcamentos">Ver os orçamentos</a>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Título</th><th>Cliente</th><th>Vigência</th><th class="text-right">Valor</th><th>Status</th></tr></thead>
          <tbody>
            {#each lista as c (c.id)}
              <tr class="clicavel" onclick={() => ir(`/contratos/${c.id}`)}>
                <td class="font-mono text-[12px] whitespace-nowrap">{c.codigo}</td>
                <td class="font-medium">{c.titulo}<span class="ml-1 text-[12px] font-normal text-texto-3">{c.tipo}</span></td>
                <td class="text-[12px]">{c.parceiro_nome}</td>
                <td class="text-[12px] whitespace-nowrap {c.avisos.vencido ? 'text-perigo' : c.avisos.renovar ? 'text-alerta' : ''}">{dataBr(c.inicio)}{c.fim ? ` a ${dataBr(c.fim)}` : ''}</td>
                <td class="num text-right whitespace-nowrap">{moeda(c.valor)}{#if c.tipo === 'recorrente'}<span class="text-[11px] text-texto-3"> {porPeriodo(c.periodicidade_meses)}</span>{/if}</td>
                <td class="whitespace-nowrap">
                  <Badge texto={STATUS[c.status][0]} tom={STATUS[c.status][1]} />
                  {#if c.avisos.renovar}<Badge texto="renovar" tom="amarelo" />{/if}
                  {#if c.avisos.reajustar}<Badge texto="reajuste" tom="amarelo" />{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>
