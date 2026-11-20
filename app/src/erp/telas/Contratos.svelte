<script lang="ts">
  // Contratos: a lista por status, com busca no código, título ou cliente, e os avisos (renovar,
  // reajuste, vigência vencida). "Novo contrato" abre um rascunho em branco; o caminho mais comum é
  // o botão "Gerar contrato" do orçamento aceito.
  import { criar } from '../criar.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoContrato } from '../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { STATUS, porPeriodo } from './contrato/comum';

  let lista = $state<ResumoContrato[] | null>(null);
  let busca = $state('');
  let status = $state('ativo');

  /** Carrega todos (a busca vai ao servidor); as abas filtram aqui, para cada uma mostrar a contagem. */
  async function carregar() {
    try {
      lista = await chamar('contrato_listar', { busca, status: '' });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const ROTULOS: [string, string][] = [['ativo', 'Ativos'], ['rascunho', 'Rascunhos'], ['encerrado', 'Encerrados'], ['cancelado', 'Cancelados'], ['', 'Todos']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((c) => !id || c.status === id).length })));
  const vistos = $derived((lista ?? []).filter((c) => !status || c.status === status));
  // quanto os recorrentes ativos somam por mês (o valor do período dividido pelos meses)
  const porMes = $derived(
    (lista ?? []).filter((c) => c.status === 'ativo' && c.tipo === 'recorrente').reduce((s, c) => s + Number(c.valor) / c.periodicidade_meses, 0),
  );
</script>

<MoldeLista titulo="Contratos" explicacao="Os serviços fechados com os clientes: vigência, reajuste e as OS que cada um gera. A linha abre o contrato."
  bind:busca dicaBusca="Buscar por código, título ou cliente" onbuscar={carregar} {abas} bind:aba={status}>
  {#snippet acao()}<button class="btn btn-primario" onclick={() => criar('contrato')}>Novo contrato</button>{/snippet}
  {#snippet resumo()}{#if porMes > 0}Recorrentes ativos: <b class="num">{moeda(porMes)}</b> por mês{/if}{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca || status !== 'ativo' ? 'Nada encontrado' : 'Nenhum contrato ativo'}
        texto={busca || status !== 'ativo' ? '' : 'O orçamento aceito vira contrato pelo botão “Gerar contrato”; as parcelas saem sozinhas.'}>
        {#snippet acao()}{#if !busca && status === 'ativo'}<a class="btn" href="#/orcamentos">Ver os orçamentos</a>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Título</th><th>Cliente</th><th>Vigência</th><th class="text-right">Valor</th><th>Status</th></tr></thead>
          <tbody>
            {#each vistos as c (c.id)}
              <tr class="clicavel" onclick={() => ir(`/contratos/${c.id}`)}>
                <td class="font-mono t-legenda whitespace-nowrap">{c.codigo}</td>
                <td class="font-medium">{c.titulo}<span class="ml-1 t-legenda font-normal text-texto-3">{c.tipo}</span></td>
                <td class="t-legenda">{c.parceiro_nome}</td>
                <td class="t-legenda whitespace-nowrap {c.avisos.vencido ? 'text-perigo' : c.avisos.renovar ? 'text-alerta' : ''}">{dataBr(c.inicio)}{c.fim ? ` a ${dataBr(c.fim)}` : ''}</td>
                <td class="num text-right whitespace-nowrap">{moeda(c.valor)}{#if c.tipo === 'recorrente'}<span class="t-legenda text-texto-3"> {porPeriodo(c.periodicidade_meses)}</span>{/if}</td>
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
</MoldeLista>
